// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

/// Where a [`Wipe`] starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum WipeFrom {
    /// The left edge, moving right.
    #[default]
    Left,
    /// The right edge, moving left.
    Right,
    /// The top edge, moving down.
    Top,
    /// The bottom edge, moving up.
    Bottom,
    /// The centre, growing outward as a ring (in cell units, with cells treated as twice as
    /// tall as they are wide).
    Centre,
}

/// A mask that uncovers a new screen over an old one, with a soft edge.
///
/// [`coverage`](Self::coverage) says how much of the new screen shows in each cell: 0 shows
/// the old cell, 1 the new one, and the cells along the edge blend the two colors (see
/// [`mix`](crate::mix)) so the edge reads as soft rather than stepped.
///
/// ```
/// use lunatui_motion::{Wipe, WipeFrom};
///
/// let wipe = Wipe::new(WipeFrom::Left, 4.0);
/// assert_eq!(wipe.coverage(0.0, 20, 5, 0, 0), 0.0);
/// assert_eq!(wipe.coverage(1.0, 20, 5, 19, 4), 1.0);
/// assert!(wipe.coverage(0.5, 20, 5, 0, 0) > wipe.coverage(0.5, 20, 5, 19, 0));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wipe {
    from: WipeFrom,
    softness: f32,
}

impl Wipe {
    /// A wipe from `from` whose edge blends over `softness` cells (at least one).
    #[must_use]
    pub const fn new(from: WipeFrom, softness: f32) -> Self {
        Self {
            from,
            softness: if softness >= 1.0 { softness } else { 1.0 },
        }
    }

    /// How much of the new screen shows at column `x`, row `y` of a `width × height` area when
    /// the wipe is `progress` (0 to 1) of the way through.
    #[must_use]
    pub fn coverage(&self, progress: f32, width: u16, height: u16, x: u16, y: u16) -> f32 {
        let progress = if progress.is_nan() {
            0.0
        } else {
            progress.clamp(0.0, 1.0)
        };
        if progress >= 1.0 {
            return 1.0;
        }
        let (w, h) = (f32::from(width), f32::from(height));
        let (cx, cy) = (f32::from(x) + 0.5, f32::from(y) + 0.5);
        let (place, extent) = match self.from {
            WipeFrom::Left => (cx, w),
            WipeFrom::Right => (w - cx, w),
            WipeFrom::Top => (cy, h),
            WipeFrom::Bottom => (h - cy, h),
            WipeFrom::Centre => {
                let dx = cx - w / 2.0;
                let dy = (cy - h / 2.0) * 2.0;
                let reach = libm::sqrtf((w / 2.0) * (w / 2.0) + h * h);
                (libm::sqrtf(dx * dx + dy * dy), reach)
            }
        };
        let edge = progress * (extent + self.softness);
        ((edge - place) / self.softness).clamp(0.0, 1.0)
    }
}
