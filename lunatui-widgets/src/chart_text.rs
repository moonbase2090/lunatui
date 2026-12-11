// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::cell::OnceCell;
use std::fmt::{self, Write as _};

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

pub(crate) fn line(text: &mut String, key: &str) {
    if !text.is_empty() {
        text.push('\n');
    }
    text.push_str(key);
    text.push_str(": ");
}

#[cfg(any(
    feature = "barchart",
    feature = "heatmap",
    feature = "pie-chart",
    feature = "sparkline"
))]
pub(crate) fn push(text: &mut String, args: fmt::Arguments<'_>) {
    let _ = text.write_fmt(args);
}

#[cfg(any(feature = "chart", feature = "pie-chart"))]
pub(crate) fn number(text: &mut String, value: f64) {
    if value.is_finite() {
        let _ = write!(text, "{value}");
    } else {
        text.push('-');
    }
}

#[cfg(any(feature = "heatmap", feature = "sparkline"))]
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

#[cfg(any(feature = "heatmap", feature = "sparkline"))]
pub(crate) fn whole(value: u64) -> i64 {
    i64::try_from(value).unwrap_or(i64::MAX)
}

#[cfg(any(feature = "barchart", feature = "sparkline"))]
pub(crate) fn blended_eighths(value: u64, scale: u64, cells: u16) -> (u64, f32) {
    if scale == 0 {
        return (0, 1.0);
    }
    let eighths = u128::from(value.min(scale)) * u128::from(cells) * 8;
    let scale = u128::from(scale);
    let whole = u64::try_from(eighths / scale).unwrap_or(0);
    let fraction = eighths % scale;
    if fraction == 0 {
        return (whole, 1.0);
    }
    // Round the head up to the next glyph and reduce its ink to preserve the filled area.
    let head = f32::from(u8::try_from(whole % 8).unwrap_or(0));
    let part = u16::try_from(fraction * 65_535 / scale).unwrap_or(0);
    (
        whole + 1,
        (head + f32::from(part) / 65_535.0) / (head + 1.0),
    )
}
