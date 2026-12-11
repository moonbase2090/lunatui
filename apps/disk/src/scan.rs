// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::cmp::Ordering;
#[cfg(unix)]
use std::collections::HashSet;
use std::collections::VecDeque;
use std::ffi::OsStr;
use std::fs::{self, Metadata};
use std::io;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

const FILE_LIMIT: usize = 24;
pub(super) const ROW_PREVIEW_LIMIT: usize = 24;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(80);
pub(super) const TREND_CELLS: u16 = 10;
const TREND_SAMPLES: usize = TREND_CELLS as usize * 2;
const EVENT_LIMIT: usize = 14;
const SAMPLE_INTERVAL: Duration = Duration::from_millis(200);

#[derive(Clone, Default)]
pub(super) struct Activity(VecDeque<(u128, u64)>);

impl Activity {
    fn add(&mut self, tick: u128, bytes: u64) {
        if let Some((last, total)) = self.0.back_mut()
            && *last == tick
        {
            *total = total.saturating_add(bytes);
            return;
        }
        if self.0.len() == TREND_SAMPLES {
            self.0.pop_front();
        }
        self.0.push_back((tick, bytes));
    }

    pub(super) fn samples(&self) -> [f64; TREND_SAMPLES] {
        self.samples_ending(self.0.back().map_or(0, |&(tick, _)| tick))
    }

    pub(super) fn sliding_samples(&self, elapsed: Duration) -> ([f64; TREND_SAMPLES], f64) {
        let period = SAMPLE_INTERVAL.as_millis();
        let end = elapsed.as_millis() / period;
        let scroll =
            (elapsed.as_secs_f64() % SAMPLE_INTERVAL.as_secs_f64()) / SAMPLE_INTERVAL.as_secs_f64();
        (self.samples_ending(end), scroll)
    }

    fn samples_ending(&self, end: u128) -> [f64; TREND_SAMPLES] {
        let mut values = [0.0; TREND_SAMPLES];
        for &(tick, bytes) in &self.0 {
            if let Some(relative) = end.checked_sub(tick)
                && let Ok(offset) = usize::try_from(relative)
                && offset < TREND_SAMPLES
            {
                values[TREND_SAMPLES - 1 - offset] = mib(bytes);
            }
        }
        values
    }
}

pub(super) fn mib(bytes: u64) -> f64 {
    f64::from(u32::try_from(bytes >> 32).unwrap_or(u32::MAX)) * 4096.0
        + f64::from(u32::try_from(bytes & u64::from(u32::MAX)).unwrap_or_default()) / 1_048_576.0
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Counts {
    pub(super) bytes: u64,
    pub(super) files: usize,
    pub(super) folders: usize,
}

impl Counts {
    fn file(&mut self, bytes: u64) {
        self.bytes = self.bytes.saturating_add(bytes);
        self.files += 1;
    }
}

#[derive(Clone)]
pub(super) struct RankedFile {
    pub(super) bytes: u64,
    pub(super) path: Arc<Path>,
    pub(super) found: Duration,
}

pub(super) struct Folder {
    pub(super) parent: Option<usize>,
    pub(super) path: PathBuf,
    pub(super) counts: Counts,
    pub(super) children: Vec<usize>,
    pub(super) files: Vec<RankedFile>,
    pub(super) activity: Activity,
}

impl Folder {
    fn new(path: PathBuf, parent: Option<usize>) -> Self {
        Self {
            parent,
            path,
            counts: Counts::default(),
            children: Vec::new(),
            files: Vec::new(),
            activity: Activity::default(),
        }
    }
}

pub(super) struct FolderRow {
    pub(super) id: usize,
    pub(super) name: PathBuf,
    pub(super) counts: Counts,
    pub(super) activity: Activity,
}

impl FolderRow {
    pub(super) fn new(id: usize, folder: &Folder) -> Self {
        Self {
            id,
            name: folder
                .path
                .file_name()
                .map_or_else(PathBuf::new, PathBuf::from),
            counts: folder.counts,
            activity: folder.activity.clone(),
        }
    }
}

#[derive(Clone)]
pub(super) struct ScanEvent {
    pub(super) elapsed: Duration,
    pub(super) folder: PathBuf,
    pub(super) counts: Counts,
}

#[derive(Default)]
pub(super) struct Progress {
    pub(super) counts: Counts,
    pub(super) current: PathBuf,
    pub(super) unreadable: usize,
    pub(super) folders: Vec<FolderRow>,
    pub(super) files: Vec<RankedFile>,
    pub(super) events: VecDeque<ScanEvent>,
}

pub(super) struct Inventory {
    pub(super) folders: Vec<Folder>,
    pub(super) unreadable: usize,
    pub(super) duration: Duration,
    pub(super) events: VecDeque<ScanEvent>,
}

enum Visit {
    Read(usize),
    Finish(usize),
}

struct Scanner {
    root: PathBuf,
    folders: Vec<Folder>,
    started: Instant,
    events: VecDeque<ScanEvent>,
    unreadable: usize,
    #[cfg(unix)]
    links: HashSet<(u64, u64)>,
}

pub(super) fn scan(
    root: &Path,
    mut progress: impl FnMut(Progress) -> bool,
) -> io::Result<Inventory> {
    let started = Instant::now();
    let root = fs::canonicalize(root)?;
    let mut scanner = Scanner {
        root,
        folders: vec![Folder::new(PathBuf::new(), None)],
        started,
        events: VecDeque::new(),
        unreadable: 0,
        #[cfg(unix)]
        links: HashSet::new(),
    };
    let mut pending = vec![Visit::Read(0)];
    let mut last_progress = started;
    while let Some(visit) = pending.pop() {
        match visit {
            Visit::Read(id) => {
                scanner.read(id, &mut last_progress, &mut progress)?;
                pending.push(Visit::Finish(id));
                pending.extend(
                    scanner.folders[id]
                        .children
                        .iter()
                        .rev()
                        .copied()
                        .map(Visit::Read),
                );
            }
            Visit::Finish(id) => scanner.finish(id),
        }
    }
    Ok(Inventory {
        folders: scanner.folders,
        unreadable: scanner.unreadable,
        duration: started.elapsed(),
        events: scanner.events,
    })
}

impl Scanner {
    fn read(
        &mut self,
        id: usize,
        last_progress: &mut Instant,
        progress: &mut impl FnMut(Progress) -> bool,
    ) -> io::Result<()> {
        let current = self.folders[id].path.clone();
        let entries = match fs::read_dir(self.root.join(&current)) {
            Ok(entries) => entries,
            Err(error) if id == 0 => return Err(error),
            Err(_) => {
                self.unreadable += 1;
                return Ok(());
            }
        };
        for entry in entries {
            if last_progress.elapsed() >= PROGRESS_INTERVAL {
                if !progress(self.snapshot(&current)) {
                    return Err(io::ErrorKind::Interrupted.into());
                }
                *last_progress = Instant::now();
            }
            match entry.and_then(|entry| Ok((entry.file_name(), entry.metadata()?))) {
                Ok((name, metadata)) => self.entry(id, &current, &name, &metadata),
                Err(_) => self.unreadable += 1,
            }
        }
        if id == 0 && !progress(self.snapshot(&current)) {
            return Err(io::ErrorKind::Interrupted.into());
        }
        Ok(())
    }

    fn snapshot(&self, current: &Path) -> Progress {
        let root = &self.folders[0];
        let mut children = root.children.clone();
        children.sort_unstable_by(|&left, &right| {
            folder_rank(&self.folders[left], &self.folders[right])
        });
        Progress {
            counts: root.counts,
            current: current.to_owned(),
            unreadable: self.unreadable,
            folders: children
                .into_iter()
                .take(ROW_PREVIEW_LIMIT)
                .map(|id| FolderRow::new(id, &self.folders[id]))
                .collect(),
            files: root.files.clone(),
            events: self.events.clone(),
        }
    }

    fn entry(&mut self, id: usize, current: &Path, name: &OsStr, metadata: &Metadata) {
        if metadata.is_dir() {
            let child = self.folders.len();
            self.folders.push(Folder::new(current.join(name), Some(id)));
            self.folders[id].children.push(child);
            let mut ancestor = Some(id);
            while let Some(index) = ancestor {
                let folder = &mut self.folders[index];
                folder.counts.folders += 1;
                ancestor = folder.parent;
            }
        } else if metadata.is_file() {
            #[cfg(unix)]
            if metadata.nlink() > 1 && !self.links.insert((metadata.dev(), metadata.ino())) {
                return;
            }
            let bytes = allocated_size(metadata);
            let found = self.started.elapsed();
            let tick = found.as_millis() / SAMPLE_INTERVAL.as_millis();
            let mut ancestor = Some(id);
            while let Some(index) = ancestor {
                let folder = &mut self.folders[index];
                folder.counts.file(bytes);
                folder.activity.add(tick, bytes);
                ancestor = folder.parent;
            }
            let local = candidate(&self.folders[id].files, bytes);
            let global = id != 0 && candidate(&self.folders[0].files, bytes);
            if local || global {
                let file = RankedFile {
                    bytes,
                    path: Arc::from(current.join(name)),
                    found,
                };
                if global {
                    insert_file(&mut self.folders[0].files, file.clone());
                }
                if local {
                    insert_file(&mut self.folders[id].files, file);
                }
            }
        }
    }

    fn finish(&mut self, id: usize) {
        let mut children = std::mem::take(&mut self.folders[id].children);
        children.sort_unstable_by(|&left, &right| {
            folder_rank(&self.folders[left], &self.folders[right])
        });
        if id != 0 {
            let mut files = std::mem::take(&mut self.folders[id].files);
            for &child in &children {
                for file in &self.folders[child].files {
                    insert_file(&mut files, file.clone());
                }
            }
            self.folders[id].files = files;
        }
        let folder = &mut self.folders[id];
        folder.children = children;
        if folder.parent == Some(0) && folder.counts.bytes != 0 {
            if self.events.len() == EVENT_LIMIT {
                self.events.pop_front();
            }
            self.events.push_back(ScanEvent {
                elapsed: self.started.elapsed(),
                folder: folder.path.clone(),
                counts: folder.counts,
            });
        }
    }
}

fn folder_rank(left: &Folder, right: &Folder) -> Ordering {
    right
        .counts
        .bytes
        .cmp(&left.counts.bytes)
        .then_with(|| left.path.cmp(&right.path))
}

fn candidate(files: &[RankedFile], bytes: u64) -> bool {
    files.len() < FILE_LIMIT || files.last().is_some_and(|file| bytes >= file.bytes)
}

fn rank(left: &RankedFile, right: &RankedFile) -> Ordering {
    right
        .bytes
        .cmp(&left.bytes)
        .then_with(|| left.path.cmp(&right.path))
}

fn insert_file(files: &mut Vec<RankedFile>, file: RankedFile) {
    let index = files
        .binary_search_by(|other| rank(other, &file))
        .unwrap_or_else(|index| index);
    if index < FILE_LIMIT {
        files.insert(index, file);
        files.truncate(FILE_LIMIT);
    }
}

#[cfg(unix)]
fn allocated_size(metadata: &Metadata) -> u64 {
    metadata.blocks().saturating_mul(512)
}

#[cfg(not(unix))]
fn allocated_size(metadata: &Metadata) -> u64 {
    metadata.len()
}
