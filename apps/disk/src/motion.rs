// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::collections::HashMap;
use std::time::{Duration, Instant};

use lunatui_runtime::{EMPHASIS, Ease, MotionPolicy, STANDARD, Transition};

use crate::scan::{Counts, FolderRow};

const STAGGER: Duration = Duration::from_millis(70);
const INTRO: Duration = Duration::from_millis(450);

pub(super) struct Motion {
    policy: MotionPolicy,
    started: Option<Instant>,
    elapsed: Duration,
    navigation: Transition,
    counters: Transition,
    from: Counts,
    target: Counts,
    rows: HashMap<usize, RowMotion>,
}

impl Motion {
    pub(super) fn new(policy: MotionPolicy) -> Self {
        Self {
            policy,
            started: None,
            elapsed: Duration::ZERO,
            navigation: Transition::at_rest(1.0),
            counters: Transition::at_rest(1.0),
            from: Counts {
                bytes: 0,
                files: 0,
                folders: 0,
            },
            rows: HashMap::new(),
            target: Counts {
                bytes: 0,
                files: 0,
                folders: 0,
            },
        }
    }

    pub(super) fn frame(&mut self, now: Instant) {
        self.elapsed = now.saturating_duration_since(*self.started.get_or_insert(now));
    }

    pub(super) fn navigate(&mut self) {
        let now = self.started.map_or(Duration::ZERO, |start| start.elapsed());
        self.navigation = Transition::at_rest(0.0);
        self.navigation
            .retarget_with(self.policy, now, 1.0, STANDARD, Ease::OutCubic);
    }

    pub(super) fn active(&self) -> bool {
        !self.policy.is_reduced()
            && (self.elapsed < INTRO
                || self.navigation.is_running(self.elapsed)
                || self.counters.is_running(self.elapsed)
                || self.rows.values().any(|row| {
                    row.share.is_running(self.elapsed) || row.rank.is_running(self.elapsed)
                }))
    }

    pub(super) fn retarget_counts(&mut self, counts: Counts) {
        if self.target == counts {
            return;
        }
        self.from = self.counts();
        self.target = counts;
        self.counters = Transition::at_rest(0.0);
        self.counters
            .retarget_with(self.policy, self.elapsed, 1.0, STANDARD, Ease::OutCubic);
    }

    pub(super) fn counts(&self) -> Counts {
        const WHOLE: u128 = 1_000_000_000;
        let step = Duration::from_secs_f32(self.counters.value(self.elapsed)).as_nanos();
        let mix = |from, to| (from * (WHOLE - step) + to * step) / WHOLE;
        Counts {
            bytes: u64::try_from(mix(
                u128::from(self.from.bytes),
                u128::from(self.target.bytes),
            ))
            .unwrap_or(self.target.bytes),
            files: usize::try_from(mix(self.from.files as u128, self.target.files as u128))
                .unwrap_or(self.target.files),
            folders: usize::try_from(mix(self.from.folders as u128, self.target.folders as u128))
                .unwrap_or(self.target.folders),
        }
    }

    pub(super) fn retarget_rows<'a>(
        &mut self,
        rows: impl Iterator<Item = &'a FolderRow> + Clone,
        counts: Counts,
    ) {
        self.rows
            .retain(|id, _| rows.clone().any(|row| row.id == *id));
        for (rank, row) in (0_u16..).zip(rows) {
            let rank = f32::from(rank);
            let fraction = u128::from(row.counts.bytes) * 10_000 / u128::from(counts.bytes.max(1));
            let share = f32::from(u16::try_from(fraction).unwrap_or(10_000)) / 10_000.0;
            let state = self.rows.entry(row.id).or_insert(RowMotion {
                rank: Transition::at_rest(rank),
                share: Transition::at_rest(0.0),
            });
            if state.rank.target().to_bits() != rank.to_bits() {
                state
                    .rank
                    .retarget_with(self.policy, self.elapsed, rank, STANDARD, Ease::OutCubic);
            }
            if state.share.target().to_bits() != share.to_bits() {
                state.share.retarget_with(
                    self.policy,
                    self.elapsed,
                    share,
                    STANDARD,
                    Ease::OutCubic,
                );
            }
        }
    }

    pub(super) fn row_share(&self, id: usize) -> Option<f64> {
        self.rows.get(&id).and_then(|row| {
            row.share
                .is_running(self.elapsed)
                .then(|| f64::from(row.share.value(self.elapsed)))
        })
    }

    pub(super) fn row_rank(&self, id: usize) -> Option<f32> {
        self.rows.get(&id).and_then(|row| {
            row.rank
                .is_running(self.elapsed)
                .then(|| row.rank.value(self.elapsed))
        })
    }

    pub(super) fn band(&self, index: u32) -> f32 {
        if self.policy.is_reduced() {
            return 1.0;
        }
        let since = self.elapsed.saturating_sub(STAGGER * index);
        Ease::OutCubic.apply(since.as_secs_f32() / EMPHASIS.as_secs_f32())
    }

    pub(super) fn folder(&self) -> f32 {
        self.navigation.value(self.elapsed)
    }
}

struct RowMotion {
    rank: Transition,
    share: Transition,
}
