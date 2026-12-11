// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

mod motion;
mod scan;
mod view;

use std::cell::RefCell;
use std::io;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, TryRecvError, TrySendError};
use std::thread;
use std::time::{Duration, Instant};

use lunatui::{App, ControlFlow, RunOptions, is_quit, run};
use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_motion::MotionPolicy;
use lunatui_runtime::RenderFrame;
use lunatui_term::{Event, KeyCode, terminal_size};
use lunatui_theme::Theme;
use lunatui_widgets::RenderCx;

use motion::Motion;
use scan::{Counts, FolderRow, Inventory, Progress, ROW_PREVIEW_LIMIT};

enum Update {
    Progress(Progress),
    Finished(io::Result<Inventory>),
}

enum ScanSource {
    Pending(PathBuf),
    Running(Receiver<Update>),
}

struct Scanning {
    source: ScanSource,
    progress: Progress,
    started: Instant,
}

impl Scanning {
    fn new(root: PathBuf) -> Self {
        Self {
            source: ScanSource::Pending(root),
            progress: Progress::default(),
            started: Instant::now(),
        }
    }

    fn worker(root: PathBuf) -> io::Result<Receiver<Update>> {
        let (sender, inbox) = mpsc::sync_channel(1);
        thread::Builder::new()
            .name("disk-scan".into())
            .spawn(move || {
                let result = scan::scan(&root, |progress| {
                    !matches!(
                        sender.try_send(Update::Progress(progress)),
                        Err(TrySendError::Disconnected(_))
                    )
                });
                let _ = sender.send(Update::Finished(result));
            })?;
        Ok(inbox)
    }

    fn update(&mut self) -> Option<io::Result<Inventory>> {
        let inbox = match &self.source {
            ScanSource::Pending(root) => match Self::worker(root.clone()) {
                Ok(inbox) => {
                    self.source = ScanSource::Running(inbox);
                    self.started = Instant::now();
                    return None;
                }
                Err(error) => return Some(Err(error)),
            },
            ScanSource::Running(inbox) => inbox,
        };
        loop {
            match inbox.try_recv() {
                Ok(Update::Progress(progress)) => self.progress = progress,
                Ok(Update::Finished(result)) => return Some(result),
                Err(TryRecvError::Empty) => return None,
                Err(TryRecvError::Disconnected) => {
                    return Some(Err(io::Error::other("scan worker stopped")));
                }
            }
        }
    }
}

struct Browser {
    inventory: Inventory,
    folder: usize,
    selection: usize,
}

impl Browser {
    fn new(inventory: Inventory) -> Self {
        Self {
            inventory,
            folder: 0,
            selection: 0,
        }
    }

    fn open(&mut self, id: usize, selected_child: Option<usize>) {
        self.folder = id;
        self.selection = selected_child
            .and_then(|child| {
                self.inventory.folders[id]
                    .children
                    .iter()
                    .position(|&candidate| candidate == child)
            })
            .unwrap_or(0);
    }

    fn key(&mut self, code: KeyCode) {
        let folder = &self.inventory.folders[self.folder];
        match code {
            KeyCode::Up => self.selection = self.selection.saturating_sub(1),
            KeyCode::Down => {
                self.selection = (self.selection + 1).min(folder.children.len().saturating_sub(1));
            }
            KeyCode::Enter => {
                if let Some(&child) = folder.children.get(self.selection) {
                    self.open(child, None);
                }
            }
            KeyCode::Esc | KeyCode::Backspace | KeyCode::Left => {
                if let Some(parent) = folder.parent {
                    self.open(parent, Some(self.folder));
                }
            }
            _ => (),
        }
    }
}

enum State {
    Scanning(Scanning),
    Ready(Browser),
    Failed(String),
}

#[derive(Default)]
struct Measurements {
    scan: Option<(Counts, usize, Duration)>,
    frames: Vec<u128>,
    skipped_slots: u64,
}

impl Measurements {
    fn print(&mut self) {
        if let Some((counts, unreadable, duration)) = self.scan {
            eprintln!(
                "scan_ms={} bytes={} files={} folders={} unreadable={unreadable}",
                duration.as_millis(),
                counts.bytes,
                counts.files,
                counts.folders,
            );
        }
        if !self.frames.is_empty() {
            self.frames.sort_unstable();
            let n = self.frames.len();
            eprintln!(
                "frames={n} median_us={} p95_us={} skipped_clock_slots={}",
                self.frames[n.div_ceil(2) - 1],
                self.frames[(n * 95).div_ceil(100) - 1],
                self.skipped_slots,
            );
        }
    }
}

struct DiskApp {
    state: State,
    root_label: String,
    motion: Motion,
    theme: Theme,
    measurements: Option<Rc<RefCell<Measurements>>>,
}

impl DiskApp {
    fn prepare(&mut self) -> Option<Instant> {
        let now = Instant::now();
        let skipped = self
            .motion
            .frame(now, matches!(self.state, State::Scanning(_)));
        let started = self.measurements.as_ref().map(|_| now);
        if let (State::Scanning(_), Some(measurements)) = (&self.state, &self.measurements) {
            measurements.borrow_mut().skipped_slots += skipped;
        }
        let result = if let State::Scanning(scanning) = &mut self.state {
            scanning.update()
        } else {
            None
        };
        if let Some(result) = result {
            self.state = match result {
                Ok(inventory) => {
                    if let Some(measurements) = &self.measurements {
                        measurements.borrow_mut().scan = Some((
                            inventory.folders[0].counts,
                            inventory.unreadable,
                            inventory.duration,
                        ));
                    }
                    let root = &inventory.folders[0];
                    let finished_rows: Vec<_> = root
                        .children
                        .iter()
                        .take(ROW_PREVIEW_LIMIT)
                        .map(|&id| FolderRow::new(id, &inventory.folders[id]))
                        .collect();
                    self.motion.retarget_rows(finished_rows.iter(), root.counts);
                    State::Ready(Browser::new(inventory))
                }
                Err(error) => State::Failed(error.to_string()),
            };
        }
        if let State::Scanning(scanning) = &self.state {
            let preview = &scanning.progress;
            self.motion
                .retarget_rows(preview.folders.iter(), preview.counts);
        }
        self.motion.retarget_counts(self.counts());
        started.filter(|_| matches!(self.state, State::Scanning(_)))
    }

    fn counts(&self) -> Counts {
        match &self.state {
            State::Scanning(scanning) => scanning.progress.counts,
            State::Ready(browser) => browser.inventory.folders[browser.folder].counts,
            State::Failed(_) => Counts::default(),
        }
    }

    fn record(&self, started: Option<Instant>) {
        if let (Some(started), Some(measurements)) = (started, &self.measurements) {
            measurements
                .borrow_mut()
                .frames
                .push(started.elapsed().as_micros());
        }
    }
}

impl App for DiskApp {
    fn vector_probe(&self) -> Option<lunatui_runtime::VectorProbe> {
        lunatui_look::vector_probe()
    }

    fn update(&mut self, event: &Event) -> ControlFlow {
        if is_quit(event) {
            return ControlFlow::Break;
        }
        if let (Event::Key(key), State::Ready(browser)) = (event, &mut self.state) {
            let before = browser.folder;
            browser.key(key.code);
            if browser.folder != before {
                self.motion.navigate();
            }
        }
        ControlFlow::Continue
    }

    fn needs_animation_frames(&self) -> bool {
        matches!(self.state, State::Scanning(_)) || self.motion.active()
    }

    fn render(&mut self, grid: &mut Grid, area: Rect, clusters: &mut ClusterTable) {
        let started = self.prepare();
        let edges = self.paint(area, &mut RenderCx::new(grid, clusters, &self.theme));
        view::reveal_edges(grid, edges);
        self.record(started);
    }

    fn render_frame(&mut self, frame: &mut RenderFrame<'_>, area: Rect) {
        let started = self.prepare();
        let mode = frame.mode();
        let charts = frame.chart_render_config();
        let (grid, clusters, images) = frame.parts();
        let mut context = RenderCx::new(grid, clusters, &self.theme)
            .render_mode(mode)
            .chart_render_config(charts)
            .image_sink(images);
        let edges = self.paint(area, &mut context);
        view::reveal_edges(grid, edges);
        self.record(started);
    }
}

const USAGE: &str = "Usage: disk [--cell] [--metrics] [directory]";

fn main() -> io::Result<()> {
    let mut root = None;
    let mut measure = false;
    let mut cell = false;
    for arg in std::env::args_os().skip(1) {
        match arg.to_str() {
            Some("--help" | "-h") => {
                println!("{USAGE}");
                return Ok(());
            }
            Some("--cell") => cell = true,
            Some("--metrics") => measure = true,
            Some(option) if option.starts_with('-') => {
                return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE));
            }
            _ if root.is_none() => root = Some(PathBuf::from(arg)),
            _ => return Err(io::Error::new(io::ErrorKind::InvalidInput, USAGE)),
        }
    }
    let root_label = root.as_ref().map_or_else(
        || "~".to_owned(),
        |root| {
            view::safe_label(
                &root
                    .file_name()
                    .unwrap_or(root.as_os_str())
                    .to_string_lossy(),
            )
        },
    );
    let root = root
        .or_else(|| {
            std::env::var_os("HOME")
                .filter(|path| !path.is_empty())
                .map(PathBuf::from)
        })
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "home directory unavailable"))?;
    let (width, height) = terminal_size().unwrap_or((100, 32));
    let measurements = measure.then(|| Rc::new(RefCell::new(Measurements::default())));
    let app = DiskApp {
        motion: Motion::new(MotionPolicy::from_env()),
        state: State::Scanning(Scanning::new(root)),
        root_label,
        theme: view::theme(),
        measurements: measurements.clone(),
    };
    run(app, RunOptions::new(width, height).pixels(!cell))?;
    if let Some(measurements) = measurements {
        measurements.borrow_mut().print();
    }
    Ok(())
}

#[cfg(test)]
mod tests;
