// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Color, Rect, Style};
use lunatui_widgets::RenderCx;

use crate::{Ramp, interpolate};

const LEVELS: [&str; 8] = ["▁", "▂", "▃", "▄", "▅", "▆", "▇", "█"];

/// A one-row sparkline of eight-level blocks coloured along a [`Ramp`].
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

    /// Draws one row at the top of `area`.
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
        let last = f64::from(u32::try_from(self.values.len() - 1).unwrap_or(u32::MAX));
        let cells = f64::from(area.width.saturating_sub(1).max(1));
        for x in 0..area.width {
            let across = f64::from(x) / cells;
            let at = self.scroll.map_or(across * last, |slide| {
                (slide.clamp(0.0, 1.0) + across * (last - 1.0).max(0.0)).min(last)
            });
            let level = (interpolate(self.values, at) - low) / span;
            let glyph = LEVELS[level_index(level)];
            let color = self.ramp.cycle(crate::unit(across), self.phase);
            cx.put_str(
                area.x + x,
                area.y,
                glyph,
                Style::new().fg(color).bg(self.ground),
            );
        }
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "level is clamped to 0..1 before scaling to 0..7"
)]
fn level_index(level: f64) -> usize {
    (level.clamp(0.0, 1.0) * 7.0).round() as usize
}
