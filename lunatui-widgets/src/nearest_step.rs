// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

pub(crate) fn nearest_step(count: u16, fraction: f64) -> u16 {
    let distance = |step: u16| (f64::from(step) / f64::from(count.max(1)) - fraction).abs();
    (0..=count)
        .min_by(|a, b| distance(*a).total_cmp(&distance(*b)))
        .unwrap_or(0)
}
