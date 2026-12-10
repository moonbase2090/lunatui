// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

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
use lunatui_runtime::RenderFrame;
use lunatui_term::{Event, KeyCode, terminal_size};
use lunatui_text::VecSource;
use lunatui_theme::Theme;
use lunatui_widgets::RenderCx;

use scan::{Counts, Inventory, Progress};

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
            progress: Progress {
                counts: Counts::default(),
                current: PathBuf::new(),
                unreadable: 0,
            },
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
    folders: VecSource,
    files: VecSource,
}

impl Browser {
    fn new(inventory: Inventory) -> Self {
        let mut browser = Self {
            inventory,
            folder: 0,
            selection: 0,
            folders: VecSource::new(),
            files: VecSource::new(),
        };
        browser.open(0, None);
        browser
    }

    fn open(&mut self, id: usize, selected_child: Option<usize>) {
        self.folder = id;
        let folder = &self.inventory.folders[id];
        self.selection = selected_child
            .and_then(|child| {
                folder
                    .children
                    .iter()
                    .position(|&candidate| candidate == child)
            })
            .unwrap_or(0);
        self.folders = VecSource::from_rows(
            folder
                .children
                .iter()
                .map(|&child| {
                    let child = &self.inventory.folders[child];
                    let share = u128::from(child.counts.bytes) * 100
                        / u128::from(folder.counts.bytes.max(1));
                    vec![
                        view::safe_label(
                            &child
                                .path
                                .file_name()
                                .unwrap_or(child.path.as_os_str())
                                .to_string_lossy(),
                        ),
                        view::format_bytes(child.counts.bytes),
                        format!("{share}%"),
                        child.counts.files.to_string(),
                    ]
                })
                .collect(),
        );
        self.files = VecSource::from_rows(
            folder
                .files
                .iter()
                .map(|file| {
                    let path = file.path.strip_prefix(&folder.path).unwrap_or(&file.path);
                    let name = path.file_name().unwrap_or(path.as_os_str());
                    let location = path.parent().unwrap_or_else(|| std::path::Path::new(""));
                    vec![
                        view::safe_label(&name.to_string_lossy()),
                        format!("  {}", view::safe_label(&location.to_string_lossy())),
                        view::format_bytes(file.bytes),
                    ]
                })
                .collect(),
        );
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
                "frames={n} median_us={} p95_us={}",
                self.frames[n.div_ceil(2) - 1],
                self.frames[(n * 95).div_ceil(100) - 1]
            );
        }
    }
}

struct DiskApp {
    state: State,
    root_label: String,
    theme: Theme,
    measurements: Option<Rc<RefCell<Measurements>>>,
}

impl DiskApp {
    fn prepare(&mut self) -> Option<Instant> {
        let started = self.measurements.as_ref().map(|_| Instant::now());
        let State::Scanning(scanning) = &mut self.state else {
            return None;
        };
        if let Some(result) = scanning.update() {
            self.state = match result {
                Ok(inventory) => {
                    if let Some(measurements) = &self.measurements {
                        measurements.borrow_mut().scan = Some((
                            inventory.folders[0].counts,
                            inventory.unreadable,
                            inventory.duration,
                        ));
                    }
                    State::Ready(Browser::new(inventory))
                }
                Err(error) => State::Failed(error.to_string()),
            };
            return None;
        }
        started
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
    fn update(&mut self, event: &Event) -> ControlFlow {
        if is_quit(event) {
            return ControlFlow::Break;
        }
        if let (Event::Key(key), State::Ready(browser)) = (event, &mut self.state) {
            browser.key(key.code);
        }
        ControlFlow::Continue
    }

    fn needs_animation_frames(&self) -> bool {
        matches!(self.state, State::Scanning(_))
    }

    fn render(&mut self, grid: &mut Grid, area: Rect, clusters: &mut ClusterTable) {
        let started = self.prepare();
        self.paint(area, &mut RenderCx::new(grid, clusters, &self.theme));
        self.record(started);
    }

    fn render_frame(&mut self, frame: &mut RenderFrame<'_>, area: Rect) {
        let started = self.prepare();
        let mode = frame.mode();
        let (grid, clusters, images) = frame.parts();
        let mut context = RenderCx::new(grid, clusters, &self.theme)
            .render_mode(mode)
            .image_sink(images);
        self.paint(area, &mut context);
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
