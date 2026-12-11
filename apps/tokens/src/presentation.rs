// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::time::Duration;

use lunatui_motion::{Ease, Keyed, MotionPolicy, Series, Stagger, Timing, Value};

use crate::session::{Session, TREND_SAMPLES};

pub(crate) const CHART_TURNS: usize = 24;

const PANEL_COUNT: usize = 6;
const PANEL_ENTRY: Timing = Timing::new(Duration::from_millis(260), Ease::OutCubic);
const LIVE_VALUE: Timing = Timing::new(Duration::from_millis(180), Ease::OutSine);

pub(crate) struct Frame<'a> {
    pub(crate) used: f64,
    pub(crate) categories: [f64; 4],
    pub(crate) burn: Option<f64>,
    pub(crate) models: Vec<(String, f64)>,
    pub(crate) phase: f32,
    trends: &'a [Series; 4],
    chart: &'a Series,
    now: Duration,
    entry: Stagger,
}

impl Frame<'_> {
    pub(crate) fn reveal(&self, panel: usize) -> f32 {
        self.entry.progress(panel, self.now)
    }

    pub(crate) fn trend(&self, category: usize, points: usize, out: &mut Vec<f64>) {
        self.trends[category].resample(self.now, points, out);
    }

    pub(crate) fn chart(&self, points: usize, out: &mut Vec<f64>) {
        self.chart.resample(self.now, points, out);
    }
}

pub(crate) struct Presentation {
    entry: Stagger,
    timing: Timing,
    used: Value,
    categories: [Value; 4],
    burn: Option<Value>,
    models: Keyed<String>,
    phase: Value,
    plot_timing: Timing,
    trends: [Series; 4],
    chart: Series,
    chart_turn: Option<u32>,
    usage_updates: usize,
    generation: Option<u64>,
    active: bool,
}

impl Presentation {
    pub(crate) fn new(session: &Session, policy: MotionPolicy) -> Self {
        let timing = LIVE_VALUE.with_policy(policy);
        let entry = Stagger::new(Duration::from_millis(65), PANEL_ENTRY).with_policy(policy);
        let mut presentation = Self {
            entry,
            timing: PANEL_ENTRY.with_policy(policy),
            used: Value::new(0.0),
            categories: [Value::new(0.0); 4],
            burn: None,
            models: Keyed::new(timing).enter_from(0.0),
            phase: Value::new(0.0),
            plot_timing: timing,
            trends: std::array::from_fn(|_| Series::new(TREND_SAMPLES, timing)),
            chart: Series::new(CHART_TURNS, timing),
            chart_turn: None,
            usage_updates: 0,
            generation: None,
            active: !policy.is_reduced(),
        };
        presentation.retarget(session, Duration::ZERO);
        presentation.timing = timing;
        presentation
    }

    #[expect(
        clippy::cast_precision_loss,
        reason = "model totals drive a proportional bar"
    )]
    pub(crate) fn retarget(&mut self, session: &Session, now: Duration) {
        let usage = session.sample.map(|sample| sample.last_token_usage);
        let used = usage.map_or(0.0, |usage| f64::from(usage.total));
        let categories = usage.map_or([0.0; 4], |usage| usage.categories().map(f64::from));
        let changed = self.used.target().to_bits() != used.to_bits()
            || self
                .categories
                .iter()
                .zip(categories)
                .any(|(current, target)| current.target().to_bits() != target.to_bits());

        self.used.set(used, now, self.timing);
        for (value, target) in self.categories.iter_mut().zip(categories) {
            value.set(target, now, self.timing);
        }
        match session.burn_per_minute() {
            Some(rate) => self
                .burn
                .get_or_insert(Value::new(0.0))
                .set(rate, now, self.timing),
            None => self.burn = None,
        }
        let models: Vec<_> = session.model_totals().collect();
        self.models
            .retain(|key| models.iter().any(|(label, _)| label == key));
        for (key, target) in models {
            self.models.set(key, target as f64, now);
        }

        if changed && self.timing != Timing::INSTANT && !now.is_zero() {
            self.phase.set(self.phase.target() + 0.10, now, self.timing);
        }
        self.update_plots(session, now);
        self.active |= self.moving(now);
    }

    fn update_plots(&mut self, session: &Session, now: Duration) {
        let turn = session.history.back().map(|turn| turn.number);
        if self.generation == Some(session.generation) {
            let added = session.usage_updates.saturating_sub(self.usage_updates);
            for sample in session
                .trend
                .iter()
                .skip(session.trend.len().saturating_sub(added))
            {
                for (series, value) in self.trends.iter_mut().zip(sample) {
                    series.push(f64::from(*value), now);
                }
            }
            if self.chart_turn != turn {
                let mut new_turns = session
                    .history
                    .iter()
                    .filter(|turn| self.chart_turn.is_none_or(|last| turn.number >= last));
                for entry in &mut new_turns {
                    if Some(entry.number) == self.chart_turn {
                        self.chart.set_latest(f64::from(entry.latest));
                    } else {
                        self.chart.push(f64::from(entry.latest), now);
                    }
                }
            }
        } else {
            self.trends = std::array::from_fn(|category| {
                let mut series = Series::new(TREND_SAMPLES, self.plot_timing);
                series.extend(
                    session
                        .trend
                        .iter()
                        .map(|sample| f64::from(sample[category])),
                );
                series
            });
            self.chart = Series::new(CHART_TURNS, self.plot_timing);
            self.chart
                .extend(session.history.iter().map(|turn| f64::from(turn.latest)));
            self.generation = Some(session.generation);
        }
        self.chart_turn = turn;
        self.usage_updates = session.usage_updates;
    }

    pub(crate) fn wants_frame(&self) -> bool {
        self.active
    }

    #[expect(
        clippy::cast_possible_truncation,
        reason = "the phase is bounded to one ramp cycle"
    )]
    pub(crate) fn frame(&mut self, now: Duration) -> Frame<'_> {
        self.active = self.moving(now);
        let used = self.used.get(now).max(0.0);
        if self.chart_turn.is_some() {
            self.chart.set_latest(used);
        }
        Frame {
            used,
            categories: self.categories.map(|value| value.get(now).max(0.0)),
            burn: self.burn.map(|value| value.get(now).max(0.0)),
            models: self
                .models
                .iter(now)
                .map(|(label, value)| (label.clone(), value.max(0.0)))
                .collect(),
            phase: self.phase.get(now).rem_euclid(2.0) as f32,
            trends: &self.trends,
            chart: &self.chart,
            now,
            entry: self.entry,
        }
    }

    fn moving(&self, now: Duration) -> bool {
        !self.entry.is_done(PANEL_COUNT, now)
            || self.used.is_moving(now)
            || self.categories.iter().any(|value| value.is_moving(now))
            || self.burn.is_some_and(|value| value.is_moving(now))
            || self.models.is_moving(now)
            || self.phase.is_moving(now)
            || self.trends.iter().any(|series| series.is_moving(now))
            || self.chart.is_moving(now)
    }
}
