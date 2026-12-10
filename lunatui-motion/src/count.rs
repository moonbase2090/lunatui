// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use core::fmt::{self, Write as _};

/// A number written with thousands separators and a fixed count of decimals, for count-ups.
///
/// Feed it the value of a [`Value`](crate::Value) each frame. Every frame prints the same
/// number of decimals, so with tabular digits the text never changes width mid-count.
///
/// ```
/// use lunatui_motion::Grouped;
///
/// assert_eq!(Grouped::new(1_234_567.891, 1).to_string(), "1,234,567.9");
/// assert_eq!(Grouped::new(-950.0, 0).to_string(), "-950");
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grouped {
    value: f64,
    decimals: u8,
    separator: char,
}

impl Grouped {
    /// `value` rounded to `decimals` places (at most 9), grouped with commas.
    #[must_use]
    pub const fn new(value: f64, decimals: u8) -> Self {
        Self {
            value,
            decimals: if decimals > 9 { 9 } else { decimals },
            separator: ',',
        }
    }

    /// Groups with `separator` instead of a comma.
    #[must_use]
    pub const fn separator(mut self, separator: char) -> Self {
        self.separator = separator;
        self
    }
}

impl fmt::Display for Grouped {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if !self.value.is_finite() {
            return write!(f, "{}", self.value);
        }
        let mut digits = Digits::new();
        write!(
            digits,
            "{:.*}",
            usize::from(self.decimals),
            libm::fabs(self.value)
        )?;
        let text = digits.as_str();
        let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
        let zero = text.bytes().all(|byte| byte == b'0' || byte == b'.');
        if self.value < 0.0 && !zero {
            f.write_str("-")?;
        }
        for (index, digit) in whole.chars().enumerate() {
            if index > 0 && (whole.len() - index).is_multiple_of(3) {
                write!(f, "{}", self.separator)?;
            }
            write!(f, "{digit}")?;
        }
        if !fraction.is_empty() {
            write!(f, ".{fraction}")?;
        }
        Ok(())
    }
}

struct Digits {
    bytes: [u8; 340],
    len: usize,
}

impl Digits {
    const fn new() -> Self {
        Self {
            bytes: [0; 340],
            len: 0,
        }
    }

    fn as_str(&self) -> &str {
        core::str::from_utf8(&self.bytes[..self.len]).unwrap_or("0")
    }
}

impl fmt::Write for Digits {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let end = self.len + text.len();
        if end > self.bytes.len() {
            return Err(fmt::Error);
        }
        self.bytes[self.len..end].copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}
