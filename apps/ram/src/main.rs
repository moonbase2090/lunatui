// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use std::cell::RefCell;
use std::io::{self, Write};
use std::rc::Rc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_runtime::{App, ControlFlow, RenderFrame, RunOptions, is_quit, render_once, run};
use lunatui_term::{Event, KeyCode, Modifiers, terminal_size};
use lunatui_theme::{Theme, Token, Variant};
use lunatui_widgets::RenderCx;

mod model;
mod sample;
#[cfg(test)]
mod tests;
mod view;

use model::Model;

const DEFAULT_SIZE: (u16, u16) = (120, 36);
const POLL: Duration = Duration::from_millis(16);
const SAMPLE_EVERY: Duration = Duration::from_millis(500);
const TWEEN: Duration = Duration::from_millis(400);
const TIMING_LIMIT: usize = 4096;

fn clock(offset: i64) -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| elapsed.as_secs());
    let local = i64::try_from(seconds).unwrap_or(0) + offset;
    let day = local.rem_euclid(86_400);
    format!("{:02}:{:02}:{:02}", day / 3600, day / 60 % 60, day % 60)
}

struct Dashboard {
    model: Model,
    theme: Theme,
    offset: i64,
    shown: String,
    last: Instant,
    timings: Option<Rc<RefCell<Vec<Duration>>>>,
}

impl Dashboard {
    fn sample(&mut self) -> bool {
        let now = clock(self.offset);
        match sample::read() {
            Ok(reading) => {
                self.model.unavailable = false;
                self.model.push(reading, &now);
            }
            Err(_) => self.model.unavailable = true,
        }
        self.shown = now;
        self.last = Instant::now();
        true
    }

    fn draw(&self, mut cx: RenderCx<'_>, area: Rect) {
        let start = self.timings.as_ref().map(|_| Instant::now());
        view::draw(&mut cx, area, &self.model, &self.shown);
        if let Some((start, timings)) = start.zip(self.timings.as_ref()) {
            let mut timings = timings.borrow_mut();
            if timings.len() < TIMING_LIMIT {
                timings.push(start.elapsed());
            }
        }
    }
}

impl App for Dashboard {
    fn update(&mut self, event: &Event) -> ControlFlow {
        if is_quit(event) {
            return ControlFlow::Break;
        }
        if let Event::Key(key) = event
            && key.modifiers == Modifiers::new()
        {
            match key.code {
                KeyCode::Up | KeyCode::Char('k') => self.model.select(-1),
                KeyCode::Down | KeyCode::Char('j') => self.model.select(1),
                _ => {}
            }
        }
        ControlFlow::Continue
    }

    fn poll(&mut self) -> bool {
        if self.last.elapsed() >= SAMPLE_EVERY {
            self.sample()
        } else if self.model.moving() {
            let elapsed = self.last.elapsed().as_millis();
            self.model
                .tween_to(u64::try_from(elapsed * 1000 / TWEEN.as_millis()).unwrap_or(1000));
            true
        } else {
            false
        }
    }

    fn render(&mut self, grid: &mut Grid, area: Rect, clusters: &mut ClusterTable) {
        self.draw(RenderCx::new(grid, clusters, &self.theme), area);
    }

    fn render_frame(&mut self, frame: &mut RenderFrame<'_>, area: Rect) {
        let mode = frame.mode();
        let chart = frame.chart_render_config();
        let (grid, clusters, images) = frame.parts();
        let cx = RenderCx::new(grid, clusters, &self.theme)
            .image_sink(images)
            .render_mode(mode)
            .chart_render_config(chart);
        self.draw(cx, area);
    }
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
    let mut snapshot = false;
    let mut timing = false;
    let mut cell = false;
    let mut no_machine = false;
    for arg in std::env::args().skip(1) {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("Usage: ram [--cell] [--no-machine] [--snapshot] [--timing]");
                return Ok(());
            }
            "--cell" => cell = true,
            "--no-machine" => no_machine = true,
            "--snapshot" => snapshot = true,
            "--timing" => timing = true,
            _ => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "see ram --help",
                ));
            }
        }
    }
    let offset = sample::utc_offset_seconds();
    let timings = timing.then(|| Rc::new(RefCell::new(Vec::new())));
    let mut app = Dashboard {
        model: Model::new(if no_machine {
            String::new()
        } else {
            sample::machine()
        }),
        theme: Theme::with_overrides(
            Variant::Dark,
            &[
                (Token::Surface0, view::BACKGROUND),
                (Token::TextPrimary, view::INK),
            ],
        ),
        offset,
        shown: clock(offset),
        last: Instant::now(),
        timings: timings.clone(),
    };
    app.sample();
    let (width, height) = terminal_size().unwrap_or(DEFAULT_SIZE);
    if snapshot {
        app.sample();
        let (grid, clusters) = render_once(&mut app, width, height);
        writeln!(io::stdout().lock(), "{}", grid.display_text(&clusters))?;
    } else {
        run(
            app,
            RunOptions::new(width, height)
                .pixels(!cell)
                .poll_interval(POLL),
        )?;
    }
    if let Some(timings) = timings {
        print_timing(&mut timings.borrow_mut());
    }
    Ok(())
}
