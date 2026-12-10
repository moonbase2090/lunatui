// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to zero or more first, and callers pass small positions"
)]
pub(crate) fn index(value: f64) -> usize {
    value.max(0.0) as usize
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to zero or more first, and callers pass cell counts"
)]
pub(crate) fn count(value: f64) -> u32 {
    value.max(0.0) as u32
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "the value is a unit fraction that an f32 holds closely enough to pick a colour"
)]
pub(crate) fn single(value: f64) -> f32 {
    value as f32
}

#[expect(
    clippy::cast_precision_loss,
    reason = "the index is a sample position far below 2^52"
)]
pub(crate) fn wide(value: usize) -> f64 {
    value as f64
}
