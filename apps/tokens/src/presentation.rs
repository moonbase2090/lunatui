// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::time::Duration;

use lunatui_runtime::{EMPHASIS, Ease, MotionPolicy, STANDARD, Transition, Tween};

use crate::session::Session;

const STAGGER_MS: u64 = 55;
const PANEL_COUNT: u64 = 6;

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Values {
    pub(crate) used: f64,
    pub(crate) categories: [f64; 4],
    pub(crate) burn: Option<f64>,
}

impl Values {
    fn from_session(session: &Session) -> Self {
        let usage = session.sample.map(|sample| sample.last_token_usage);
        Self {
            used: usage.map_or(0.0, |usage| f64::from(usage.total)),
            categories: usage.map_or([0.0; 4], |usage| usage.categories().map(f64::from)),
            burn: session.burn_per_minute(),
        }
    }

    fn blend(self, target: Self, progress: f32) -> Self {
        let mix = |from: f64, to: f64| (to - from).mul_add(f64::from(progress), from);
        Self {
            used: mix(self.used, target.used),
            categories: std::array::from_fn(|index| {
                mix(self.categories[index], target.categories[index])
            }),
            burn: target.burn.map(|rate| mix(self.burn.unwrap_or(0.0), rate)),
        }
    }
}

pub(crate) struct Frame {
    pub(crate) values: Values,
    pub(crate) phase: f32,
    opening: Option<Duration>,
}

impl Frame {
    pub(crate) fn reveal(&self, index: u64) -> f32 {
        self.opening.map_or(1.0, |now| {
            let elapsed = now.saturating_sub(Duration::from_millis(index * STAGGER_MS));
            Tween::<f32>::new(0.0, 1.0, EMPHASIS, Ease::OutCubic).sample(elapsed)
        })
    }
}

pub(crate) struct Presentation {
    policy: MotionPolicy,
    from: Values,
    target: Values,
    glide: Transition,
    phase: Transition,
    active: bool,
}

impl Presentation {
    pub(crate) fn new(session: &Session, policy: MotionPolicy) -> Self {
        let target = Values::from_session(session);
        let mut presentation = Self {
            policy,
            from: Values {
                used: 0.0,
                categories: [0.0; 4],
                burn: target.burn.map(|_| 0.0),
            },
            target,
            glide: Transition::at_rest(0.0),
            phase: Transition::at_rest(0.0),
            active: !policy.is_reduced(),
        };
        presentation
            .glide
            .retarget_with(policy, Duration::ZERO, 1.0, EMPHASIS, Ease::OutCubic);
        presentation
    }

    pub(crate) fn retarget(&mut self, session: &Session, now: Duration) {
        let target = Values::from_session(session);
        if target == self.target {
            return;
        }
        self.from = self.values(now);
        self.target = target;
        self.glide = Transition::at_rest(0.0);
        self.glide
            .retarget_with(self.policy, now, 1.0, STANDARD, Ease::OutCubic);
        if !self.policy.is_reduced() {
            self.phase
                .retarget(now, self.phase.value(now) + 0.12, EMPHASIS, Ease::OutCubic);
            self.active = true;
        }
    }

    pub(crate) fn wants_frame(&self) -> bool {
        self.active
    }

    pub(crate) fn frame(&mut self, now: Duration) -> Frame {
        let opening = (!self.policy.is_reduced()
            && now < EMPHASIS + Duration::from_millis((PANEL_COUNT - 1) * STAGGER_MS))
        .then_some(now);
        self.active = opening.is_some() || self.glide.is_running(now) || self.phase.is_running(now);
        Frame {
            values: self.values(now),
            phase: self.phase.value(now),
            opening,
        }
    }

    fn values(&self, now: Duration) -> Values {
        if self.glide.is_running(now) {
            self.from.blend(self.target, self.glide.value(now))
        } else {
            self.target
        }
    }
}
