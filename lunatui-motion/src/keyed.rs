// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use alloc::collections::BTreeMap;
use core::time::Duration;

use crate::value::{Timing, Value};

/// A set of [`Value`]s by key, sharing one [`Timing`].
///
/// Use it for anything that comes and goes by name: per-row byte counts, bar fractions, the
/// y position of each row in a ranked list (so rows glide when ranks change), or a panel's
/// opacity. A key seen for the first time appears at its target with no motion, unless
/// [`enter_from`](Self::enter_from) says where new keys start.
///
/// ```
/// use core::time::Duration;
/// use lunatui_motion::{Ease, Keyed, Timing};
///
/// let ms = Duration::from_millis;
/// let mut row_y = Keyed::new(Timing::new(ms(300), Ease::OutCubic));
/// row_y.set("cargo", 0.0, ms(0));
/// row_y.set("node", 1.0, ms(0));
/// // The ranks swap: both rows glide to their new places.
/// row_y.set("cargo", 1.0, ms(500));
/// row_y.set("node", 0.0, ms(500));
/// let halfway = row_y.get(&"cargo", ms(650)).unwrap_or_default();
/// assert!(halfway > 0.0 && halfway < 1.0);
/// ```
#[derive(Clone, Debug)]
pub struct Keyed<K> {
    timing: Timing,
    enter: Option<f64>,
    values: BTreeMap<K, Value>,
}

impl<K: Ord> Keyed<K> {
    /// An empty set whose changes play out with `timing`.
    #[must_use]
    pub const fn new(timing: Timing) -> Self {
        Self {
            timing,
            enter: None,
            values: BTreeMap::new(),
        }
    }

    /// New keys start at `value` and glide to their first target, for count-ups from zero or
    /// bars growing from empty.
    #[must_use]
    pub const fn enter_from(mut self, value: f64) -> Self {
        self.enter = Some(value);
        self
    }

    /// Replaces the timing used by later changes.
    pub fn set_timing(&mut self, timing: Timing) {
        self.timing = timing;
    }

    /// Sets the target for `key` at `now`; a repeated target leaves the motion alone.
    pub fn set(&mut self, key: K, target: f64, now: Duration) {
        let timing = self.timing;
        if let Some(value) = self.values.get_mut(&key) {
            value.set(target, now, timing);
        } else {
            let mut value = Value::new(self.enter.unwrap_or(target));
            value.set(target, now, timing);
            self.values.insert(key, value);
        }
    }

    /// The value for `key` at `now`.
    #[must_use]
    pub fn get(&self, key: &K, now: Duration) -> Option<f64> {
        self.values.get(key).map(|value| value.get(now))
    }

    /// The value for `key`, for its retarget, snap and velocity controls.
    #[must_use]
    pub fn value(&self, key: &K) -> Option<&Value> {
        self.values.get(key)
    }

    /// Mutable access to the value for `key`.
    pub fn value_mut(&mut self, key: &K) -> Option<&mut Value> {
        self.values.get_mut(key)
    }

    /// Forgets `key`.
    pub fn remove(&mut self, key: &K) -> Option<Value> {
        self.values.remove(key)
    }

    /// Keeps only the keys for which `keep` answers true.
    pub fn retain(&mut self, mut keep: impl FnMut(&K) -> bool) {
        self.values.retain(|key, _| keep(key));
    }

    /// Every key with its value at `now`, in key order.
    pub fn iter(&self, now: Duration) -> impl Iterator<Item = (&K, f64)> {
        self.values
            .iter()
            .map(move |(key, value)| (key, value.get(now)))
    }

    /// Whether any value is still moving at `now`.
    #[must_use]
    pub fn is_moving(&self, now: Duration) -> bool {
        self.values.values().any(|value| value.is_moving(now))
    }

    /// Number of keys.
    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Whether there are no keys.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}
