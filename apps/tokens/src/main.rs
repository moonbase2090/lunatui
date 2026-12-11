// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use std::cell::RefCell;
use std::env;
use std::io::{self, Write};
use std::path::PathBuf;
use std::rc::Rc;
use std::time::{Duration, Instant};

use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_runtime::{App, ControlFlow, RenderFrame, RunOptions, is_quit, render_once, run};
use lunatui_term::{Event, terminal_size};
use lunatui_theme::{Theme, Token, Variant};
use lunatui_widgets::RenderCx;

mod presentation;
mod screen;
mod session;

use presentation::Presentation;
use session::{Follow, LogStatus, Session};

const DEFAULT_SIZE: (u16, u16) = (120, 36);
const POLL: Duration = Duration::from_millis(50);
const TIMING_LIMIT: usize = 4096;

struct Dashboard {
    source: Option<Follow>,
    session: Session,
    presentation: Presentation,
    epoch: Instant,
    theme: Theme,
    log_status: LogStatus,
    timings: Option<Rc<RefCell<Vec<Duration>>>>,
}

impl Dashboard {
    fn record_draw(&self, start: Option<Instant>) {
        if let Some((start, timings)) = start.zip(self.timings.as_ref()) {
            let mut timings = timings.borrow_mut();
            if timings.len() < TIMING_LIMIT {
                timings.push(start.elapsed());
            }
        }
    }
}

impl App for Dashboard {
    fn vector_probe(&self) -> Option<lunatui_runtime::VectorProbe> {
        lunatui_look::vector_probe()
    }

    fn update(&mut self, event: &Event) -> ControlFlow {
        if is_quit(event) {
            ControlFlow::Break
        } else {
            ControlFlow::Continue
        }
    }

    fn poll(&mut self) -> bool {
        let Some(source) = &mut self.source else {
            return false;
        };
        let result = source.read(&mut self.session);
        let status = if result.is_err() {
            LogStatus::Retrying
        } else {
            LogStatus::Following
        };
        let recovered_or_failed = self.log_status != status;
        self.log_status = status;
        let changed = result.unwrap_or(false);
        if changed || recovered_or_failed {
            self.presentation
                .retarget(&self.session, self.epoch.elapsed());
        }
        recovered_or_failed || changed
    }

    fn needs_animation_frames(&self) -> bool {
        self.presentation.wants_frame()
    }

    fn render(&mut self, grid: &mut Grid, area: Rect, clusters: &mut ClusterTable) {
        let frame = self.presentation.frame(self.epoch.elapsed());
        let start = self.timings.as_ref().map(|_| Instant::now());
        let panels = screen::draw(
            &mut RenderCx::new(grid, clusters, &self.theme),
            area,
            &self.session,
            &frame,
            self.log_status,
        );
        screen::fade_panels(grid, panels, &frame);
        self.record_draw(start);
    }

    fn render_frame(&mut self, frame: &mut RenderFrame<'_>, area: Rect) {
        let presentation = self.presentation.frame(self.epoch.elapsed());
        let mode = frame.mode();
        let chart = frame.chart_render_config();
        let (grid, clusters, images) = frame.parts();
        let start = self.timings.as_ref().map(|_| Instant::now());
        let mut cx = RenderCx::new(grid, clusters, &self.theme)
            .image_sink(images)
            .render_mode(mode)
            .chart_render_config(chart);
        let panels = screen::draw(&mut cx, area, &self.session, &presentation, self.log_status);
        screen::fade_panels(grid, panels, &presentation);
        self.record_draw(start);
    }
}

fn default_log() -> io::Result<PathBuf> {
    let directory = env::var_os("CODEX_HOME")
        .map(PathBuf::from)
        .or_else(|| env::var_os("HOME").map(|home| PathBuf::from(home).join(".codex")));
    let directory = directory
        .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "no local sessions directory"))?;
    session::newest_log(&directory.join("sessions"))
}

fn print_timing(samples: &mut [Duration]) {
    if samples.is_empty() {
        return;
    }
    samples.sort_unstable();
    let median =
        (samples[(samples.len() - 1) / 2] + samples[samples.len() / 2]).as_secs_f64() * 500.0;
    let p95 = samples[(95 * samples.len()).div_ceil(100) - 1].as_secs_f64() * 1000.0;
    eprintln!(
        "{} frames, draw median {median:.3} ms, p95 {p95:.3} ms",
        samples.len()
    );
}

fn main() -> io::Result<()> {
    let mut path = None;
    let mut snapshot = false;
    let mut timing = false;
    let mut cell = false;
    let mut literal = false;
    for arg in env::args_os().skip(1) {
        match if literal { None } else { arg.to_str() } {
            Some("-h" | "--help") => {
                println!("Usage: tokens [--cell] [--snapshot] [--timing] [--] [SESSION_LOG]");
                return Ok(());
            }
            Some("--cell") => cell = true,
            Some("--snapshot") => snapshot = true,
            Some("--timing") => timing = true,
            Some("--") => literal = true,
            _ if path.is_none() && (literal || !arg.as_encoded_bytes().starts_with(b"-")) => {
                path = Some(PathBuf::from(arg));
            }
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "see tokens --help",
                ));
            }
        }
    }
    let mut session = Session::default();
    let mut open = |path| {
        let mut source = Follow::open(path)?;
        source.read(&mut session)?;
        Ok(source)
    };
    let explicit = path.or_else(|| env::var_os("TOKENS_SESSION_LOG").map(PathBuf::from));
    let (source, log_status) = if let Some(path) = explicit {
        (Some(open(path)?), LogStatus::Following)
    } else {
        match default_log().and_then(open) {
            Ok(source) => (Some(source), LogStatus::Following),
            Err(error) if error.kind() == io::ErrorKind::NotFound => (None, LogStatus::Missing),
            Err(_) => (None, LogStatus::Unreadable),
        }
    };
    let timings = timing.then(|| Rc::new(RefCell::new(Vec::new())));
    let motion = if snapshot || source.is_none() {
        lunatui_motion::MotionPolicy::new(true)
    } else {
        lunatui_motion::MotionPolicy::from_env()
    };
    let mut app = Dashboard {
        source,
        presentation: Presentation::new(&session, motion),
        epoch: Instant::now(),
        session,
        theme: Theme::with_overrides(
            Variant::Dark,
            &[
                (Token::Surface0, screen::BACKGROUND),
                (Token::TextPrimary, screen::INK),
                (Token::Accent, screen::GREEN),
                (Token::Ok, screen::GREEN),
                (Token::Warn, screen::YELLOW),
                (Token::Fail, screen::RED),
            ],
        ),
        log_status,
        timings: timings.clone(),
    };
    let (width, height) = terminal_size().unwrap_or(DEFAULT_SIZE);
    if snapshot {
        let (grid, clusters) = render_once(&mut app, width, height);
        writeln!(io::stdout().lock(), "{}", grid.display_text(&clusters))?;
    } else {
        let options = RunOptions::new(width, height).pixels(!cell);
        let options = if app.source.is_some() {
            options.poll_interval(POLL)
        } else {
            options
        };
        run(app, options)?;
    }
    if let Some(timings) = timings {
        print_timing(&mut timings.borrow_mut());
    }
    Ok(())
}
