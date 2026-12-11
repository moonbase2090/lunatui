// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::time::{Duration, Instant};

use lunatui_motion::{Ease, FrameClock, Keyed, MotionPolicy, Stagger, Timing, Value};

use crate::scan::{Counts, FolderRow, mib};

enum Navigation {
    Settled,
    Pending,
    Started(Duration),
}

pub(super) struct Motion {
    policy: MotionPolicy,
    clock: FrameClock,
    started: Option<Instant>,
    elapsed: Duration,
    color_elapsed: Duration,
    was_animating: bool,
    reveal: Stagger,
    timing: Timing,
    navigation: Navigation,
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
            navigation: Navigation::Settled,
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
        if matches!(self.navigation, Navigation::Pending) {
            self.navigation = Navigation::Started(self.elapsed);
        }
        if !self.policy.is_reduced() && animating && self.was_animating {
            self.color_elapsed += frame.dt;
        }
        self.was_animating = scanning || self.active();
        frame.skipped
    }

    pub(super) fn navigate(&mut self) {
        self.navigation = Navigation::Pending;
    }

    pub(super) fn active(&self) -> bool {
        !self.reveal.is_done(4, self.elapsed)
            || self.folder() < 1.0
            || self
                .counters
                .iter()
                .any(|value| value.is_moving(self.elapsed))
            || self.ranks.is_moving(self.elapsed)
            || self.shares.is_moving(self.elapsed)
    }

    pub(super) fn retarget_counts(&mut self, counts: Counts) {
        self.target = counts;
        let number = |value| mib(value) * 1_048_576.0;
        for (value, target) in self.counters.iter_mut().zip([
            number(counts.bytes),
            number(u64::try_from(counts.files).unwrap_or(u64::MAX)),
            number(u64::try_from(counts.folders).unwrap_or(u64::MAX)),
        ]) {
            value.set(target, self.elapsed, self.timing);
        }
    }

    pub(super) fn counts(&self) -> Counts {
        let [bytes, files, folders] = &self.counters;
        let integer = |value: &Value, target| {
            if value.is_moving(self.elapsed) {
                Duration::try_from_secs_f64(value.get(self.elapsed).max(0.0))
                    .map_or(u64::MAX, |value| value.as_secs())
            } else {
                target
            }
        };
        let size = |value, target| {
            usize::try_from(integer(value, u64::try_from(target).unwrap_or(u64::MAX)))
                .unwrap_or(usize::MAX)
        };
        Counts {
            bytes: integer(bytes, self.target.bytes),
            files: size(files, self.target.files),
            folders: size(folders, self.target.folders),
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

    pub(super) fn folder(&self) -> f32 {
        match self.navigation {
            Navigation::Settled => 1.0,
            Navigation::Pending => self.timing.progress(Duration::ZERO),
            Navigation::Started(start) => self.timing.progress(self.elapsed.saturating_sub(start)),
        }
    }

    pub(super) fn is_reduced(&self) -> bool {
        self.policy.is_reduced()
    }

    pub(super) fn gradient_phase(&self) -> f32 {
        (self.color_elapsed.as_secs_f32() * 2.5).sin() * 0.07
    }
}

fn moving(values: &Keyed<usize>, id: usize, now: Duration) -> Option<f64> {
    let value = values.value(&id)?;
    value.is_moving(now).then(|| value.get(now))
}
