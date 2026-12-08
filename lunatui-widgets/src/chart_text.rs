// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! The text an agent reads from a chart: one `key: value` line per fact.

use std::cell::OnceCell;
use std::fmt::{self, Write as _};

/// A chart's agent text, built on first read. A clone starts empty, so a widget changed
/// after cloning never reports the text of the one it was cloned from.
#[derive(Default)]
pub(crate) struct ValueText(OnceCell<String>);

impl ValueText {
    pub(crate) const fn new() -> Self {
        Self(OnceCell::new())
    }

    pub(crate) fn get(&self, build: impl FnOnce(&mut String)) -> &str {
        self.0.get_or_init(|| {
            let mut text = String::new();
            build(&mut text);
            text
        })
    }
}

impl Clone for ValueText {
    fn clone(&self) -> Self {
        Self::new()
    }
}

/// A cache, so two widgets compare equal whatever each has built.
impl PartialEq for ValueText {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl fmt::Debug for ValueText {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("ValueText")
    }
}

/// Starts a new `key: ` line.
pub(crate) fn line(text: &mut String, key: &str) {
    if !text.is_empty() {
        text.push('\n');
    }
    text.push_str(key);
    text.push_str(": ");
}

/// Appends formatted text.
pub(crate) fn push(text: &mut String, args: fmt::Arguments<'_>) {
    let _ = text.write_fmt(args);
}

/// Writes a number as Rust prints it, or `-` for one that is not finite.
pub(crate) fn number(text: &mut String, value: f64) {
    if value.is_finite() {
        let _ = write!(text, "{value}");
    } else {
        text.push('-');
    }
}

/// Writes `values` separated by `, `, with `-` for a missing one.
pub(crate) fn readings(text: &mut String, values: impl IntoIterator<Item = Option<u64>>) {
    for (index, value) in values.into_iter().enumerate() {
        if index > 0 {
            text.push_str(", ");
        }
        match value {
            Some(value) => {
                let _ = write!(text, "{value}");
            }
            None => text.push('-'),
        }
    }
}

/// A `u64` as an `i64` for a control range, held at `i64::MAX`.
pub(crate) fn whole(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}
