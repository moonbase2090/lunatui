// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::Color;

/// The colour at `t + phase` on `ramp`, bouncing between the ends so a drifting `phase` never
/// shows a seam.
#[must_use]
pub fn cycle(ramp: &Ramp, t: f32, phase: f32) -> Color {
    let [red, green, blue] = ramp.cycle(t, phase);
    Color::Rgb(red, green, blue)
}

pub use lunatui_motion::Ramp;
