// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::cmp::Ordering;
#[cfg(unix)]
use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs::{self, Metadata};
use std::io;
#[cfg(unix)]
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

const FILE_LIMIT: usize = 24;
const PROGRESS_INTERVAL: Duration = Duration::from_millis(50);

#[derive(Clone, Copy, Default)]
pub(super) struct Counts {
    pub(super) bytes: u64,
    pub(super) files: usize,
    pub(super) folders: usize,
}

impl Counts {
    fn include(&mut self, other: Self) {
        self.bytes = self.bytes.saturating_add(other.bytes);
        self.files += other.files;
        self.folders += other.folders;
    }

    fn file(&mut self, bytes: u64) {
        self.bytes = self.bytes.saturating_add(bytes);
        self.files += 1;
    }
}

#[derive(Clone)]
pub(super) struct RankedFile {
    pub(super) bytes: u64,
    pub(super) path: Arc<Path>,
}

pub(super) struct Folder {
    pub(super) parent: Option<usize>,
    pub(super) path: PathBuf,
    pub(super) counts: Counts,
    pub(super) children: Vec<usize>,
    pub(super) files: Vec<RankedFile>,
}

impl Folder {
    fn new(path: PathBuf, parent: Option<usize>) -> Self {
        Self {
            parent,
            path,
            counts: Counts::default(),
            children: Vec::new(),
            files: Vec::new(),
        }
    }
}

pub(super) struct Progress {
    pub(super) counts: Counts,
    pub(super) current: PathBuf,
    pub(super) unreadable: usize,
}

pub(super) struct Inventory {
    pub(super) folders: Vec<Folder>,
    pub(super) unreadable: usize,
    pub(super) duration: Duration,
}

enum Visit {
    Read(usize),
    Finish(usize),
}

struct Scanner {
    root: PathBuf,
    folders: Vec<Folder>,
    counts: Counts,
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
        counts: Counts::default(),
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
                if !progress(Progress {
                    counts: self.counts,
                    current: current.clone(),
                    unreadable: self.unreadable,
                }) {
                    return Err(io::ErrorKind::Interrupted.into());
                }
                *last_progress = Instant::now();
            }
            match entry.and_then(|entry| Ok((entry.file_name(), entry.metadata()?))) {
                Ok((name, metadata)) => self.entry(id, &current, &name, &metadata),
                Err(_) => self.unreadable += 1,
            }
        }
        Ok(())
    }

    fn entry(&mut self, id: usize, current: &Path, name: &OsStr, metadata: &Metadata) {
        if metadata.is_dir() {
            let child = self.folders.len();
            self.folders.push(Folder::new(current.join(name), Some(id)));
            self.folders[id].children.push(child);
            self.folders[id].counts.folders += 1;
            self.counts.folders += 1;
        } else if metadata.is_file() {
            #[cfg(unix)]
            if metadata.nlink() > 1 && !self.links.insert((metadata.dev(), metadata.ino())) {
                return;
            }
            let bytes = allocated_size(metadata);
            let folder = &mut self.folders[id];
            folder.counts.file(bytes);
            self.counts.file(bytes);
            if folder.files.len() < FILE_LIMIT
                || folder.files.last().is_some_and(|file| bytes >= file.bytes)
            {
                insert_file(
                    &mut folder.files,
                    RankedFile {
                        bytes,
                        path: Arc::from(current.join(name)),
                    },
                );
            }
        }
    }

    fn finish(&mut self, id: usize) {
        let mut folder =
            std::mem::replace(&mut self.folders[id], Folder::new(PathBuf::new(), None));
        folder.children.sort_unstable_by(|&left, &right| {
            let left = &self.folders[left];
            let right = &self.folders[right];
            right
                .counts
                .bytes
                .cmp(&left.counts.bytes)
                .then_with(|| left.path.cmp(&right.path))
        });
        for &child in &folder.children {
            folder.counts.include(self.folders[child].counts);
            for file in &self.folders[child].files {
                insert_file(&mut folder.files, file.clone());
            }
        }
        self.folders[id] = folder;
    }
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
