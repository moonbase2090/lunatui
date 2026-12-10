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
mod keyed;
mod motion;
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
pub use spring::Spring;
pub use stagger::{BorderDraw, Stagger, slide_offset};
pub use tween::{Lerp, Tween};
pub use value::{Animated, MAX_LAYERS, Timing, Value};
pub use wipe::{Wipe, WipeFrom};
