// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::oklab::{self, Oklab};

/// Blends `from` toward `to` by `progress` in `OKLab`.
///
/// A terminal cell has no alpha, so fading something in means blending its color with the
/// background it sits on: `mix(background, color, opacity)`.
#[must_use]
pub fn mix(from: [u8; 3], to: [u8; 3], progress: f32) -> [u8; 3] {
    oklab::lerp_rgb(from, to, progress)
}

/// A color in `OKLCH`: lightness, chroma and hue angle in degrees.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oklch {
    /// Perceived lightness, 0 (black) to 1 (white).
    pub lightness: f64,
    /// Colorfulness, 0 for grey; sRGB colors stay below about 0.33.
    pub chroma: f64,
    /// Hue angle in degrees, 0 to 360.
    pub hue: f64,
}

impl Oklch {
    /// The `OKLCH` coordinates of an sRGB color.
    #[must_use]
    pub fn from_rgb(rgb: [u8; 3]) -> Self {
        let [lightness, a, b] = oklab::from_rgb(rgb).components();
        let hue = libm::atan2(b, a).to_degrees();
        Self {
            lightness,
            chroma: libm::sqrt(a * a + b * b),
            hue: if hue < 0.0 { hue + 360.0 } else { hue },
        }
    }

    /// The nearest sRGB color, clipping out-of-gamut channels.
    #[must_use]
    pub fn to_rgb(self) -> [u8; 3] {
        let radians = self.hue.to_radians();
        oklab::to_rgb(Oklab::new(
            self.lightness,
            self.chroma * libm::cos(radians),
            self.chroma * libm::sin(radians),
        ))
    }

    /// Blends toward `to`, turning the hue the short way round. A grey end takes the other
    /// end's hue, so fading from grey does not swing through unrelated hues.
    #[must_use]
    pub fn lerp(self, to: Self, progress: f64) -> Self {
        const GREY: f64 = 1e-4;
        let (from_hue, to_hue) = match (self.chroma < GREY, to.chroma < GREY) {
            (true, false) => (to.hue, to.hue),
            (false, true) => (self.hue, self.hue),
            _ => (self.hue, to.hue),
        };
        let mut turn = libm::fmod(to_hue - from_hue, 360.0);
        if turn > 180.0 {
            turn -= 360.0;
        } else if turn < -180.0 {
            turn += 360.0;
        }
        let hue = wrap(from_hue + turn * progress, 360.0);
        Self {
            lightness: self.lightness + (to.lightness - self.lightness) * progress,
            chroma: self.chroma + (to.chroma - self.chroma) * progress,
            hue,
        }
    }
}

/// The color space a [`Ramp`] blends in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[non_exhaustive]
pub enum Space {
    /// Straight lines in `OKLab`: even lightness, no hue swing, slightly duller midpoints.
    #[default]
    Oklab,
    /// Hue turns around the wheel in `OKLCH`: vivid midpoints, good for rainbow-like ramps.
    Oklch,
}

/// The most stops a [`Ramp`] holds.
pub const MAX_STOPS: usize = 8;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Stop {
    at: f32,
    lab: [f64; 3],
    lch: Oklch,
}

/// A gradient through up to [`MAX_STOPS`] colors, blended in a perceptual space.
///
/// Sample it with [`at`](Self::at) along a bar or chart, and add a phase that grows with time
/// to make the color flow: [`cycle`](Self::cycle) runs the ramp forward and back so a phase
/// that keeps growing never shows a seam. A ramp is `Copy` and needs no allocation.
///
/// ```
/// use lunatui_motion::{Ramp, Space};
///
/// let ramp = Ramp::new(&[[40, 200, 220], [140, 90, 240], [250, 80, 160]]).space(Space::Oklch);
/// assert_eq!(ramp.at(0.0), [40, 200, 220]);
/// assert_eq!(ramp.at(1.0), [250, 80, 160]);
/// assert_eq!(ramp.cycle(0.25, 2.0), ramp.at(0.25));
/// ```
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ramp {
    stops: [Stop; MAX_STOPS],
    len: usize,
    space: Space,
}

impl Ramp {
    /// Evenly spaced stops; only the first [`MAX_STOPS`] are used, and no stops gives black.
    #[must_use]
    pub fn new(colors: &[[u8; 3]]) -> Self {
        let count = colors.len().min(MAX_STOPS);
        let mut ramp = Self::empty();
        for (index, color) in colors.iter().take(count).enumerate() {
            let at = if count <= 1 {
                0.0
            } else {
                ratio(index, count - 1)
            };
            ramp.push(at, *color);
        }
        ramp
    }

    /// Stops at the given positions, 0 to 1, in increasing order; positions are clamped and
    /// a position below the one before it is raised to match.
    #[must_use]
    pub fn with_positions(stops: &[(f32, [u8; 3])]) -> Self {
        let mut ramp = Self::empty();
        let mut floor = 0.0_f32;
        for (at, color) in stops.iter().take(MAX_STOPS) {
            let at = if at.is_nan() {
                floor
            } else {
                at.clamp(floor, 1.0)
            };
            floor = at;
            ramp.push(at, *color);
        }
        ramp
    }

    /// The same stops, blended in `space`.
    #[must_use]
    pub const fn space(mut self, space: Space) -> Self {
        self.space = space;
        self
    }

    /// The color at `t`, 0 to 1; `t` outside is clamped and NaN counts as 0.
    #[must_use]
    pub fn at(&self, t: f32) -> [u8; 3] {
        let t = if t.is_nan() { 0.0 } else { t.clamp(0.0, 1.0) };
        let stops = &self.stops[..self.len];
        let Some(first) = stops.first() else {
            return [0, 0, 0];
        };
        if t <= first.at {
            return Self::color(first);
        }
        for pair in stops.windows(2) {
            let (low, high) = (&pair[0], &pair[1]);
            if t <= high.at {
                let span = high.at - low.at;
                let local = if span <= 0.0 {
                    1.0
                } else {
                    (t - low.at) / span
                };
                return self.blend(low, high, f64::from(local));
            }
        }
        stops.last().map_or([0, 0, 0], Self::color)
    }

    /// The color at `t + phase`, running the ramp forward then back so the colors flow
    /// without a seam as `phase` grows; one full cycle is a phase of 2.
    #[must_use]
    pub fn cycle(&self, t: f32, phase: f32) -> [u8; 3] {
        let position = libm::fmodf(t + phase, 2.0);
        let position = if position < 0.0 {
            position + 2.0
        } else {
            position
        };
        let folded = if position > 1.0 {
            2.0 - position
        } else {
            position
        };
        self.at(folded)
    }

    /// The stops as given: position (0 to 1) and sRGB color, in order.
    pub fn stops(&self) -> impl Iterator<Item = (f32, [u8; 3])> + '_ {
        self.stops[..self.len]
            .iter()
            .map(|stop| (stop.at, Self::color(stop)))
    }

    /// `count` evenly spaced (position, color) samples of the ramp, at least two.
    ///
    /// A renderer that blends gradient stops in sRGB (most vector rasterisers do) reproduces
    /// this ramp's perceptual blend closely when given these dense stops instead of
    /// [`stops`](Self::stops).
    pub fn dense_stops(&self, count: usize) -> impl Iterator<Item = (f32, [u8; 3])> + '_ {
        let count = count.max(2);
        (0..count).map(move |index| {
            let at = ratio(index, count - 1);
            (at, self.at(at))
        })
    }

    /// Like [`dense_stops`](Self::dense_stops), shifted by `phase` along
    /// [`cycle`](Self::cycle), for flowing gradients.
    pub fn dense_cycle(
        &self,
        count: usize,
        phase: f32,
    ) -> impl Iterator<Item = (f32, [u8; 3])> + '_ {
        let count = count.max(2);
        (0..count).map(move |index| {
            let at = ratio(index, count - 1);
            (at, self.cycle(at, phase))
        })
    }

    fn empty() -> Self {
        let black = Stop {
            at: 0.0,
            lab: [0.0; 3],
            lch: Oklch {
                lightness: 0.0,
                chroma: 0.0,
                hue: 0.0,
            },
        };
        Self {
            stops: [black; MAX_STOPS],
            len: 0,
            space: Space::Oklab,
        }
    }

    fn push(&mut self, at: f32, rgb: [u8; 3]) {
        if self.len < MAX_STOPS {
            self.stops[self.len] = Stop {
                at,
                lab: oklab::from_rgb(rgb).components(),
                lch: Oklch::from_rgb(rgb),
            };
            self.len += 1;
        }
    }

    fn color(stop: &Stop) -> [u8; 3] {
        let [lightness, a, b] = stop.lab;
        oklab::to_rgb(Oklab::new(lightness, a, b))
    }

    fn blend(&self, low: &Stop, high: &Stop, local: f64) -> [u8; 3] {
        if self.space == Space::Oklch {
            return low.lch.lerp(high.lch, local).to_rgb();
        }
        let mixed: [f64; 3] =
            core::array::from_fn(|i| low.lab[i] + (high.lab[i] - low.lab[i]) * local);
        oklab::to_rgb(Oklab::new(mixed[0], mixed[1], mixed[2]))
    }
}

#[expect(
    clippy::cast_precision_loss,
    reason = "stop counts are at most MAX_STOPS"
)]
fn ratio(index: usize, last: usize) -> f32 {
    index as f32 / last as f32
}

fn wrap(value: f64, modulus: f64) -> f64 {
    let rest = libm::fmod(value, modulus);
    if rest < 0.0 { rest + modulus } else { rest }
}
