// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use core::fmt;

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
        let scale = 10_u64.pow(u32::from(self.decimals));
        #[expect(
            clippy::cast_precision_loss,
            reason = "scale is at most 10^9, exact in f64"
        )]
        let scaled = libm::round(libm::fabs(self.value) * scale as f64);
        #[expect(
            clippy::cast_possible_truncation,
            clippy::cast_sign_loss,
            reason = "scaled is finite and non-negative; values past u64 saturate"
        )]
        let scaled = scaled as u64;
        let (whole, fraction) = (scaled / scale, scaled % scale);
        if self.value < 0.0 && scaled != 0 {
            f.write_str("-")?;
        }
        write_grouped(f, whole, self.separator)?;
        if self.decimals > 0 {
            write!(f, ".{fraction:0width$}", width = usize::from(self.decimals))?;
        }
        Ok(())
    }
}

fn write_grouped(f: &mut fmt::Formatter<'_>, whole: u64, separator: char) -> fmt::Result {
    if whole < 1000 {
        return write!(f, "{whole}");
    }
    write_grouped(f, whole / 1000, separator)?;
    write!(f, "{separator}{:03}", whole % 1000)
}
