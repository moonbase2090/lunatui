// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::collections::{HashMap, VecDeque};
use std::time::Duration;

use crate::sample::{AppUse, Reading};

pub(crate) const SAMPLES_PER_SECOND: f64 = 2.0;
const SAMPLE_RATE: usize = 2;
pub(crate) const APP_WINDOW_SECONDS: usize = 4;
pub(crate) const TOTAL_WINDOW_SECONDS: usize = 20;
const EVENT_LIMIT: usize = 14;
const GROWTH_EVENT_BYTES: u64 = 100 * 1024 * 1024;
const APPEARS_EVENT_BYTES: u64 = 100 * 1024 * 1024;
const EVENT_COOLDOWN_TICKS: u32 = 6;
pub(crate) const HIGH_PERCENT: u32 = 85;
pub(crate) const CRIT_PERCENT: u32 = 95;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Load {
    Nominal,
    High,
    Crit,
}

impl Load {
    pub(crate) fn of(ratio: f64) -> Self {
        if ratio * 100.0 >= f64::from(CRIT_PERCENT) {
            Self::Crit
        } else if ratio * 100.0 >= f64::from(HIGH_PERCENT) {
            Self::High
        } else {
            Self::Nominal
        }
    }

    pub(crate) const fn word(self) -> &'static str {
        match self {
            Self::Nominal => "nominal",
            Self::High => "high",
            Self::Crit => "crit",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EventKind {
    Growth,
    Shrink,
    Start,
    Quit,
    Level,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Event {
    pub(crate) at: String,
    pub(crate) kind: EventKind,
    pub(crate) text: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Row {
    App(AppUse),
    Other(u64),
    System(u64),
}

impl Row {
    pub(crate) fn name(&self) -> &str {
        match self {
            Self::App(app) => &app.name,
            Self::Other(_) => "other",
            Self::System(_) => "system",
        }
    }

    pub(crate) fn bytes(&self) -> u64 {
        match self {
            Self::App(app) => app.bytes,
            Self::Other(bytes) | Self::System(bytes) => *bytes,
        }
    }
}

pub(crate) const GLIDE: Duration = Duration::from_millis(480);
const OPENING: Duration = Duration::from_millis(1100);
pub(crate) const SAMPLE_EVERY: Duration = Duration::from_millis(500);
const USED: &str = "\u{0}used";

pub(crate) const TOP_APPS: usize = 10;

#[derive(Default)]
pub(crate) struct Model {
    pub(crate) machine: String,
    pub(crate) latest: Option<Reading>,
    pub(crate) rows: Vec<Row>,
    pub(crate) denominator: u64,
    history: HashMap<String, VecDeque<u64>>,
    pub(crate) total: VecDeque<(f64, f64)>,
    pub(crate) events: VecDeque<Event>,
    pub(crate) selected: usize,
    selected_name: Option<String>,
    pub(crate) load: Option<Load>,
    pub(crate) unavailable: bool,
    pub(crate) ticks: u32,
    pub(crate) now: Duration,
    pub(crate) reduced: bool,
    sampled: Duration,
    glide: HashMap<String, Glide>,
    warn: Option<Glide>,
    known: HashMap<String, u64>,
    last_event: HashMap<String, u32>,
}

impl Model {
    pub(crate) fn new(machine: String) -> Self {
        Self {
            machine,
            ..Self::default()
        }
    }

    pub(crate) fn push(&mut self, reading: Reading, clock: &str) {
        self.ticks += 1;
        let at = f64::from(self.ticks) / SAMPLES_PER_SECOND;
        let keep = APP_WINDOW_SECONDS * SAMPLE_RATE;
        let mut named = reading.apps.clone();
        named.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
        let sum: u64 = named.iter().map(|app| app.bytes).sum();
        let mut rows: Vec<Row> = Vec::new();
        let mut other = 0;
        for (index, app) in named.into_iter().enumerate() {
            if index < TOP_APPS {
                rows.push(Row::App(app));
            } else {
                other += app.bytes;
            }
        }
        if other > 0 {
            rows.push(Row::Other(other));
        }
        let system = reading.used.saturating_sub(sum);
        if system > 0 {
            rows.push(Row::System(system));
        }
        self.denominator = reading.used.max(sum).max(1);
        for row in &rows {
            let series = self.history.entry(row.name().to_owned()).or_default();
            series.push_back(row.bytes());
            while series.len() > keep {
                series.pop_front();
            }
        }
        let kept: Vec<String> = rows.iter().map(|row| row.name().to_owned()).collect();
        self.history.retain(|name, _| kept.contains(name));
        self.app_events(&reading, clock);
        let ratio = mib(reading.used) / mib(reading.total).max(1.0);
        let load = Load::of(ratio);
        if let Some(before) = self.load.filter(|before| *before != load) {
            self.event(
                clock,
                EventKind::Level,
                format!("load {} → {}", before.word(), load.word()),
            );
        }
        self.load = Some(load);
        self.total.push_back((at, gigabytes(reading.used)));
        while self.total.len() > TOTAL_WINDOW_SECONDS * SAMPLE_RATE {
            self.total.pop_front();
        }
        self.selected = match self.selected_name.as_deref() {
            Some(name) => rows.iter().position(|row| row.name() == name),
            None => None,
        }
        .unwrap_or_else(|| self.selected.min(rows.len().saturating_sub(1)));
        self.selected_name = rows.get(self.selected).map(|row| row.name().to_owned());
        self.retarget(&rows, reading.used);
        let warn = match load {
            Load::Nominal => 0,
            Load::High => 1000,
            Load::Crit => 2000,
        };
        let now = self.now;
        let duration = if self.reduced { Duration::ZERO } else { GLIDE };
        let moving = self.warn.get_or_insert(Glide::at_rest(warn));
        if moving.to != warn {
            moving.retarget(now, warn, duration);
        }
        self.sampled = self.now;
        self.rows = rows;
        self.latest = Some(reading);
    }

    pub(crate) fn warning(&self) -> f32 {
        self.warn.map_or(0.0, |warn| {
            f32::from(u16::try_from(warn.value(self.now)).unwrap_or(0)) / 1000.0
        })
    }

    pub(crate) fn set_time(&mut self, now: Duration) {
        self.now = now;
    }

    fn retarget(&mut self, rows: &[Row], used: u64) {
        let first = self.rows.is_empty();
        let duration = if self.reduced {
            Duration::ZERO
        } else if first {
            OPENING
        } else {
            GLIDE
        };
        let aim = |model: &mut Self, key: &str, bytes: u64| {
            let at = model.now;
            let glide = model
                .glide
                .entry(key.to_owned())
                .or_insert_with(|| Glide::at_rest(0));
            glide.retarget(at, bytes, duration);
        };
        for row in rows {
            aim(self, row.name(), row.bytes());
        }
        aim(self, USED, used);
        let kept: Vec<&str> = rows.iter().map(Row::name).collect();
        self.glide
            .retain(|name, _| name == USED || kept.contains(&name.as_str()));
    }

    pub(crate) fn shown(&self, row: &Row) -> u64 {
        self.glided(row.name()).unwrap_or_else(|| row.bytes())
    }

    pub(crate) fn shown_used(&self) -> u64 {
        self.glided(USED)
            .unwrap_or_else(|| self.latest.as_ref().map_or(0, |reading| reading.used))
    }

    fn glided(&self, key: &str) -> Option<u64> {
        Some(self.glide.get(key)?.value(self.now))
    }

    pub(crate) fn sample_fraction(&self) -> f64 {
        let since = self.now.saturating_sub(self.sampled).as_secs_f64();
        (since / SAMPLE_EVERY.as_secs_f64()).clamp(0.0, 1.0)
    }

    pub(crate) fn order(&self) -> Vec<usize> {
        let mut order: Vec<usize> = (0..self.rows.len()).collect();
        order.sort_by(|a, b| {
            let (left, right) = (&self.rows[*a], &self.rows[*b]);
            let rank = |row: &Row| match row {
                Row::App(_) => 0,
                Row::Other(_) => 1,
                Row::System(_) => 2,
            };
            rank(left)
                .cmp(&rank(right))
                .then_with(|| self.shown(right).cmp(&self.shown(left)))
        });
        order
    }

    fn app_events(&mut self, reading: &Reading, clock: &str) {
        let first = self.known.is_empty();
        for app in &reading.apps {
            if !first && !self.known.contains_key(&app.name) && app.bytes >= APPEARS_EVENT_BYTES {
                self.event(
                    clock,
                    EventKind::Start,
                    format!("{} started · {}", app.name, gb_text(app.bytes)),
                );
                self.last_event.insert(app.name.clone(), self.ticks);
                continue;
            }
            let Some(change) = self.delta(&app.name) else {
                continue;
            };
            let quiet = self
                .last_event
                .get(&app.name)
                .is_none_or(|at| self.ticks.saturating_sub(*at) >= EVENT_COOLDOWN_TICKS);
            let limit = i128::from(GROWTH_EVENT_BYTES);
            if !quiet || (change < limit && -change < limit) {
                continue;
            }
            let (kind, sign, amount) = if change > 0 {
                (EventKind::Growth, '+', change)
            } else {
                (EventKind::Shrink, '-', -change)
            };
            let amount = u64::try_from(amount).unwrap_or(0);
            self.event(
                clock,
                kind,
                format!("{} {sign}{}", app.name, gb_text(amount)),
            );
            self.last_event.insert(app.name.clone(), self.ticks);
        }
        let now: HashMap<String, u64> = reading
            .apps
            .iter()
            .map(|app| (app.name.clone(), app.bytes))
            .collect();
        let gone: Vec<(String, u64)> = self
            .known
            .iter()
            .filter(|(name, bytes)| !now.contains_key(*name) && **bytes >= APPEARS_EVENT_BYTES)
            .map(|(name, bytes)| (name.clone(), *bytes))
            .collect();
        for (name, bytes) in gone {
            self.event(
                clock,
                EventKind::Quit,
                format!("{name} quit · freed {}", gb_text(bytes)),
            );
        }
        self.known = now;
        self.last_event
            .retain(|name, _| self.known.contains_key(name));
    }

    fn event(&mut self, clock: &str, kind: EventKind, text: String) {
        self.events.push_front(Event {
            at: clock.to_owned(),
            kind,
            text,
        });
        self.events.truncate(EVENT_LIMIT);
    }

    pub(crate) fn series(&self, name: &str) -> Vec<f64> {
        self.history
            .get(name)
            .map(|series| series.iter().map(|bytes| mib(*bytes)).collect())
            .unwrap_or_default()
    }

    pub(crate) fn delta(&self, name: &str) -> Option<i128> {
        let series = self.history.get(name)?;
        let (first, last) = (series.front()?, series.back()?);
        (series.len() > 1).then(|| i128::from(*last) - i128::from(*first))
    }

    pub(crate) fn select(&mut self, step: isize) {
        let order = self.order();
        let at = order
            .iter()
            .position(|row| *row == self.selected)
            .unwrap_or(0);
        let next = at
            .saturating_add_signed(step)
            .min(order.len().saturating_sub(1));
        self.selected = order.get(next).copied().unwrap_or(0);
        self.selected_name = self
            .rows
            .get(self.selected)
            .map(|row| row.name().to_owned());
    }

    pub(crate) fn seconds_covered(&self, name: &str) -> f64 {
        self.history.get(name).map_or(0.0, |series| {
            f64::from(u32::try_from(series.len().saturating_sub(1)).unwrap_or(0))
                / SAMPLES_PER_SECOND
        })
    }
}

pub(crate) fn mib(bytes: u64) -> f64 {
    f64::from(u32::try_from(bytes >> 20).unwrap_or(u32::MAX))
}

pub(crate) fn gigabytes(bytes: u64) -> f64 {
    mib(bytes) / 1024.0
}

fn gb_text(bytes: u64) -> String {
    format!("{:.1} GB", gigabytes(bytes))
}

#[derive(Clone, Copy, Debug)]
struct Glide {
    from: u64,
    to: u64,
    start: Duration,
    length: Duration,
}

impl Glide {
    const fn at_rest(value: u64) -> Self {
        Self {
            from: value,
            to: value,
            start: Duration::ZERO,
            length: Duration::ZERO,
        }
    }

    fn value(&self, now: Duration) -> u64 {
        let length = self.length.as_millis();
        if length == 0 {
            return self.to;
        }
        let done = now.saturating_sub(self.start).as_millis().min(length);
        let left = i128::try_from(length - done).unwrap_or(0);
        let whole = i128::try_from(length).unwrap_or(1);
        let eased = whole * whole * whole - left * left * left;
        let (from, to) = (i128::from(self.from), i128::from(self.to));
        let at = from + (to - from) * eased / (whole * whole * whole);
        u64::try_from(at).unwrap_or(0)
    }

    fn retarget(&mut self, now: Duration, to: u64, length: Duration) {
        *self = Self {
            from: self.value(now),
            to,
            start: now,
            length,
        };
    }
}
