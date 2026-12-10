// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

const LIMIT: u64 = 1 << 52;

pub(crate) fn f64_of(value: u64) -> f64 {
    let high = u32::try_from(value >> 32).unwrap_or(u32::MAX);
    let low = u32::try_from(value & 0xFFFF_FFFF).unwrap_or(u32::MAX);
    f64::from(high) * 4_294_967_296.0 + f64::from(low)
}

pub(crate) fn f64_of_usize(value: usize) -> f64 {
    f64_of(u64::try_from(value).unwrap_or(u64::MAX))
}

pub(crate) fn f32_of_small(value: usize) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

pub(crate) fn ratio_f32(part: u64, whole: u64) -> f32 {
    if whole == 0 {
        return 0.0;
    }
    let shift = (64 - whole.leading_zeros()).saturating_sub(16);
    let part = u16::try_from((part >> shift).min(0xFFFF)).unwrap_or(u16::MAX);
    let whole = u16::try_from((whole >> shift).min(0xFFFF)).unwrap_or(u16::MAX);
    if whole == 0 {
        0.0
    } else {
        f32::from(part) / f32::from(whole)
    }
}

pub(crate) fn floor_u64(value: f64) -> u64 {
    if value.is_nan() || value <= 0.0 {
        return 0;
    }
    let (mut low, mut high) = (0_u64, LIMIT);
    while low < high {
        let mid = low + (high - low).div_ceil(2);
        if f64_of(mid) <= value {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    low
}

pub(crate) fn floor_usize(value: f64) -> usize {
    usize::try_from(floor_u64(value)).unwrap_or(usize::MAX)
}
