// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! A tour of `lunatui-motion` on real terminal output.
//!
//! Scene one is a telemetry board: the header border draws itself in, four cards arrive one
//! after another and count up, ranked bars grow and swap places, and an area chart scrolls
//! smoothly through new samples. Scene two races the easing curves and lets gradients flow.
//! The scenes change with a soft ring wipe every seven seconds, or on Space.
//!
//! `cargo run -p lunatui --example motion` (`q` quits). `--at <ms>` prints one frame at
//! that time instead, and `LUNATUI_REDUCED_MOTION=1` snaps every motion to its end.

#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    reason = "screen coordinates and sample counts in this example are small and non-negative"
)]

use std::io::{self, Write};
use std::time::{Duration, Instant};

use lunatui_core::{Attrs, ClusterTable, Color, Grid, Rect, Style};
use lunatui_runtime::motion::effect::{Effect, Palette, wipe_between};
use lunatui_runtime::motion::{
    BorderDraw, Ease, Grouped, Keyed, MotionPolicy, Ramp, Series, Smooth, Space, Stagger, Timing,
    Wipe, WipeFrom, mix, slide_offset,
};
use lunatui_runtime::{App, ControlFlow, RunOptions, is_quit, render_once, run};
use lunatui_term::{Event, KeyCode, terminal_size};

const NIGHT: [u8; 3] = [12, 14, 30];
const PANEL: [u8; 3] = [20, 23, 46];
const INK: [u8; 3] = [214, 219, 240];
const MUTED: [u8; 3] = [118, 126, 168];
const RIM: [u8; 3] = [64, 72, 124];
const AURORA: [[u8; 3]; 4] = [
    [52, 211, 196],
    [86, 156, 255],
    [168, 110, 255],
    [255, 96, 178],
];
const EMBER: [[u8; 3]; 3] = [[255, 196, 92], [255, 128, 96], [236, 72, 132]];
const TIDE: [[u8; 3]; 3] = [[40, 120, 220], [40, 200, 210], [150, 240, 190]];

const SCENE_LENGTH: Duration = Duration::from_secs(7);
const WIPE: Duration = Duration::from_millis(900);
const SAMPLE_EVERY: Duration = Duration::from_millis(260);
const SERVICES: [&str; 9] = [
    "gateway", "auth", "billing", "search", "storage", "events", "media", "mail", "jobs",
];
const STATS: [(&str, u8); 4] = [
    ("requests / min", 0),
    ("p95 latency ms", 1),
    ("active sessions", 0),
    ("bytes out GB", 2),
];
const RACE: [(Ease, &str); 8] = [
    (Ease::Linear, "linear"),
    (Ease::OutCubic, "out cubic"),
    (Ease::OutQuart, "out quart"),
    (Ease::OutExpo, "out expo"),
    (Ease::InOutSine, "in-out sine"),
    (Ease::OutBack, "out back"),
    (Ease::OutElastic, "out elastic"),
    (Ease::OutBounce, "out bounce"),
];
const H_EIGHTHS: [char; 8] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉'];
const V_EIGHTHS: [char; 8] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇'];

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

/// Deterministic noise, so a recording is the same every run.
fn noise(seed: u64) -> f64 {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03;
    x ^= x >> 31;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 29;
    f64::from(u32::try_from(x >> 40).unwrap_or(0)) / f64::from(1_u32 << 24)
}

fn rgb(color: [u8; 3]) -> Color {
    Color::Rgb(color[0], color[1], color[2])
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scene {
    Board,
    Curves,
}

struct Tour {
    policy: MotionPolicy,
    start: Option<Instant>,
    fixed: Option<Duration>,
    scene: Scene,
    scene_at: Duration,
    auto: bool,
    switch_requested: bool,
    old: Option<(Grid, Duration)>,
    last: Grid,
    stats: Keyed<usize>,
    bars: Keyed<usize>,
    ranks: Keyed<usize>,
    chart: Series,
    samples: u64,
    stat_ticks: u64,
    bar_ticks: u64,
    points: Vec<f64>,
    aurora: Ramp,
    ember: Ramp,
    tide: Ramp,
}

impl Tour {
    fn new(policy: MotionPolicy, fixed: Option<Duration>) -> Self {
        let glide = Timing::new(ms(900), Ease::OutQuart).with_policy(policy);
        let mut chart = Series::new(
            48,
            Timing::new(SAMPLE_EVERY, Ease::Linear).with_policy(policy),
        )
        .smooth(Smooth::Monotone);
        chart.extend((0..48).map(wave));
        Self {
            policy,
            start: None,
            fixed,
            scene: Scene::Board,
            scene_at: Duration::ZERO,
            auto: true,
            switch_requested: false,
            old: None,
            last: Grid::new(1, 1),
            stats: Keyed::new(Timing::new(ms(1_400), Ease::OutExpo).with_policy(policy))
                .enter_from(0.0),
            bars: Keyed::new(glide).enter_from(0.0),
            ranks: Keyed::new(Timing::new(ms(520), Ease::InOutCubic).with_policy(policy)),
            chart,
            samples: 48,
            stat_ticks: 0,
            bar_ticks: 0,
            points: Vec::new(),
            aurora: Ramp::new(&AURORA).space(Space::Oklch),
            ember: Ramp::new(&EMBER),
            tide: Ramp::new(&TIDE).space(Space::Oklch),
        }
    }

    fn now(&mut self) -> Duration {
        if let Some(fixed) = self.fixed {
            return fixed;
        }
        let start = *self.start.get_or_insert_with(Instant::now);
        let grid = lunatui_runtime::motion::FrameClock::fps60();
        grid.slot_time(grid.slot_at(start.elapsed()))
    }

    fn update(&mut self, now: Duration) {
        // Sample 48 + k arrives k sample periods after the start.
        loop {
            let at =
                SAMPLE_EVERY.saturating_mul(u32::try_from(self.samples - 48).unwrap_or(u32::MAX));
            if at > now {
                break;
            }
            self.chart.push(wave(self.samples), at);
            self.samples += 1;
        }
        while ms(self.stat_ticks * 1_100) <= now {
            let tick = self.stat_ticks;
            let at = ms(tick * 1_100);
            self.stats.set(0, 18_000.0 + 9_000.0 * noise(tick * 4), at);
            self.stats.set(1, 38.0 + 30.0 * noise(tick * 4 + 1), at);
            self.stats
                .set(2, 2_400.0 + 1_800.0 * noise(tick * 4 + 2), at);
            self.stats.set(
                3,
                120.0 + 80.0 * noise(tick * 4 + 3) + tick as f64 * 3.5,
                at,
            );
            self.stat_ticks += 1;
        }
        while ms(self.bar_ticks * 1_400) <= now {
            let tick = self.bar_ticks;
            let at = ms(tick * 1_400);
            let mut order: Vec<(usize, f64)> = (0..SERVICES.len())
                .map(|index| (index, 0.15 + 0.85 * noise(tick * 31 + index as u64)))
                .collect();
            for (index, value) in &order {
                self.bars.set(*index, *value, at);
            }
            order.sort_by(|a, b| b.1.total_cmp(&a.1));
            for (rank, (index, _)) in order.iter().enumerate() {
                self.ranks.set(*index, rank as f64, at);
            }
            self.bar_ticks += 1;
        }
        // The tour is a pure function of time: scene k starts at k × SCENE_LENGTH.
        if self.auto {
            let index = now.as_nanos() / SCENE_LENGTH.as_nanos();
            let scene = if index.is_multiple_of(2) {
                Scene::Board
            } else {
                Scene::Curves
            };
            let at = SCENE_LENGTH.saturating_mul(u32::try_from(index).unwrap_or(u32::MAX));
            if scene != self.scene || at != self.scene_at {
                if scene != self.scene && self.last.width() > 1 {
                    self.old = Some((self.last.clone(), at));
                }
                self.scene = scene;
                self.scene_at = at;
            }
        }
        if self.switch_requested {
            self.switch_requested = false;
            self.old = Some((self.last.clone(), now));
            self.scene = match self.scene {
                Scene::Board => Scene::Curves,
                Scene::Curves => Scene::Board,
            };
            self.scene_at = now;
        }
    }

    fn draw(&mut self, grid: &mut Grid, area: Rect, clusters: &mut ClusterTable) {
        let now = self.now();
        self.update(now);
        grid.fill(
            area,
            Style::new().fg(rgb(INK)).bg(rgb(NIGHT)),
            ' ',
            clusters,
        );
        let elapsed = now.saturating_sub(self.scene_at);
        match self.scene {
            Scene::Board => self.board(grid, area, clusters, now, elapsed),
            Scene::Curves => self.curves(grid, area, clusters, now, elapsed),
        }
        let palette = Palette::new(INK, NIGHT);
        if let Some((old, started)) = &self.old {
            let total = self.policy.span(WIPE);
            let progress = if total.is_zero() {
                1.0
            } else {
                Ease::Emphasized
                    .apply(now.saturating_sub(*started).as_secs_f32() / total.as_secs_f32())
            };
            if progress >= 1.0 || old.width() != grid.width() || old.height() != grid.height() {
                self.old = None;
            } else {
                wipe_between(
                    old,
                    grid,
                    area,
                    Wipe::new(WipeFrom::Centre, 6.0),
                    progress,
                    &palette,
                );
            }
        }
        self.last = grid.clone();
    }

    fn board(
        &mut self,
        grid: &mut Grid,
        area: Rect,
        clusters: &mut ClusterTable,
        now: Duration,
        elapsed: Duration,
    ) {
        let palette = Palette::new(INK, NIGHT);
        let phase = now.as_secs_f32() * 0.18;
        // Header: a rounded box whose border draws itself in, with the title fading up.
        let header = Rect::new(area.x + 1, area.y, area.width.saturating_sub(2), 3);
        frame(grid, header, RIM, NIGHT, clusters);
        let title = Timing::new(ms(500), Ease::OutCubic)
            .delayed(ms(250))
            .with_policy(self.policy)
            .progress(elapsed);
        put(
            grid,
            clusters,
            header.x + 3,
            header.y + 1,
            "orbital telemetry",
            pen(mix(NIGHT, INK, title), NIGHT).bold(),
        );
        let sub = "live board · lunatui-motion";
        let sub_x = (header.x + header.width).saturating_sub(sub.chars().count() as u16 + 3);
        put(
            grid,
            clusters,
            sub_x,
            header.y + 1,
            sub,
            pen(mix(NIGHT, MUTED, title), NIGHT),
        );
        Effect::outline(BorderDraw::FromTop, ms(700), Ease::OutCubic)
            .reversed()
            .with_policy(self.policy)
            .render(elapsed, grid, header, &palette);
        let top = header.y + 4;
        self.cards(grid, area, clusters, now, elapsed, top);
        let lower = top + 6;
        let height = area.height.saturating_sub(lower + 1);
        let left = Rect::new(
            area.x + 1,
            lower,
            area.width.saturating_sub(2) * 9 / 20,
            height,
        );
        self.bars(grid, left, clusters, now, elapsed, phase);
        let right_x = left.x + left.width + 2;
        let right_width = (area.x + area.width).saturating_sub(right_x + 1);
        let right = Rect::new(right_x, lower, right_width, height);
        self.throughput(grid, right, clusters, now, elapsed, phase);
    }

    fn cards(
        &self,
        grid: &mut Grid,
        area: Rect,
        clusters: &mut ClusterTable,
        now: Duration,
        elapsed: Duration,
        top: u16,
    ) {
        // Four cards, staggered: each slides up two rows while fading in, then counts.
        let cards = Stagger::new(
            ms(110),
            Timing::new(ms(520), Ease::OutCubic).delayed(ms(300)),
        )
        .with_policy(self.policy);
        let gap = 2;
        let width = (area.width.saturating_sub(2 + gap * 3)) / 4;
        for (index, (label, decimals)) in STATS.iter().enumerate() {
            let p = cards.progress(index, elapsed);
            if p <= 0.0 {
                continue;
            }
            let x = area.x + 1 + index as u16 * (width + gap);
            let shift = slide_offset(p, 2);
            let card = Rect::new(x, top + shift, width, 5);
            let accent = self.aurora.at(index as f32 / 3.0);
            fill(grid, card, mix(NIGHT, PANEL, p), clusters);
            frame(
                grid,
                card,
                mix(NIGHT, RIM, p),
                mix(NIGHT, PANEL, p),
                clusters,
            );
            // A two-cell accent strip on the left edge.
            for row in 1..4 {
                put(
                    grid,
                    clusters,
                    x + 1,
                    card.y + row,
                    "▎",
                    pen(mix(PANEL, accent, p), mix(NIGHT, PANEL, p)),
                );
            }
            put(
                grid,
                clusters,
                x + 3,
                card.y + 1,
                label,
                pen(mix(PANEL, MUTED, p), mix(NIGHT, PANEL, p)),
            );
            let value = self.stats.get(&index, now).unwrap_or_default();
            let shown = Grouped::new(value, *decimals).to_string();
            put(
                grid,
                clusters,
                x + 3,
                card.y + 2,
                &shown,
                pen(mix(PANEL, INK, p), mix(NIGHT, PANEL, p)).bold(),
            );
            let trend = self.stats.value(&index).map_or(0.0, |v| v.velocity(now));
            let (arrow, tone) = if trend > 0.5 {
                ("▲ rising", EMBER[0])
            } else if trend < -0.5 {
                ("▼ easing", TIDE[1])
            } else {
                ("● steady", MUTED)
            };
            put(
                grid,
                clusters,
                x + 3,
                card.y + 3,
                arrow,
                pen(mix(PANEL, tone, p), mix(NIGHT, PANEL, p)),
            );
        }
    }

    fn bars(
        &self,
        grid: &mut Grid,
        left: Rect,
        clusters: &mut ClusterTable,
        now: Duration,
        elapsed: Duration,
        phase: f32,
    ) {
        // Ranked bars on the left: widths glide, rows trade places when ranks change.
        let rows = Stagger::new(
            ms(60),
            Timing::new(ms(480), Ease::OutCubic).delayed(ms(700)),
        )
        .with_policy(self.policy);
        put(
            grid,
            clusters,
            left.x + 1,
            left.y,
            "load by service",
            pen(MUTED, NIGHT),
        );
        let label_width = 9;
        let bar_x = left.x + 1 + label_width;
        let bar_width = left.width.saturating_sub(label_width + 7);
        for (index, service) in SERVICES.iter().enumerate() {
            let rank = self.ranks.get(&index, now).unwrap_or(index as f64);
            let y = left.y + 2 + (rank * 1.0).round() as u16;
            if y >= left.y + left.height {
                continue;
            }
            let reveal = rows.progress(index, elapsed);
            let value = self.bars.get(&index, now).unwrap_or_default() * f64::from(reveal);
            put(
                grid,
                clusters,
                left.x + 1,
                y,
                &format!("{service:<8}"),
                pen(mix(NIGHT, INK, reveal), NIGHT),
            );
            hbar(
                grid,
                bar_x,
                y,
                bar_width,
                value,
                &self.aurora,
                phase + index as f32 * 0.07,
                clusters,
            );
            let pct = format!("{:>3.0}%", value * 100.0);
            put(
                grid,
                clusters,
                bar_x + bar_width + 1,
                y,
                &pct,
                pen(mix(NIGHT, MUTED, reveal), NIGHT),
            );
        }
    }

    fn throughput(
        &mut self,
        grid: &mut Grid,
        right: Rect,
        clusters: &mut ClusterTable,
        now: Duration,
        elapsed: Duration,
        phase: f32,
    ) {
        // Area chart on the right, scrolling through samples in sub-sample steps.
        put(
            grid,
            clusters,
            right.x,
            right.y,
            "throughput",
            pen(MUTED, NIGHT),
        );
        let chart_area = Rect::new(
            right.x,
            right.y + 2,
            right.width,
            right.height.saturating_sub(2),
        );
        let chart_in = Timing::new(ms(700), Ease::OutCubic)
            .delayed(ms(800))
            .with_policy(self.policy)
            .progress(elapsed);
        self.chart
            .resample(now, usize::from(chart_area.width), &mut self.points);
        area_chart(
            grid,
            chart_area,
            &self.points,
            chart_in,
            &self.tide,
            phase,
            clusters,
        );
    }

    fn curves(
        &mut self,
        grid: &mut Grid,
        area: Rect,
        clusters: &mut ClusterTable,
        now: Duration,
        elapsed: Duration,
    ) {
        let palette = Palette::new(INK, NIGHT);
        let header = Rect::new(area.x + 1, area.y, area.width.saturating_sub(2), 3);
        frame(grid, header, RIM, NIGHT, clusters);
        put(
            grid,
            clusters,
            header.x + 3,
            header.y + 1,
            "easing, raced",
            pen(INK, NIGHT).bold(),
        );
        Effect::outline(BorderDraw::Clockwise, ms(600), Ease::OutQuart)
            .reversed()
            .with_policy(self.policy)
            .render(elapsed, grid, header, &palette);
        let rows = Stagger::new(
            ms(70),
            Timing::new(ms(420), Ease::OutCubic).delayed(ms(200)),
        )
        .with_policy(self.policy);
        let track_x = area.x + 16;
        let track = area.width.saturating_sub(20);
        let lap = 1.6_f32;
        let t = (elapsed.as_secs_f32() / lap).fract();
        let forward = ((elapsed.as_secs_f32() / lap) as u32).is_multiple_of(2);
        for (index, (ease, name)) in RACE.iter().enumerate() {
            let y = area.y + 4 + index as u16 * 2;
            if y + 1 >= area.height {
                break;
            }
            let reveal = rows.progress(index, elapsed);
            if reveal <= 0.0 {
                continue;
            }
            put(
                grid,
                clusters,
                area.x + 2,
                y,
                name,
                pen(mix(NIGHT, INK, reveal), NIGHT),
            );
            let line: String = "─".repeat(usize::from(track));
            put(
                grid,
                clusters,
                track_x,
                y,
                &line,
                pen(mix(NIGHT, RIM, reveal), NIGHT),
            );
            let raw = ease.apply(t);
            let progress = if forward { raw } else { 1.0 - raw };
            let position = progress.clamp(-0.05, 1.1) * f32::from(track.saturating_sub(1));
            let head = position.max(0.0) as u16;
            let color = self.aurora.at(index as f32 / 7.0);
            // A comet: a bright head and a tail that fades into the track.
            for back in 0..10_u16 {
                let Some(x) = head.checked_sub(if forward { back } else { 0 }) else {
                    break;
                };
                let x = if forward {
                    x
                } else {
                    (head + back).min(track.saturating_sub(1))
                };
                let fade = 1.0 - f32::from(back) / 10.0;
                let glyph = if back == 0 { "●" } else { "━" };
                put(
                    grid,
                    clusters,
                    track_x + x,
                    y,
                    glyph,
                    pen(mix(NIGHT, color, fade * reveal), NIGHT).bold_if(back == 0),
                );
            }
        }
        self.bands(grid, area, clusters, now, elapsed, &rows, track_x, track);
    }
}

impl Tour {
    #[expect(clippy::too_many_arguments, reason = "one drawing pass of the example")]
    fn bands(
        &self,
        grid: &mut Grid,
        area: Rect,
        clusters: &mut ClusterTable,
        now: Duration,
        elapsed: Duration,
        rows: &Stagger,
        track_x: u16,
        track: u16,
    ) {
        // Gradient bands flowing under the race: OKLCH, OKLab and a warm ramp.
        let band_y = area.y + 4 + RACE.len() as u16 * 2;
        let bands = [
            (&self.aurora, "oklch"),
            (&self.tide, "oklch"),
            (&self.ember, "oklab"),
        ];
        let phase = now.as_secs_f32() * 0.25;
        for (offset, (ramp, name)) in bands.iter().enumerate() {
            let y = band_y + offset as u16;
            if y >= area.height {
                break;
            }
            let reveal = rows.progress(RACE.len() + offset, elapsed);
            put(
                grid,
                clusters,
                area.x + 2,
                y,
                name,
                pen(mix(NIGHT, MUTED, reveal), NIGHT),
            );
            for column in 0..track {
                let at = f32::from(column) / f32::from(track.max(2) - 1);
                let color = mix(NIGHT, ramp.cycle(at, phase), reveal);
                put(grid, clusters, track_x + column, y, "█", pen(color, NIGHT));
            }
        }
    }
}

fn wave(index: u64) -> f64 {
    let t = index as f64 * 0.16;
    let base = 0.5 + 0.22 * (t * 0.55).sin() + 0.1 * (t * 1.35 + 1.0).sin();
    (base + 0.06 * (noise(index) - 0.5)).clamp(0.04, 0.96)
}

/// Colors and weight for a run of text.
#[derive(Clone, Copy)]
struct Pen {
    fg: [u8; 3],
    bg: [u8; 3],
    bold: bool,
}

const fn pen(fg: [u8; 3], bg: [u8; 3]) -> Pen {
    Pen {
        fg,
        bg,
        bold: false,
    }
}

impl Pen {
    const fn bold(self) -> Self {
        Self { bold: true, ..self }
    }

    const fn bold_if(self, bold: bool) -> Self {
        Self { bold, ..self }
    }
}

fn put(grid: &mut Grid, clusters: &mut ClusterTable, x: u16, y: u16, value: &str, pen: Pen) {
    let style = Style::new()
        .fg(rgb(pen.fg))
        .bg(rgb(pen.bg))
        .with_attrs(Attrs::new().set_bold(pen.bold));
    grid.put_str(x, y, style, value, clusters);
    if pen.bold {
        let width = u16::try_from(value.chars().count()).unwrap_or(0);
        grid.set_style(Rect::new(x, y, width, 1), style);
    }
}

fn fill(grid: &mut Grid, area: Rect, bg: [u8; 3], clusters: &mut ClusterTable) {
    grid.fill(area, Style::new().fg(rgb(INK)).bg(rgb(bg)), ' ', clusters);
}

fn frame(grid: &mut Grid, area: Rect, line: [u8; 3], bg: [u8; 3], clusters: &mut ClusterTable) {
    if area.width < 2 || area.height < 2 {
        return;
    }
    let right = area.x + area.width - 1;
    let bottom = area.y + area.height - 1;
    let style = Style::new().fg(rgb(line)).bg(rgb(bg));
    for x in area.x + 1..right {
        grid.put_char(x, area.y, style, '─', clusters);
        grid.put_char(x, bottom, style, '─', clusters);
    }
    for y in area.y + 1..bottom {
        grid.put_char(area.x, y, style, '│', clusters);
        grid.put_char(right, y, style, '│', clusters);
    }
    grid.put_char(area.x, area.y, style, '╭', clusters);
    grid.put_char(right, area.y, style, '╮', clusters);
    grid.put_char(area.x, bottom, style, '╰', clusters);
    grid.put_char(right, bottom, style, '╯', clusters);
}

#[expect(
    clippy::too_many_arguments,
    reason = "small drawing helper for the example"
)]
fn hbar(
    grid: &mut Grid,
    x: u16,
    y: u16,
    width: u16,
    value: f64,
    ramp: &Ramp,
    phase: f32,
    clusters: &mut ClusterTable,
) {
    let eighths = (value.clamp(0.0, 1.0) * f64::from(width) * 8.0).round() as u32;
    for column in 0..width {
        let filled = eighths.saturating_sub(u32::from(column) * 8).min(8);
        let along = f32::from(column) / f32::from(width.max(2) - 1);
        let color = ramp.cycle(along * 0.7, phase);
        let (glyph, fg) = match filled {
            0 => ('·', mix(NIGHT, RIM, 0.6)),
            8 => ('█', color),
            partial => (H_EIGHTHS[partial as usize], color),
        };
        grid.put_char(
            x + column,
            y,
            Style::new().fg(rgb(fg)).bg(rgb(NIGHT)),
            glyph,
            clusters,
        );
    }
}

fn area_chart(
    grid: &mut Grid,
    area: Rect,
    points: &[f64],
    reveal: f32,
    ramp: &Ramp,
    phase: f32,
    clusters: &mut ClusterTable,
) {
    let rows = f64::from(area.height);
    for (column, value) in points.iter().enumerate().take(usize::from(area.width)) {
        let x = area.x + column as u16;
        let scaled = ((value - 0.15) / 0.8).clamp(0.0, 1.0);
        let level = (scaled * f64::from(reveal) * rows * 8.0).round() as u32;
        for row in 0..area.height {
            let from_bottom = u32::from(row);
            let filled = level.saturating_sub(from_bottom * 8).min(8);
            let y = area.y + area.height - 1 - row;
            if filled == 0 {
                if row.is_multiple_of(2) && column.is_multiple_of(4) {
                    grid.put_char(
                        x,
                        y,
                        Style::new().fg(rgb(mix(NIGHT, RIM, 0.35))).bg(rgb(NIGHT)),
                        '·',
                        clusters,
                    );
                }
                continue;
            }
            let height = f32::from(row) / f32::from(area.height.max(2) - 1);
            let mut color = ramp.cycle(height * 0.8, phase);
            // The top cell of each column is the line: brighter than the fill below it.
            let top = filled < 8 || level <= (from_bottom + 1) * 8;
            if top {
                color = mix(color, [255, 255, 255], 0.35);
            } else {
                color = mix(NIGHT, color, 0.35 + 0.5 * height);
            }
            let glyph = if filled == 8 {
                '█'
            } else {
                V_EIGHTHS[filled as usize]
            };
            grid.put_char(
                x,
                y,
                Style::new().fg(rgb(color)).bg(rgb(NIGHT)),
                glyph,
                clusters,
            );
        }
    }
}

impl App for Tour {
    fn update(&mut self, event: &Event) -> ControlFlow {
        if is_quit(event) {
            return ControlFlow::Break;
        }
        if let Event::Key(key) = event
            && key.code == KeyCode::Char(' ')
        {
            self.auto = false;
            self.switch_requested = true;
        }
        ControlFlow::Continue
    }

    fn render(&mut self, grid: &mut Grid, area: Rect, clusters: &mut ClusterTable) {
        self.draw(grid, area, clusters);
    }

    fn needs_animation_frames(&self) -> bool {
        true
    }
}

fn main() -> io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let at = args
        .iter()
        .position(|arg| arg == "--at")
        .and_then(|index| args.get(index + 1))
        .and_then(|value| value.parse::<u64>().ok())
        .map(Duration::from_millis);
    let policy = MotionPolicy::from_env();
    let (width, height) = terminal_size().unwrap_or((100, 32));
    if let Some(at) = at {
        let mut tour = Tour::new(policy, Some(at));
        let (grid, clusters) = render_once(&mut tour, width, height);
        writeln!(io::stdout().lock(), "{}", grid.display_text(&clusters))?;
        return Ok(());
    }
    run(
        Tour::new(policy, None),
        RunOptions::new(width, height).pixels(false),
    )
}
