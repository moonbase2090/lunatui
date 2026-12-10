// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use core::time::Duration;

use crate::motion::MotionPolicy;
use crate::value::Timing;

/// Items that enter one after another: item `i` starts `i × step` after the first.
///
/// Each item runs the same [`Timing`]; the step is usually shorter than the duration, so the
/// next item starts before the last one settles. Durations and steps here have no cap, so a
/// long list may take as long as it needs.
///
/// ```
/// use core::time::Duration;
/// use lunatui_motion::{Ease, Stagger, Timing};
///
/// let ms = Duration::from_millis;
/// let panels = Stagger::new(ms(90), Timing::new(ms(360), Ease::OutCubic));
/// assert_eq!(panels.progress(0, ms(360)), 1.0);
/// assert_eq!(panels.progress(2, ms(180)), 0.0);
/// assert_eq!(panels.total(4), ms(90 * 3 + 360));
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Stagger {
    step: Duration,
    timing: Timing,
}

impl Stagger {
    /// Items `step` apart, each moving with `timing` (its delay offsets the whole set).
    #[must_use]
    pub const fn new(step: Duration, timing: Timing) -> Self {
        Self { step, timing }
    }

    /// The same stagger under `policy`: reduced motion shows every item at its end at once.
    #[must_use]
    pub const fn with_policy(self, policy: MotionPolicy) -> Self {
        if policy.is_reduced() {
            Self::new(Duration::ZERO, Timing::INSTANT)
        } else {
            self
        }
    }

    /// When item `index` starts, counted from the start of the set.
    #[must_use]
    pub fn start(&self, index: usize) -> Duration {
        let index = u32::try_from(index).unwrap_or(u32::MAX);
        self.timing
            .delay
            .saturating_add(self.step.saturating_mul(index))
    }

    /// Eased progress of item `index`, 0 to 1, at `elapsed` since the set started.
    #[must_use]
    pub fn progress(&self, index: usize, elapsed: Duration) -> f32 {
        let item = Timing {
            delay: self.start(index),
            ..self.timing
        };
        item.progress(elapsed)
    }

    /// When the last of `count` items settles.
    #[must_use]
    pub fn total(&self, count: usize) -> Duration {
        if count == 0 {
            return Duration::ZERO;
        }
        self.start(count - 1).saturating_add(self.timing.duration)
    }

    /// Whether all `count` items have settled at `elapsed`.
    #[must_use]
    pub fn is_done(&self, count: usize, elapsed: Duration) -> bool {
        elapsed >= self.total(count)
    }
}

/// Rows an entering item still has to travel at `progress`, for a slide-in from `rows`
/// away; reaches 0 at the end.
#[must_use]
pub fn slide_offset(progress: f32, rows: u16) -> u16 {
    let left = (1.0 - progress.clamp(0.0, 1.0)) * f32::from(rows);
    // In range by the clamp above.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "left is within 0..=rows"
    )]
    let rounded = libm::roundf(left) as u16;
    rounded.min(rows)
}

/// The order in which a border draws itself in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum BorderDraw {
    /// One stroke clockwise from the top-left corner.
    Clockwise,
    /// Two strokes from the middle of the top edge, down both sides, meeting at the bottom.
    #[default]
    FromTop,
}

impl BorderDraw {
    /// Where the border cell at column `x`, row `y` of a `width × height` box sits along the
    /// drawing, from 0 (drawn first) to 1 (drawn last); `None` for a cell inside the box.
    ///
    /// Draw a border cell when its position is at most the draw-in progress.
    #[must_use]
    pub fn position(self, width: u16, height: u16, x: u16, y: u16) -> Option<f32> {
        if width == 0 || height == 0 || x >= width || y >= height {
            return None;
        }
        let (w, h) = (u32::from(width), u32::from(height));
        let (x, y) = (u32::from(x), u32::from(y));
        let on_edge = x == 0 || y == 0 || x == w - 1 || y == h - 1;
        if !on_edge {
            return None;
        }
        let length = perimeter(w, h);
        if length <= 1 {
            return Some(0.0);
        }
        let along = clockwise_index(w, h, x, y);
        let position = match self {
            Self::Clockwise => ratio(along, length - 1),
            Self::FromTop => {
                // Doubled units, so the centre of an even-width top edge sits between cells.
                let (along, length, centre) = (2 * along, 2 * length, w - 1);
                let distance = (along + length - centre) % length;
                let mirrored = distance.min(length - distance);
                ratio(mirrored, length / 2)
            }
        };
        Some(position.clamp(0.0, 1.0))
    }
}

fn perimeter(w: u32, h: u32) -> u32 {
    if w == 1 || h == 1 {
        w * h
    } else {
        2 * (w + h) - 4
    }
}

fn clockwise_index(w: u32, h: u32, x: u32, y: u32) -> u32 {
    if y == 0 {
        x
    } else if x == w - 1 {
        (w - 1) + y
    } else if y == h - 1 {
        (w - 1) + (h - 1) + (w - 1 - x)
    } else {
        2 * (w - 1) + (h - 1) + (h - 1 - y)
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "perimeters of terminal boxes are far below 2^24"
)]
fn ratio(part: u32, whole: u32) -> f32 {
    if whole == 0 {
        0.0
    } else {
        part as f32 / whole as f32
    }
}
