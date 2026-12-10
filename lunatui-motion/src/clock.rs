// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use core::time::Duration;

/// Injectable monotonic clock for deterministic animation tests (PRD §2.10).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clock {
    now: Duration,
}

impl Clock {
    /// Starts at zero.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            now: Duration::ZERO,
        }
    }

    /// Starts at `time`.
    #[must_use]
    pub const fn at(time: Duration) -> Self {
        Self { now: time }
    }

    /// Current time.
    #[must_use]
    pub const fn now(&self) -> Duration {
        self.now
    }

    /// Moves time forward.
    pub fn advance(&mut self, delta: Duration) {
        self.now += delta;
    }

    /// Sets the current time.
    pub fn set(&mut self, time: Duration) {
        self.now = time;
    }
}

impl Default for Clock {
    fn default() -> Self {
        Self::new()
    }
}

const NANOS_PER_SECOND: u128 = 1_000_000_000;

/// One frame from a [`FrameClock`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Frame {
    /// Grid slot of this frame, counted from the clock's start.
    pub index: u64,
    /// Animation time of this frame: the start of its grid slot.
    ///
    /// It never runs ahead of real time and trails it by less than one period, so sampling
    /// every animation at `time` keeps motion in step with the wall clock.
    pub time: Duration,
    /// Animation time since the previous frame; zero on the first frame and when two ticks
    /// land in the same slot.
    pub dt: Duration,
    /// Grid slots skipped since the previous frame because a frame ran late.
    pub skipped: u64,
}

/// A frame clock on a fixed grid, 60 frames per second by default.
///
/// Feed it real elapsed time; it answers with the grid slot that time falls in. A late frame
/// lands in a later slot and the slots it missed are counted in [`Frame::skipped`], so a slow
/// frame drops frames instead of slowing the animation down, and time never drifts from the
/// wall clock. Slot times are computed from the slot index, not summed, so a non-integer
/// period (16.67 ms at 60 fps) does not accumulate rounding error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FrameClock {
    fps: u32,
    last: Option<u64>,
}

impl FrameClock {
    /// A clock at `fps` frames per second; zero counts as one.
    #[must_use]
    pub const fn new(fps: u32) -> Self {
        Self {
            fps: if fps == 0 { 1 } else { fps },
            last: None,
        }
    }

    /// A clock at 60 frames per second.
    #[must_use]
    pub const fn fps60() -> Self {
        Self::new(60)
    }

    /// Frames per second.
    #[must_use]
    pub const fn fps(&self) -> u32 {
        self.fps
    }

    /// The frame for real time `elapsed` since the clock started.
    ///
    /// Time that goes backwards (a clock read out of order) answers with the previous slot.
    pub fn tick(&mut self, elapsed: Duration) -> Frame {
        let slot = self.slot_at(elapsed);
        let index = self.last.map_or(slot, |last| slot.max(last));
        let previous = self.last.unwrap_or(index);
        self.last = Some(index);
        Frame {
            index,
            time: self.slot_time(index),
            dt: self
                .slot_time(index)
                .saturating_sub(self.slot_time(previous)),
            skipped: index.saturating_sub(previous).saturating_sub(1),
        }
    }

    /// Real time since the start at which the next slot begins: sleep until then.
    #[must_use]
    pub fn next_deadline(&self) -> Duration {
        self.slot_time(self.last.map_or(0, |last| last + 1))
    }

    /// The grid slot that `elapsed` falls in.
    #[must_use]
    pub fn slot_at(&self, elapsed: Duration) -> u64 {
        let slot = elapsed.as_nanos() * u128::from(self.fps) / NANOS_PER_SECOND;
        u64::try_from(slot).unwrap_or(u64::MAX)
    }

    /// The start time of grid slot `index`, rounded up to the next nanosecond so that
    /// [`slot_at`](Self::slot_at) of a slot's start is that slot.
    #[must_use]
    pub fn slot_time(&self, index: u64) -> Duration {
        let nanos = (u128::from(index) * NANOS_PER_SECOND).div_ceil(u128::from(self.fps));
        let secs = u64::try_from(nanos / NANOS_PER_SECOND).unwrap_or(u64::MAX);
        let sub = u32::try_from(nanos % NANOS_PER_SECOND).unwrap_or(0);
        Duration::new(secs, sub)
    }
}

impl Default for FrameClock {
    fn default() -> Self {
        Self::fps60()
    }
}

/// A [`FrameClock`] read from the system's monotonic clock.
#[cfg(feature = "std")]
#[derive(Clone, Copy, Debug)]
pub struct SystemFrameClock {
    start: std::time::Instant,
    clock: FrameClock,
}

#[cfg(feature = "std")]
impl SystemFrameClock {
    /// Starts a 60 fps clock now.
    #[must_use]
    pub fn start() -> Self {
        Self::start_with(FrameClock::fps60())
    }

    /// Starts `clock` now.
    #[must_use]
    pub fn start_with(clock: FrameClock) -> Self {
        Self {
            start: std::time::Instant::now(),
            clock,
        }
    }

    /// The frame for now.
    pub fn tick(&mut self) -> Frame {
        self.clock.tick(self.start.elapsed())
    }

    /// How long to wait from now until the next slot begins.
    #[must_use]
    pub fn until_next(&self) -> Duration {
        self.clock
            .next_deadline()
            .saturating_sub(self.start.elapsed())
    }

    /// The underlying grid clock.
    #[must_use]
    pub const fn grid(&self) -> &FrameClock {
        &self.clock
    }
}
