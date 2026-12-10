// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use core::f32::consts::{FRAC_PI_2, PI};

/// Easing curve applied to normalized progress in `[0, 1]`.
///
/// Every curve starts at 0 and ends at 1. `Out` curves start fast and settle, which suits
/// values arriving and panels entering; `In` curves start slow and suit leaving; `InOut`
/// curves suit a value moving between two resting places. [`OutBack`](Self::OutBack) and
/// [`OutElastic`](Self::OutElastic) overshoot past 1 before settling.
///
/// Downstream code must keep a wildcard arm, because new values can be added:
///
/// ```compile_fail,E0004
/// use lunatui_motion::Ease;
///
/// fn covers_every_value(value: Ease) -> u8 {
///     match value {
///         Ease::Linear => 0,
///         Ease::InOutCubic => 0,
///         Ease::OutCubic => 0,
///         Ease::InCubic => 0,
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Ease {
    /// `t`.
    #[default]
    Linear,
    /// Smooth ease in and out (cubic).
    InOutCubic,
    /// Cubic bezier `(0.2, 0, 0, 1)`: fast start, long settle, for values and entering.
    OutCubic,
    /// Cubic bezier `(0.4, 0, 1, 1)`: slow start, fast finish, for exiting.
    InCubic,
    /// `1 - (1 - t)^2`.
    OutQuad,
    /// `1 - (1 - t)^4`: a firmer settle than [`OutCubic`](Self::OutCubic).
    OutQuart,
    /// `1 - (1 - t)^5`.
    OutQuint,
    /// Exponential settle: most of the travel in the first third.
    OutExpo,
    /// Quarter sine: the gentlest `Out` curve.
    OutSine,
    /// Half sine in and out.
    InOutSine,
    /// Quarter circle: fast start and a sharp stop.
    OutCirc,
    /// Overshoots by about 10 % and settles back, for things that land.
    OutBack,
    /// A damped wobble around the end, for attention.
    OutElastic,
    /// Bounces off the end three times.
    OutBounce,
    /// `3t^2 - 2t^3`.
    SmoothStep,
    /// `6t^5 - 15t^4 + 10t^3`: zero velocity and acceleration at both ends.
    SmootherStep,
    /// Cubic bezier `(0.05, 0.7, 0.1, 1)`: a long, soft arrival for large reveals.
    Emphasized,
}

impl Ease {
    /// Every curve, in declaration order, for reference sheets and tests.
    pub const ALL: [Self; 17] = [
        Self::Linear,
        Self::InOutCubic,
        Self::OutCubic,
        Self::InCubic,
        Self::OutQuad,
        Self::OutQuart,
        Self::OutQuint,
        Self::OutExpo,
        Self::OutSine,
        Self::InOutSine,
        Self::OutCirc,
        Self::OutBack,
        Self::OutElastic,
        Self::OutBounce,
        Self::SmoothStep,
        Self::SmootherStep,
        Self::Emphasized,
    ];

    /// Maps `t` in `[0, 1]` through the curve; `t` outside that range is clamped and NaN
    /// counts as 0.
    #[must_use]
    pub fn apply(self, t: f32) -> f32 {
        let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
        let inv = 1.0 - t;
        match self {
            Self::Linear => t,
            Self::InOutCubic => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    let back = -2.0 * t + 2.0;
                    1.0 - back * back * back / 2.0
                }
            }
            Self::OutCubic => cubic_bezier(0.2, 0.0, 0.0, 1.0, t),
            Self::InCubic => cubic_bezier(0.4, 0.0, 1.0, 1.0, t),
            Self::OutQuad => 1.0 - inv * inv,
            Self::OutQuart => 1.0 - inv * inv * inv * inv,
            Self::OutQuint => 1.0 - inv * inv * inv * inv * inv,
            Self::OutExpo => {
                if t >= 1.0 {
                    1.0
                } else {
                    1.0 - libm::exp2f(-10.0 * t)
                }
            }
            Self::OutSine => libm::sinf(t * FRAC_PI_2),
            Self::InOutSine => (1.0 - libm::cosf(t * PI)) / 2.0,
            Self::OutCirc => libm::sqrtf(1.0 - inv * inv),
            Self::OutBack => {
                const OVERSHOOT: f32 = 1.701_58;
                let back = t - 1.0;
                1.0 + (OVERSHOOT + 1.0) * back * back * back + OVERSHOOT * back * back
            }
            Self::OutElastic => {
                if t <= 0.0 || t >= 1.0 {
                    t
                } else {
                    libm::exp2f(-10.0 * t) * libm::sinf((t * 10.0 - 0.75) * (2.0 * PI / 3.0)) + 1.0
                }
            }
            Self::OutBounce => bounce_out(t),
            Self::SmoothStep => t * t * (3.0 - 2.0 * t),
            Self::SmootherStep => t * t * t * (t * (t * 6.0 - 15.0) + 10.0),
            Self::Emphasized => cubic_bezier(0.05, 0.7, 0.1, 1.0, t),
        }
    }

    /// The slope of the curve at `t`, in progress per unit of `t`.
    ///
    /// Used to carry velocity across a retarget; estimated with a small central difference,
    /// one-sided at the ends.
    #[must_use]
    pub fn slope(self, t: f32) -> f32 {
        const STEP: f32 = 1e-3;
        let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
        let low = (t - STEP).max(0.0);
        let high = (t + STEP).min(1.0);
        (self.apply(high) - self.apply(low)) / (high - low)
    }
}

fn bounce_out(t: f32) -> f32 {
    const GAIN: f32 = 7.5625;
    const SPAN: f32 = 2.75;
    if t < 1.0 / SPAN {
        GAIN * t * t
    } else if t < 2.0 / SPAN {
        let s = t - 1.5 / SPAN;
        GAIN * s * s + 0.75
    } else if t < 2.5 / SPAN {
        let s = t - 2.25 / SPAN;
        GAIN * s * s + 0.9375
    } else {
        let s = t - 2.625 / SPAN;
        GAIN * s * s + 0.984_375
    }
}

fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let curve = |a: f32, b: f32, s: f32| {
        let inv = 1.0 - s;
        3.0 * inv * inv * s * a + 3.0 * inv * s * s * b + s * s * s
    };
    let slope = |a: f32, b: f32, s: f32| {
        let inv = 1.0 - s;
        3.0 * inv * inv * a + 6.0 * inv * s * (b - a) + 3.0 * s * s * (1.0 - b)
    };
    let mut s = x;
    for _ in 0..8 {
        let error = curve(x1, x2, s) - x;
        let derivative = slope(x1, x2, s);
        if error.abs() < 1e-6 || derivative.abs() < 1e-6 {
            break;
        }
        s = (s - error / derivative).clamp(0.0, 1.0);
    }
    let (mut low, mut high) = (0.0_f32, 1.0_f32);
    for _ in 0..24 {
        if (curve(x1, x2, s) - x).abs() < 1e-6 {
            break;
        }
        if curve(x1, x2, s) < x {
            low = s;
        } else {
            high = s;
        }
        s = f32::midpoint(low, high);
    }
    curve(y1, y2, s)
}
