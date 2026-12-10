// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]
#![no_std]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

mod clock;
mod color;
mod count;
mod ease;
/// Composable cell effects: fade, dissolve, sweep, slide and HSL shift.
///
/// An [`effect::Effect`] is a pure function of elapsed time. Render the widgets into a
/// grid as usual, then call [`effect::Effect::render`] with the time since the effect
/// started. The same elapsed time always produces the same cells, so frames are
/// reproducible and a golden diff is exact. Combinators run effects in
/// [`effect::Effect::sequence`] or [`effect::Effect::parallel`].
///
/// Every leaf has a strength that runs from 0 (the grid untouched) to 1 (fully
/// applied) along its delay, duration and easing. [`effect::Effect::reversed`] flips
/// the strength, which turns a fade-out into a fade-in. Colors blend in `OKLab`. A
/// cell is rewritten only while the strength is above zero, so theme tokens and
/// the focus and disabled colors a widget chose survive until an effect needs
/// their RGB value.
pub mod effect;
mod keyed;
mod motion;
mod num;
mod series;
mod spring;
mod stagger;
mod tween;
mod value;
mod wipe;

#[cfg(feature = "std")]
pub use clock::SystemFrameClock;
pub use clock::{Clock, Frame, FrameClock};
pub use color::{MAX_STOPS, Oklch, Ramp, Space, mix};
pub use count::Grouped;
pub use ease::Ease;
pub use keyed::Keyed;
pub use motion::{
    DampedSpring, EMPHASIS, FramePacer, MAX_DURATION, MICRO, MotionPolicy, STANDARD, Transition,
};
pub use series::{Series, Smooth, blend_series};
pub use spring::Spring;
pub use stagger::{BorderDraw, Stagger, slide_offset};
pub use tween::{Lerp, Tween};
pub use value::{Animated, MAX_LAYERS, Timing, Value};
pub use wipe::{Wipe, WipeFrom};
