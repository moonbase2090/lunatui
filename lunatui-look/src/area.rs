// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::cmp::Ordering;

use lunatui_core::{Color, Rect, Style};
use lunatui_image::vector::El;
use lunatui_widgets::RenderCx;

use crate::{Ramp, cast, fade_color, interpolate, unit, vector};

const EIGHTHS: [&str; 8] = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];

/// A multi-row area chart: a bright top edge over a fill whose colour runs up the [`Ramp`] and
/// fades toward the ground at the bottom.
///
/// The series is read at each column's position with interpolation, so a changing `scroll`
/// eases the picture between samples. The top edge lands to an eighth of a row.
#[derive(Clone, Debug, PartialEq)]
pub struct Area<'a> {
    ramp: &'a Ramp,
    values: &'a [f64],
    bounds: (f64, f64),
    ground: Color,
    scroll: Option<f64>,
    phase: f32,
    fill: f32,
}

impl<'a> Area<'a> {
    /// An area chart of `values` between `bounds` (bottom, top), coloured by `ramp` on `ground`.
    #[must_use]
    pub const fn new(ramp: &'a Ramp, values: &'a [f64], bounds: (f64, f64), ground: Color) -> Self {
        Self {
            ramp,
            values,
            bounds,
            ground,
            scroll: None,
            phase: 0.0,
            fill: 0.3,
        }
    }

    /// Slides the window of samples left by `samples` (0 to 1 is one sample): at 0 the newest sample
    /// is just off the right edge, at 1 it sits on it. Without it the whole series is fitted.
    #[must_use]
    pub const fn scroll(mut self, samples: f64) -> Self {
        self.scroll = Some(samples);
        self
    }

    /// Shifts the colours along the ramp.
    #[must_use]
    pub const fn phase(mut self, phase: f32) -> Self {
        self.phase = phase;
        self
    }

    /// How far the fill sits toward the ground colour, 0 (as bright as the edge) to 1 (gone).
    #[must_use]
    pub const fn fill_fade(mut self, fill: f32) -> Self {
        self.fill = fill;
        self
    }

    /// Draws the chart over `area`.
    pub fn render(&self, area: Rect, cx: &mut RenderCx<'_>) {
        if area.width == 0 || area.height == 0 || self.values.len() < 2 {
            return;
        }
        let (bottom, top) = self.bounds;
        let range = (top - bottom).max(f64::EPSILON);
        let last = f64::from(u32::try_from(self.values.len() - 1).unwrap_or(u32::MAX));
        let cells = f64::from(area.width.saturating_sub(1).max(1));
        let rows = f64::from(area.height);
        let level = |across: f64| {
            let at = self.scroll.map_or(across * last, |slide| {
                (slide.clamp(0.0, 1.0) + across * (last - 1.0).max(0.0)).min(last)
            });
            ((interpolate(self.values, at) - bottom) / range).clamp(0.0, 1.0)
        };
        if vector::draw(cx, area, "Area chart", self.ground, |width, height| {
            let edge = vector::series(width, height, level);
            let mut fill = edge.clone();
            let (right, bottom) = (f64::from(width), f64::from(height));
            fill.extend([
                El::Line(vector::point(right, bottom)),
                El::Line(vector::point(0.0, bottom)),
                El::Close,
            ]);
            let gradient = |fade| {
                vector::gradient(vector::point(0.0, 0.0), vector::point(0.0, bottom), |at| {
                    let tone = crate::cycle(self.ramp, 0.05 + 0.5 * at, self.phase * 0.5);
                    fade_color(tone, self.ground, fade)
                })
            };
            Some(vec![
                vector::fill(fill, gradient(self.fill)?),
                vector::stroke(edge, gradient(0.0)?),
            ])
        }) {
            return;
        }
        for x in 0..area.width {
            let height = level(f64::from(x) / cells) * rows;
            let edge = whole_rows(height);
            for row in 0..area.height {
                let from_bottom = area.height - 1 - row;
                let y = area.y + row;
                let depth = 1.0 - f64::from(from_bottom) / rows;
                let tone = crate::cycle(
                    self.ramp,
                    unit(0.05 + 0.5 * (1.0 - depth)),
                    self.phase * 0.5,
                );
                let cell = match (from_bottom + 1).cmp(&edge) {
                    Ordering::Less => (
                        " ",
                        Style::new().bg(fade_color(tone, self.ground, self.fill)),
                    ),
                    Ordering::Equal => {
                        let covered = height - f64::from(from_bottom);
                        if covered >= 1.0 {
                            (" ", Style::new().bg(tone))
                        } else {
                            (
                                EIGHTHS[eighth(covered)],
                                Style::new().fg(tone).bg(self.ground),
                            )
                        }
                    }
                    Ordering::Greater => (" ", Style::new().bg(self.ground)),
                };
                cx.put_str(area.x + x, y, cell.0, cell.1);
            }
        }
    }
}

fn whole_rows(height: f64) -> u16 {
    u16::try_from(cast::index(height.ceil())).unwrap_or(u16::MAX)
}

fn eighth(covered: f64) -> usize {
    cast::index((covered * 8.0).ceil()).clamp(1, 8) - 1
}
