// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use core::time::Duration;

use lunatui_core::{Color, Rect, oklab};

use crate::ease::Ease;

/// Time-based interpolation between two values (PRD §2.10).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tween<T> {
    from: T,
    to: T,
    duration: Duration,
    ease: Ease,
}

impl<T> Tween<T> {
    /// Builds a tween from `from` to `to` over `duration`.
    #[must_use]
    pub const fn new(from: T, to: T, duration: Duration, ease: Ease) -> Self {
        Self {
            from,
            to,
            duration,
            ease,
        }
    }

    /// Normalized duration used by the tween.
    #[must_use]
    pub const fn duration(&self) -> Duration {
        self.duration
    }
}

impl<T: Lerp> Tween<T> {
    /// Samples the tween at `elapsed` since the start.
    #[must_use]
    pub fn sample(self, elapsed: Duration) -> T {
        let eased = self.ease.apply(normalized(elapsed, self.duration));
        self.from.lerp(self.to, eased)
    }
}

/// A value that can be blended between two endpoints.
///
/// `progress` runs from 0 (`self`) to 1 (`to`); overshooting curves pass values a little
/// outside that range, which numbers follow and colors and cell positions clamp.
pub trait Lerp: Copy {
    /// The blend of `self` and `to` at `progress`.
    #[must_use]
    fn lerp(self, to: Self, progress: f32) -> Self;
}

impl Lerp for f32 {
    fn lerp(self, to: Self, progress: f32) -> Self {
        self + (to - self) * progress
    }
}

/// Blends sRGB triplets in `OKLab`.
impl Lerp for [u8; 3] {
    fn lerp(self, to: Self, progress: f32) -> Self {
        oklab::lerp_rgb(self, to, progress)
    }
}

/// Blends [`Color::Rgb`] values in `OKLab`; other kinds step at the end.
impl Lerp for Color {
    fn lerp(self, to: Self, progress: f32) -> Self {
        match (self, to) {
            (Color::Rgb(r0, g0, b0), Color::Rgb(r1, g1, b1)) => {
                let [red, green, blue] = oklab::lerp_rgb([r0, g0, b0], [r1, g1, b1], progress);
                Color::Rgb(red, green, blue)
            }
            _ if progress >= 1.0 => to,
            _ => self,
        }
    }
}

/// Moves each edge by the layout lerp rule: fractional cells floor toward the start.
impl Lerp for Rect {
    fn lerp(self, to: Self, progress: f32) -> Self {
        Rect::new(
            lerp_u16(self.x, to.x, progress),
            lerp_u16(self.y, to.y, progress),
            lerp_u16(self.width, to.width, progress),
            lerp_u16(self.height, to.height, progress),
        )
    }
}

pub(crate) fn normalized(elapsed: Duration, duration: Duration) -> f32 {
    if duration.is_zero() {
        return 1.0;
    }
    let progress = elapsed.as_secs_f32() / duration.as_secs_f32();
    progress.clamp(0.0, 1.0)
}

fn lerp_u16(from: u16, to: u16, progress: f32) -> u16 {
    if progress <= 0.0 {
        return from;
    }
    if progress >= 1.0 {
        return to;
    }
    if from <= to {
        from + fraction_floor(to - from, progress)
    } else {
        from - fraction_floor(from - to, progress)
    }
}

fn fraction_floor(span: u16, progress: f32) -> u16 {
    if span == 0 || progress <= 0.0 {
        return 0;
    }
    if progress >= 1.0 {
        return span;
    }
    let target = f64::from(span) * f64::from(progress);
    let mut low = 0_u16;
    let mut high = span;
    while low < high {
        let mid = low + (high - low) / 2;
        if f64::from(mid + 1) <= target {
            low = mid + 1;
        } else {
            high = mid;
        }
    }
    low
}
