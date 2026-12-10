// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::time::{Duration, Instant};

use lunatui_motion::{Ease, FrameClock, Keyed, MotionPolicy, Stagger, Timing, Value};

use crate::scan::{Counts, FolderRow};

pub(super) struct Motion {
    policy: MotionPolicy,
    clock: FrameClock,
    started: Option<Instant>,
    elapsed: Duration,
    color_elapsed: Duration,
    was_animating: bool,
    reveal: Stagger,
    timing: Timing,
    navigation: Value,
    counters: [Value; 3],
    target: Counts,
    ranks: Keyed<usize>,
    shares: Keyed<usize>,
}

impl Motion {
    pub(super) fn new(policy: MotionPolicy) -> Self {
        let timing = Timing::new(Duration::from_millis(160), Ease::OutCubic).with_policy(policy);
        Self {
            policy,
            clock: FrameClock::fps60(),
            started: None,
            elapsed: Duration::ZERO,
            color_elapsed: Duration::ZERO,
            was_animating: false,
            reveal: Stagger::new(
                Duration::from_millis(70),
                Timing::new(Duration::from_millis(240), Ease::OutCubic),
            )
            .with_policy(policy),
            timing,
            navigation: Value::new(1.0),
            counters: [Value::new(0.0); 3],
            target: Counts::default(),
            ranks: Keyed::new(timing),
            shares: Keyed::new(timing).enter_from(0.0),
        }
    }

    pub(super) fn frame(&mut self, now: Instant, scanning: bool) -> u64 {
        let animating = scanning || self.active();
        let elapsed = now.saturating_duration_since(*self.started.get_or_insert(now));
        let frame = self.clock.tick(elapsed);
        self.elapsed = frame.time;
        if !self.policy.is_reduced() && animating && self.was_animating {
            self.color_elapsed += frame.dt;
        }
        self.was_animating = animating;
        frame.skipped
    }

    pub(super) fn navigate(&mut self) {
        self.navigation.snap(0.0);
        self.navigation.set(1.0, self.elapsed, self.timing);
    }

    pub(super) fn active(&self) -> bool {
        !self.reveal.is_done(4, self.elapsed)
            || self.navigation.is_moving(self.elapsed)
            || self
                .counters
                .iter()
                .any(|value| value.is_moving(self.elapsed))
            || self.ranks.is_moving(self.elapsed)
            || self.shares.is_moving(self.elapsed)
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "animated display values are approximate until the exact count settles"
    )]
    pub(super) fn retarget_counts(&mut self, counts: Counts) {
        self.target = counts;
        for (value, target) in self.counters.iter_mut().zip([
            counts.bytes as f64,
            counts.files as f64,
            counts.folders as f64,
        ]) {
            value.set(target, self.elapsed, self.timing);
        }
    }

    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "values are clamped and the exact integer wins at rest"
    )]
    pub(super) fn counts(&self) -> Counts {
        let [bytes, files, folders] = &self.counters;
        Counts {
            bytes: if bytes.is_moving(self.elapsed) {
                bytes.get(self.elapsed).max(0.0) as u64
            } else {
                self.target.bytes
            },
            files: if files.is_moving(self.elapsed) {
                files.get(self.elapsed).max(0.0) as usize
            } else {
                self.target.files
            },
            folders: if folders.is_moving(self.elapsed) {
                folders.get(self.elapsed).max(0.0) as usize
            } else {
                self.target.folders
            },
        }
    }

    pub(super) fn retarget_rows<'a>(
        &mut self,
        rows: impl Iterator<Item = &'a FolderRow> + Clone,
        counts: Counts,
    ) {
        self.ranks
            .retain(|id| rows.clone().any(|row| row.id == *id));
        self.shares
            .retain(|id| rows.clone().any(|row| row.id == *id));
        for (rank, row) in (0_u16..).zip(rows) {
            let fraction = u128::from(row.counts.bytes) * 10_000 / u128::from(counts.bytes.max(1));
            let share = f64::from(u16::try_from(fraction).unwrap_or(10_000)) / 10_000.0;
            self.ranks.set(row.id, f64::from(rank), self.elapsed);
            self.shares.set(row.id, share, self.elapsed);
        }
    }

    pub(super) fn row_share(&self, id: usize) -> Option<f64> {
        moving(&self.shares, id, self.elapsed)
    }

    pub(super) fn row_rank(&self, id: usize) -> Option<f64> {
        moving(&self.ranks, id, self.elapsed)
    }

    pub(super) fn band(&self, index: usize) -> f32 {
        self.reveal.progress(index, self.elapsed)
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "opacity is clamped to the unit interval"
    )]
    pub(super) fn folder(&self) -> f32 {
        self.navigation.get(self.elapsed).clamp(0.0, 1.0) as f32
    }

    pub(super) fn is_reduced(&self) -> bool {
        self.policy.is_reduced()
    }

    pub(super) fn gradient_phase(&self) -> f32 {
        self.color_elapsed.as_secs_f32() * 0.08
    }
}

fn moving(values: &Keyed<usize>, id: usize, now: Duration) -> Option<f64> {
    let value = values.value(&id)?;
    value.is_moving(now).then(|| value.get(now))
}
