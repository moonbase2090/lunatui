// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! Painters that share one colour ramp: a gradient bar, a one-row sparkline and a multi-row
//! area chart, plus helpers that fade or wipe a region for a staggered reveal.
//!
//! The painters hold no clocks. Callers ease their own numbers and pass the current value and a
//! `phase` in, so the same data drives a cell render today and another render mode later.

mod area;
mod bar;
mod fade;
mod ramp;
mod spark;

pub use area::Area;
pub use bar::GradientBar;
pub use fade::{fade_color, fade_rect, wipe};
pub use ramp::Ramp;
pub use spark::Spark;

pub(crate) fn rgb_of(color: lunatui_core::Color) -> Option<[u8; 3]> {
    match color {
        lunatui_core::Color::Rgb(r, g, b) => Some([r, g, b]),
        _ => None,
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "series positions are small non-negative indexes"
)]
pub(crate) fn interpolate(values: &[f64], at: f64) -> f64 {
    let Some(last) = values.len().checked_sub(1) else {
        return 0.0;
    };
    let at = at.clamp(0.0, last as f64);
    let index = (at.floor() as usize).min(last);
    let next = (index + 1).min(last);
    values[index] + (values[next] - values[index]) * (at - index as f64)
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the value is clamped to 0..1 first"
)]
pub(crate) fn unit(value: f64) -> f32 {
    value.clamp(0.0, 1.0) as f32
}

#[cfg(test)]
mod tests;
