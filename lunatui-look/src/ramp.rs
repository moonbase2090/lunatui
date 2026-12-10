// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Color, oklab};

/// A multi-stop colour ramp blended in `OKLab`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ramp {
    stops: Vec<[u8; 3]>,
}

impl Ramp {
    /// A ramp through `stops`, evenly spaced. An empty list gives a single black stop.
    #[must_use]
    pub fn new(stops: &[[u8; 3]]) -> Self {
        let stops = if stops.is_empty() {
            vec![[0, 0, 0]]
        } else {
            stops.to_vec()
        };
        Self { stops }
    }

    /// The colour at `t`, where 0 is the first stop and 1 the last; `t` is clamped.
    #[must_use]
    pub fn rgb(&self, t: f32) -> [u8; 3] {
        let last = self.stops.len() - 1;
        if last == 0 || t.is_nan() || t <= 0.0 {
            return self.stops[0];
        }
        if t >= 1.0 {
            return self.stops[last];
        }
        let scaled = t * f32::from(u16::try_from(last).unwrap_or(u16::MAX));
        let low = whole_stop(scaled).min(last - 1);
        let local = scaled - f32::from(u16::try_from(low).unwrap_or(u16::MAX));
        oklab::lerp_rgb(self.stops[low], self.stops[low + 1], local)
    }

    /// Like [`rgb`](Self::rgb), as a [`Color`].
    #[must_use]
    pub fn at(&self, t: f32) -> Color {
        let [r, g, b] = self.rgb(t);
        Color::Rgb(r, g, b)
    }

    /// The colour at `t + phase`, bouncing between the ends so a drifting `phase` never shows a
    /// seam.
    #[must_use]
    pub fn cycle(&self, t: f32, phase: f32) -> Color {
        let shifted = (t + phase).rem_euclid(2.0);
        self.at(if shifted > 1.0 {
            2.0 - shifted
        } else {
            shifted
        })
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "scaled is at least zero and below the stop count"
)]
fn whole_stop(scaled: f32) -> usize {
    scaled.floor() as usize
}
