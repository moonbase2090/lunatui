// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

mod area;
mod bar;
mod cast;
mod fade;
mod ramp;
mod spark;
mod vector;

pub use area::Area;
pub use bar::GradientBar;
pub use fade::{fade_color, fade_rect, wipe};
pub use ramp::{Ramp, cycle};
pub use spark::Spark;
pub use vector::vector_probe;

pub(crate) fn rgb_of(color: lunatui_core::Color) -> Option<[u8; 3]> {
    match color {
        lunatui_core::Color::Rgb(r, g, b) => Some([r, g, b]),
        _ => None,
    }
}

pub(crate) fn interpolate(values: &[f64], at: f64) -> f64 {
    let Some(last) = values.len().checked_sub(1) else {
        return 0.0;
    };
    let at = at.clamp(0.0, cast::wide(last));
    let index = cast::index(at.floor()).min(last);
    let next = (index + 1).min(last);
    values[index] + (values[next] - values[index]) * (at - cast::wide(index))
}

pub(crate) fn unit(value: f64) -> f32 {
    cast::single(value.clamp(0.0, 1.0))
}

#[cfg(test)]
mod tests;
