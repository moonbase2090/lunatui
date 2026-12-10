// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Color, Rect, Style};
use lunatui_widgets::RenderCx;

use crate::{Ramp, cast, unit, vector};

const EIGHTHS: [&str; 8] = ["▏", "▎", "▍", "▌", "▋", "▊", "▉", "█"];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    amount: f64,
    from: f32,
    to: f32,
    solid: Option<Color>,
}

/// A bar of parts that each run a gradient along the shared [`Ramp`].
///
/// A part covers `amount` of the whole. Its colour runs from ramp position `from` at its left
/// edge to `to` at its right, shifted by the bar's phase, so a changing phase moves colour
/// through the bar. Edges land to an eighth of a cell. The tail past the last part is dotted.
#[derive(Clone, Debug, PartialEq)]
pub struct GradientBar<'a> {
    ramp: &'a Ramp,
    total: f64,
    parts: Vec<Part>,
    phase: f32,
    ground: Color,
    tail: Color,
}

impl<'a> GradientBar<'a> {
    /// A bar whose full width stands for `total`, coloured by `ramp` on `ground`.
    #[must_use]
    pub fn new(ramp: &'a Ramp, total: f64, ground: Color) -> Self {
        Self {
            ramp,
            total: total.max(0.0),
            parts: Vec::new(),
            phase: 0.0,
            ground,
            tail: ground,
        }
    }

    /// Adds a part of `amount` whose gradient runs from ramp position `from` to `to`.
    #[must_use]
    pub fn part(mut self, amount: f64, from: f32, to: f32) -> Self {
        self.parts.push(Part {
            amount: amount.max(0.0),
            from,
            to,
            solid: None,
        });
        self
    }

    /// Adds a gap of `amount` in `color`, to set parts apart.
    #[must_use]
    pub fn gap(mut self, amount: f64, color: Color) -> Self {
        self.parts.push(Part {
            amount: amount.max(0.0),
            from: 0.0,
            to: 0.0,
            solid: Some(color),
        });
        self
    }

    /// Shifts every colour along the ramp by `phase`.
    #[must_use]
    pub const fn phase(mut self, phase: f32) -> Self {
        self.phase = phase;
        self
    }

    /// The colour of the dotted tail.
    #[must_use]
    pub const fn tail(mut self, tail: Color) -> Self {
        self.tail = tail;
        self
    }

    fn edges(&self, steps: u32) -> Vec<(u32, usize)> {
        let mut edges = Vec::with_capacity(self.parts.len());
        let mut used = 0.0;
        let mut at = 0;
        for (index, part) in self.parts.iter().enumerate() {
            used += part.amount;
            let share = if self.total > 0.0 {
                (used / self.total).min(1.0)
            } else {
                0.0
            };
            let end = eighths(share, steps);
            if end > at {
                edges.push((end, index));
                at = end;
            }
        }
        edges
    }

    fn shade(&self, part: usize, fraction: f32) -> Color {
        let Part {
            from, to, solid, ..
        } = self.parts[part];
        solid.unwrap_or_else(|| self.ramp.cycle(from + (to - from) * fraction, self.phase))
    }

    fn color(&self, part: usize, x: u16, start: u32, end: u32) -> Color {
        let span = f64::from(end.saturating_sub(start).max(1));
        let here = f64::from(u32::from(x) * 8 + 4) - f64::from(start);
        self.shade(part, unit(here / span))
    }

    /// Draws the bar across every row of `area`.
    pub fn render(&self, area: Rect, cx: &mut RenderCx<'_>) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let steps = u32::from(area.width) * 8;
        let edges = self.edges(steps);
        let mut starts = Vec::with_capacity(edges.len());
        let mut begin = 0;
        for edge in &edges {
            starts.push(begin);
            begin = edge.0;
        }
        if !edges.is_empty()
            && vector::draw(cx, area, "Gradient bar", |width, height| {
                let scale = f64::from(width) / f64::from(steps);
                edges
                    .iter()
                    .zip(&starts)
                    .map(|(&(end, part), &start)| {
                        let left = f64::from(start) * scale;
                        let right = f64::from(end) * scale;
                        let paint = match self.parts[part].solid {
                            Some(color) => vector::solid(color),
                            None => vector::gradient(
                                vector::point(left, 0.0),
                                vector::point(right, 0.0),
                                |at| self.shade(part, at),
                            ),
                        }?;
                        Some(vector::rect(left, right, f64::from(height), paint))
                    })
                    .collect()
            })
        {
            cx.fill(area, Style::new().bg(self.ground), ' ');
            let tail = u16::try_from(begin.div_ceil(8)).unwrap_or(area.width);
            for x in tail..area.width {
                for row in 0..area.height {
                    cx.put_str(
                        area.x + x,
                        area.y + row,
                        "·",
                        Style::new().fg(self.tail).bg(self.ground),
                    );
                }
            }
            return;
        }
        for x in 0..area.width {
            let cell_start = u32::from(x) * 8;
            let cell_end = cell_start + 8;
            let at = edges.iter().position(|edge| edge.0 > cell_start);
            let (style, glyph) = match at {
                None => (Style::new().fg(self.tail).bg(self.ground), "·"),
                Some(index) => {
                    let (edge, part) = edges[index];
                    let here = self.color(part, x, starts[index], edge);
                    if edge >= cell_end {
                        (Style::new().bg(here), " ")
                    } else {
                        let behind = edges.get(index + 1).map_or(self.ground, |next| {
                            self.color(next.1, x, starts[index + 1], next.0)
                        });
                        let covered = usize::try_from(edge - cell_start).unwrap_or(1);
                        (
                            Style::new().fg(here).bg(behind),
                            EIGHTHS[covered.saturating_sub(1).min(7)],
                        )
                    }
                }
            };
            for row in 0..area.height {
                cx.put_str(area.x + x, area.y + row, glyph, style);
            }
        }
    }
}

fn eighths(share: f64, steps: u32) -> u32 {
    cast::count((share.clamp(0.0, 1.0) * f64::from(steps)).round())
}
