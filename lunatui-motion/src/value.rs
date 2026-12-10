// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use core::time::Duration;

use crate::ease::Ease;
use crate::motion::MotionPolicy;
use crate::tween::{Lerp, normalized};

/// How a change plays out: how long, along which curve, after how much delay.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Timing {
    /// Time from the start of the motion to its end, after the delay.
    pub duration: Duration,
    /// Curve the progress follows.
    pub ease: Ease,
    /// Time before the motion starts.
    pub delay: Duration,
}

impl Timing {
    /// Motion over `duration` along `ease`, with no delay.
    #[must_use]
    pub const fn new(duration: Duration, ease: Ease) -> Self {
        Self {
            duration,
            ease,
            delay: Duration::ZERO,
        }
    }

    /// No motion: every change lands at once.
    pub const INSTANT: Self = Self::new(Duration::ZERO, Ease::Linear);

    /// The same motion, starting `delay` later.
    #[must_use]
    pub const fn delayed(self, delay: Duration) -> Self {
        Self { delay, ..self }
    }

    /// The same motion under `policy`: reduced motion drops the duration and delay, so every
    /// change lands on its end state at once.
    #[must_use]
    pub const fn with_policy(self, policy: MotionPolicy) -> Self {
        if policy.is_reduced() {
            Self::INSTANT
        } else {
            self
        }
    }

    /// Time from the start until the motion ends, delay included.
    #[must_use]
    pub const fn total(&self) -> Duration {
        self.duration.saturating_add(self.delay)
    }

    /// Eased progress, 0 to 1, at `elapsed` since the motion was started.
    #[must_use]
    pub fn progress(&self, elapsed: Duration) -> f32 {
        self.ease.apply(self.linear(elapsed))
    }

    fn linear(&self, elapsed: Duration) -> f32 {
        elapsed
            .checked_sub(self.delay)
            .map_or(0.0, |moving| normalized(moving, self.duration))
    }
}

/// The most retargets a [`Value`] blends at once; older ones fold together.
pub const MAX_LAYERS: usize = 6;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Layer {
    offset: f64,
    start: Duration,
    timing: Timing,
}

impl Layer {
    const IDLE: Self = Self {
        offset: 0.0,
        start: Duration::ZERO,
        timing: Timing::INSTANT,
    };

    fn linear(&self, now: Duration) -> f32 {
        self.timing.linear(now.saturating_sub(self.start))
    }

    fn remaining(&self, now: Duration) -> f64 {
        self.offset * f64::from(1.0 - self.timing.ease.apply(self.linear(now)))
    }

    fn velocity(&self, now: Duration) -> f64 {
        let seconds = self.timing.duration.as_secs_f64();
        let elapsed = now.saturating_sub(self.start);
        if seconds <= 0.0 || elapsed < self.timing.delay || elapsed >= self.timing.total() {
            return 0.0;
        }
        -self.offset * f64::from(self.timing.ease.slope(self.linear(now))) / seconds
    }

    fn ends_at(&self) -> Duration {
        self.start.saturating_add(self.timing.total())
    }
}

/// A number that glides to each new target.
///
/// Retarget it as often as data arrives. Each retarget adds the jump from the old target to
/// the new one as an offset that decays along the new timing, while earlier offsets keep
/// decaying along theirs. So the value never jumps, its speed never jumps, and each motion
/// keeps the shape of its own curve (the additive approach used by platform UI toolkits).
///
/// At most [`MAX_LAYERS`] motions blend at once. A retarget beyond that folds the two oldest
/// into one that restarts on the newer one's timing, at once even if it was still in its
/// delay. The value stays continuous through a fold, but its speed can change there, so
/// speed is continuous only while fewer than [`MAX_LAYERS`] motions overlap.
/// A value made with [`new`](Self::new) shows that number on the first frame with no motion.
///
/// ```
/// use core::time::Duration;
/// use lunatui_motion::{Ease, Timing, Value};
///
/// let ms = Duration::from_millis;
/// let mut used = Value::new(0.0);
/// used.retarget(1_000.0, ms(0), Timing::new(ms(400), Ease::OutCubic));
/// assert!(used.get(ms(200)) > 500.0);
/// assert_eq!(used.get(ms(400)), 1_000.0);
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Value {
    to: f64,
    layers: [Layer; MAX_LAYERS],
    len: usize,
}

impl Value {
    /// A value at rest on `value`.
    #[must_use]
    pub const fn new(value: f64) -> Self {
        Self {
            to: value,
            layers: [Layer::IDLE; MAX_LAYERS],
            len: 0,
        }
    }

    /// Starts moving toward `to` at `now`, from wherever the value is.
    pub fn retarget(&mut self, to: f64, now: Duration, timing: Timing) {
        self.prune(now);
        let offset = self.to - to;
        self.to = to;
        if offset == 0.0 {
            return;
        }
        if timing.total().is_zero() {
            self.len = 0;
            return;
        }
        if self.len == MAX_LAYERS {
            self.fold_oldest(now);
        }
        self.layers[self.len] = Layer {
            offset,
            start: now,
            timing,
        };
        self.len += 1;
    }

    /// Like [`retarget`](Self::retarget), but does nothing when `to` is already the target,
    /// so calling it every frame with the same data does not restart the motion.
    pub fn set(&mut self, to: f64, now: Duration, timing: Timing) {
        if to.to_bits() != self.to.to_bits() {
            self.retarget(to, now, timing);
        }
    }

    /// Jumps to `value` and stops.
    pub fn snap(&mut self, value: f64) {
        *self = Self::new(value);
    }

    /// The value at `now`.
    #[must_use]
    pub fn get(&self, now: Duration) -> f64 {
        self.to
            + self.layers[..self.len]
                .iter()
                .map(|layer| layer.remaining(now))
                .sum::<f64>()
    }

    /// Speed at `now`, in value units per second.
    #[must_use]
    pub fn velocity(&self, now: Duration) -> f64 {
        self.layers[..self.len]
            .iter()
            .map(|layer| layer.velocity(now))
            .sum()
    }

    /// The value it is heading for.
    #[must_use]
    pub const fn target(&self) -> f64 {
        self.to
    }

    /// Whether it is still moving at `now`; keep scheduling frames while any value is.
    #[must_use]
    pub fn is_moving(&self, now: Duration) -> bool {
        now < self.settles_at()
    }

    /// When the last motion in flight ends, so an idle app knows how long it may sleep.
    #[must_use]
    pub fn settles_at(&self) -> Duration {
        self.layers[..self.len]
            .iter()
            .map(Layer::ends_at)
            .max()
            .unwrap_or(Duration::ZERO)
    }

    fn prune(&mut self, now: Duration) {
        let mut kept = 0;
        for index in 0..self.len {
            if self.layers[index].ends_at() > now {
                self.layers[kept] = self.layers[index];
                kept += 1;
            }
        }
        self.len = kept;
    }

    fn fold_oldest(&mut self, now: Duration) {
        let remaining = self.layers[0].remaining(now) + self.layers[1].remaining(now);
        let timing = self.layers[1].timing;
        self.layers[0] = Layer {
            offset: remaining,
            start: now,
            timing: Timing {
                delay: Duration::ZERO,
                ..timing
            },
        };
        self.layers.copy_within(2..self.len, 1);
        self.len -= 1;
    }
}

impl Default for Value {
    fn default() -> Self {
        Self::new(0.0)
    }
}

/// Any [`Lerp`] value moving toward a target; retargeting starts from where it is.
///
/// Use it for colors, rectangles and other values that need no carried speed. For numbers
/// prefer [`Value`], which also keeps the motion smooth across a retarget.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Animated<T> {
    from: T,
    to: T,
    start: Duration,
    timing: Timing,
}

impl<T: Lerp> Animated<T> {
    /// At rest on `value`.
    #[must_use]
    pub const fn new(value: T) -> Self {
        Self {
            from: value,
            to: value,
            start: Duration::ZERO,
            timing: Timing::INSTANT,
        }
    }

    /// Starts moving toward `to` at `now` from the value at `now`.
    pub fn retarget(&mut self, to: T, now: Duration, timing: Timing) {
        self.from = self.get(now);
        self.to = to;
        self.start = now;
        self.timing = timing;
    }

    /// The value at `now`.
    #[must_use]
    pub fn get(&self, now: Duration) -> T {
        let progress = self.timing.progress(now.saturating_sub(self.start));
        self.from.lerp(self.to, progress)
    }

    /// The value it is heading for.
    #[must_use]
    pub const fn target(&self) -> T {
        self.to
    }

    /// Whether the motion is still running at `now`.
    #[must_use]
    pub fn is_moving(&self, now: Duration) -> bool {
        now.saturating_sub(self.start) < self.timing.total()
    }
}
