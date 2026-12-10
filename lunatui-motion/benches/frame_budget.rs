// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! One animation frame of a 100x40 screen of gradient bars, against the 16.6 ms budget.
//!
//! Each frame samples 40 eased bar values (retargeted every 30 frames, so several motions
//! are always in flight), colors every cell from a flowing `OKLCH` ramp, writes 4,000 cells
//! with eighth-block edges, then draws the header border in with an outline effect.
//! `cargo bench -p lunatui-motion --bench frame_budget`.

use core::time::Duration;
use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use lunatui_core::{ClusterTable, Color, Grid, Rect, Style};
use lunatui_motion::effect::{Effect, Palette};
use lunatui_motion::{BorderDraw, Ease, FrameClock, Keyed, Ramp, Space, Timing};

const WIDTH: u16 = 100;
const HEIGHT: u16 = 40;
const EIGHTHS: [char; 8] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉'];

struct Scene {
    clock: FrameClock,
    frame: u64,
    bars: Keyed<u16>,
    ramp: Ramp,
    grid: Grid,
    clusters: ClusterTable,
}

impl Scene {
    fn new() -> Self {
        let mut bars = Keyed::new(Timing::new(Duration::from_millis(450), Ease::OutCubic));
        for row in 0..HEIGHT {
            bars.set(row, 0.5, Duration::ZERO);
        }
        Self {
            clock: FrameClock::fps60(),
            frame: 0,
            bars,
            ramp: Ramp::new(&[
                [52, 211, 196],
                [86, 156, 255],
                [168, 110, 255],
                [255, 96, 178],
            ])
            .space(Space::Oklch),
            grid: Grid::new(WIDTH, HEIGHT),
            clusters: ClusterTable::new(),
        }
    }

    fn frame(&mut self) {
        self.frame += 1;
        let now = self.clock.tick(self.clock.slot_time(self.frame)).time;
        if self.frame.is_multiple_of(30) {
            for row in 0..HEIGHT {
                let seed = (self.frame / 30) * 131 + u64::from(row) * 17;
                let target = f64::from(u32::try_from(seed % 97).unwrap_or(0)) / 96.0;
                self.bars.set(row, target, now);
            }
        }
        let phase = now.as_secs_f32() * 0.2;
        for row in 0..HEIGHT {
            let value = self.bars.get(&row, now).unwrap_or_default().clamp(0.0, 1.0);
            let eighths = (value * f64::from(WIDTH) * 8.0).round();
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "value is clamped to 0..=1, so eighths is within 0..=800"
            )]
            let eighths = eighths as u32;
            for column in 0..WIDTH {
                let filled = eighths.saturating_sub(u32::from(column) * 8).min(8);
                let [r, g, b] = self
                    .ramp
                    .cycle(f32::from(column) / f32::from(WIDTH - 1), phase);
                let glyph = match filled {
                    8 => '█',
                    partial => EIGHTHS[usize::try_from(partial).unwrap_or(0)],
                };
                let style = Style::new()
                    .fg(Color::Rgb(r, g, b))
                    .bg(Color::Rgb(12, 14, 30));
                self.grid
                    .put_char(column, row, style, glyph, &mut self.clusters);
            }
        }
        let palette = Palette::new([214, 219, 240], [12, 14, 30]);
        Effect::outline(
            BorderDraw::FromTop,
            Duration::from_millis(700),
            Ease::OutCubic,
        )
        .reversed()
        .render(now, &mut self.grid, Rect::new(0, 0, WIDTH, 3), &palette);
    }
}

fn frame_budget(criterion: &mut Criterion) {
    let mut scene = Scene::new();
    criterion.bench_function("motion_frame_100x40_bars", |bench| {
        bench.iter(|| {
            scene.frame();
            black_box(&scene.grid);
        });
    });
}

criterion_group!(benches, frame_budget);
criterion_main!(benches);
