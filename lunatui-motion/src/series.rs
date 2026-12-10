// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use alloc::collections::VecDeque;
use alloc::vec::Vec;
use core::time::Duration;

use crate::value::{Timing, Value};

/// How points between samples are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Smooth {
    /// Straight lines between samples.
    Linear,
    /// A monotone cubic through the samples: smooth, and never overshoots a peak or dips
    /// below a trough, so a chart never shows a value the data did not have.
    #[default]
    Monotone,
}

/// A scrolling chart series that glides from one sample to the next.
///
/// Push a sample when it arrives. Instead of jumping one sample to the left, the window
/// scrolls over the [`Timing`] given at creation, and the new sample slides in from the
/// right edge. Samples may arrive faster than the scroll settles: the window start is a
/// [`Value`], so each push retargets it without a jump. [`resample`](Self::resample) gives
/// the visible window at any resolution (two points per cell for braille, one per pixel
/// column for a vector chart), so the scroll moves in sub-cell steps.
///
/// ```
/// use core::time::Duration;
/// use lunatui_motion::{Ease, Series, Smooth, Timing};
///
/// let ms = Duration::from_millis;
/// let mut cpu = Series::new(4, Timing::new(ms(500), Ease::Linear)).smooth(Smooth::Linear);
/// cpu.extend([1.0, 2.0, 3.0, 4.0]);
/// cpu.push(5.0, ms(1_000));
/// let mut points = Vec::new();
/// cpu.resample(ms(1_250), 4, &mut points);
/// assert_eq!(points, [1.5, 2.5, 3.5, 4.5]);
/// ```
#[derive(Clone, Debug)]
pub struct Series {
    samples: VecDeque<f64>,
    /// Absolute index of `samples[0]`.
    first: u64,
    /// Absolute index of the next sample to arrive.
    next: u64,
    len: usize,
    scroll: Timing,
    start: Value,
    smooth: Smooth,
}

impl Series {
    /// A window of `len` samples (at least two) that scrolls with `scroll`.
    #[must_use]
    pub fn new(len: usize, scroll: Timing) -> Self {
        let len = len.max(2);
        Self {
            samples: VecDeque::with_capacity(len + 2),
            first: 0,
            next: 0,
            len,
            scroll,
            start: Value::new(-to_f64(len)),
            smooth: Smooth::default(),
        }
    }

    /// Draws points between samples with `smooth`.
    #[must_use]
    pub const fn smooth(mut self, smooth: Smooth) -> Self {
        self.smooth = smooth;
        self
    }

    /// Adds history at once, with no scroll, for example when a chart opens on recorded data.
    pub fn extend(&mut self, values: impl IntoIterator<Item = f64>) {
        for value in values {
            self.samples.push_back(value);
            self.next += 1;
        }
        self.start.snap(self.target_start());
        self.prune(self.start.target());
    }

    /// Adds the newest sample at `now`; the window starts scrolling toward it.
    pub fn push(&mut self, value: f64, now: Duration) {
        self.samples.push_back(value);
        self.next += 1;
        self.start.retarget(self.target_start(), now, self.scroll);
        self.prune(self.start.get(now));
    }

    /// Replaces the newest sample without scrolling, for a point that keeps changing until
    /// the next one starts (the current turn, the current minute). Pass a [`Value`]'s eased
    /// reading to make that point glide. With no samples yet, this adds the first one.
    pub fn set_latest(&mut self, value: f64) {
        if let Some(last) = self.samples.back_mut() {
            *last = value;
        } else {
            self.extend([value]);
        }
    }

    /// The newest sample.
    #[must_use]
    pub fn latest(&self) -> Option<f64> {
        self.samples.back().copied()
    }

    /// The samples held, oldest first.
    pub fn samples(&self) -> impl Iterator<Item = f64> + '_ {
        self.samples.iter().copied()
    }

    /// Whether the window is still scrolling at `now`.
    #[must_use]
    pub fn is_moving(&self, now: Duration) -> bool {
        self.start.is_moving(now)
    }

    /// Writes `points` evenly spaced values across the visible window at `now` into `out`,
    /// replacing its contents. Before the window has filled, the oldest sample is repeated
    /// at the left.
    pub fn resample(&self, now: Duration, points: usize, out: &mut Vec<f64>) {
        out.clear();
        if points == 0 || self.samples.is_empty() {
            out.resize(points, 0.0);
            return;
        }
        let start = self.start.get(now) - to_f64_u64(self.first);
        let span = to_f64(self.len - 1);
        for point in 0..points {
            let along = if points == 1 {
                span
            } else {
                span * to_f64(point) / to_f64(points - 1)
            };
            out.push(self.at(start + along));
        }
    }

    fn target_start(&self) -> f64 {
        to_f64_u64(self.next) - to_f64(self.len)
    }

    /// Drops samples left of the visible window, keeping one for interpolation.
    fn prune(&mut self, visible_start: f64) {
        let keep_from = libm::floor(visible_start) - 1.0;
        while self.samples.len() > 2 && to_f64_u64(self.first) < keep_from {
            self.samples.pop_front();
            self.first += 1;
        }
    }

    fn at(&self, x: f64) -> f64 {
        let last = self.samples.len() - 1;
        if x <= 0.0 {
            return self.samples[0];
        }
        let floor = libm::floor(x);
        let index = to_index(floor).min(last);
        if index >= last {
            return self.samples[last];
        }
        let local = x - floor;
        let (low, high) = (self.samples[index], self.samples[index + 1]);
        if self.smooth == Smooth::Linear {
            return low + (high - low) * local;
        }
        let before = self.slope_at(index);
        let after = self.slope_at(index + 1);
        // The cubic stays between its two samples; the clamp only removes rounding.
        hermite(low, high, before, after, local).clamp(low.min(high), low.max(high))
    }

    /// Fritsch–Carlson tangent at sample `index`: zero at a local peak or trough.
    fn slope_at(&self, index: usize) -> f64 {
        let last = self.samples.len() - 1;
        let left = (index > 0).then(|| self.samples[index] - self.samples[index - 1]);
        let right = (index < last).then(|| self.samples[index + 1] - self.samples[index]);
        match (left, right) {
            (Some(left), Some(right)) => {
                if left * right <= 0.0 {
                    0.0
                } else {
                    2.0 * left * right / (left + right)
                }
            }
            (Some(one), None) | (None, Some(one)) => one,
            (None, None) => 0.0,
        }
    }
}

fn hermite(low: f64, high: f64, before: f64, after: f64, t: f64) -> f64 {
    let t2 = t * t;
    let t3 = t2 * t;
    (2.0 * t3 - 3.0 * t2 + 1.0) * low
        + (t3 - 2.0 * t2 + t) * before
        + (-2.0 * t3 + 3.0 * t2) * high
        + (t3 - t2) * after
}

/// Blends two series point by point into `out`, for a chart moving from one data set to
/// another. The shorter series is stretched to the longer one's length first.
pub fn blend_series(from: &[f64], to: &[f64], progress: f32, out: &mut Vec<f64>) {
    out.clear();
    let points = from.len().max(to.len());
    let progress = f64::from(if progress.is_nan() { 0.0 } else { progress });
    for point in 0..points {
        let a = stretch(from, point, points);
        let b = stretch(to, point, points);
        out.push(a + (b - a) * progress);
    }
}

fn stretch(values: &[f64], point: usize, points: usize) -> f64 {
    match values.len() {
        0 => 0.0,
        1 => values[0],
        len if len == points => values[point],
        len => {
            let x = to_f64(point) * to_f64(len - 1) / to_f64(points.max(2) - 1);
            let floor = libm::floor(x);
            let index = to_index(floor).min(len - 2);
            let local = x - to_f64(index);
            values[index] + (values[index + 1] - values[index]) * local
        }
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "chart windows and point counts are far below 2^52"
)]
fn to_f64(value: usize) -> f64 {
    value as f64
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "callers pass a non-negative floor within the window"
)]
fn to_index(floor: f64) -> usize {
    floor as usize
}

#[expect(
    clippy::cast_precision_loss,
    reason = "sample counts stay far below 2^52"
)]
fn to_f64_u64(value: u64) -> f64 {
    value as f64
}
