// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Color, Style};

use crate::graphite::Face;
use crate::pixel_cx::PixelCx;

pub(crate) const TEXT_SIZE: f32 = 0.56;

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "Rounds a finite pixel length, clamped to the surface limit, up to whole pixels"
)]
pub(crate) fn whole(px: f32) -> usize {
    if px.is_finite() {
        px.clamp(0.0, 4096.0).ceil() as usize
    } else {
        0
    }
}

pub(crate) fn pixels(value: usize) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

pub(crate) fn face(style: Style) -> Face {
    if style.attrs.bold() {
        Face::SemiBold
    } else {
        Face::Regular
    }
}

pub(crate) fn baseline(px: &PixelCx<'_>, face: Face, size: f32, height: f32) -> f32 {
    px.line_metrics(face, size).map_or(height * 0.7, |line| {
        (height + line.ascent - line.descent) / 2.0
    })
}

pub(crate) fn ink(color: Color, fallback: Color) -> Color {
    if matches!(color, Color::Default) {
        fallback
    } else {
        color
    }
}

pub(crate) fn mix(from: Color, to: Color, toward: f32) -> Color {
    let (Color::Rgb(r, g, b), Color::Rgb(r2, g2, b2)) = (from, to) else {
        return from;
    };
    let blend = |a: u8, b: u8| {
        let value = f32::from(a) + (f32::from(b) - f32::from(a)) * toward.clamp(0.0, 1.0);
        let rounded = value.round().clamp(0.0, 255.0);
        (0..=255_u8)
            .find(|candidate| f32::from(*candidate) >= rounded)
            .unwrap_or(255)
    };
    Color::Rgb(blend(r, r2), blend(g, g2), blend(b, b2))
}
