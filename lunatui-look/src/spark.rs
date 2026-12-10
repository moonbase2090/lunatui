// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Color, Rect, Style};
use lunatui_widgets::RenderCx;

use crate::{Ramp, cast, interpolate, vector};

/// A one-row sparkline of braille dots, two samples per cell, coloured along a [`Ramp`].
///
/// Each cell reads the series at its own position, interpolating between samples, so
/// [`scroll`](Self::scroll) slides the line smoothly between two sample times.
#[derive(Clone, Debug, PartialEq)]
pub struct Spark<'a> {
    ramp: &'a Ramp,
    values: &'a [f64],
    ground: Color,
    least_span: f64,
    scroll: Option<f64>,
    phase: f32,
}

impl<'a> Spark<'a> {
    /// A sparkline of `values` coloured by `ramp` on `ground`.
    #[must_use]
    pub const fn new(ramp: &'a Ramp, values: &'a [f64], ground: Color) -> Self {
        Self {
            ramp,
            values,
            ground,
            least_span: 1.0,
            scroll: None,
            phase: 0.0,
        }
    }

    /// The smallest value range the full height stands for, so a flat series stays low.
    #[must_use]
    pub const fn least_span(mut self, span: f64) -> Self {
        self.least_span = span;
        self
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

    /// Draws one row at the top of `area`, two samples per cell in braille dots filled from the
    /// bottom up.
    pub fn render(&self, area: Rect, cx: &mut RenderCx<'_>) {
        if area.width == 0 || area.height == 0 || self.values.len() < 2 {
            return;
        }
        let low = self.values.iter().copied().fold(f64::INFINITY, f64::min);
        let high = self
            .values
            .iter()
            .copied()
            .fold(f64::NEG_INFINITY, f64::max);
        let span = (high - low).max(self.least_span);
        let last = cast::wide(self.values.len() - 1);
        let columns = u32::from(area.width) * 2;
        let steps = f64::from(columns.saturating_sub(1).max(1));
        let level = |across: f64| {
            let at = self.scroll.map_or(across * last, |slide| {
                (slide.clamp(0.0, 1.0) + across * (last - 1.0).max(0.0)).min(last)
            });
            (interpolate(self.values, at) - low) / span
        };
        let row = Rect::new(area.x, area.y, area.width, 1);
        if vector::draw(cx, row, "Sparkline", |width, height| {
            let paint = vector::gradient(
                vector::point(0.0, 0.0),
                vector::point(f64::from(width), 0.0),
                |at| self.ramp.cycle(at, self.phase),
            )?;
            Some(vec![vector::stroke(
                vector::series(width, height, level),
                paint,
            )])
        }) {
            cx.fill(row, Style::new().bg(self.ground), ' ');
            return;
        }
        for x in 0..area.width {
            let cell = u32::from(x) * 2;
            let bits = fill(&LEFT, dots(level(f64::from(cell) / steps)))
                | fill(&RIGHT, dots(level(f64::from(cell + 1) / steps)));
            let glyph = char::from_u32(0x2800 + bits).unwrap_or(' ');
            let color = self.ramp.cycle(
                crate::unit(f64::from(x) / f64::from(area.width.max(2) - 1)),
                self.phase,
            );
            let mut text = [0_u8; 4];
            cx.put_str(
                area.x + x,
                area.y,
                glyph.encode_utf8(&mut text),
                Style::new().fg(color).bg(self.ground),
            );
        }
    }
}

const LEFT: [u32; 4] = [0x01, 0x02, 0x04, 0x40];
const RIGHT: [u32; 4] = [0x08, 0x10, 0x20, 0x80];

fn dots(level: f64) -> u32 {
    cast::count(1.0 + (level.clamp(0.0, 1.0) * 3.0).round())
}

fn fill(column: &[u32; 4], height: u32) -> u32 {
    column
        .iter()
        .rev()
        .take(usize::try_from(height).unwrap_or(4))
        .fold(0, |bits, dot| bits | dot)
}
