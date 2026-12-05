// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! The rounded track that `LineGauge` and `ProgressBar` draw in Graphite mode.

use lunatui_core::Color;
use lunatui_theme::Token;

use crate::RenderCx;
use crate::graphite::Rect as PixelRect;
use crate::pixel_cx::PixelCx;

/// One filled band: it reaches `end` of the track, from its left edge.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Band {
    pub(crate) end: f64,
    pub(crate) color: Color,
}

/// `color` as an RGB color, or the theme's `fallback` when it has no color of its own.
pub(crate) fn solid(cx: &RenderCx<'_>, color: Color, fallback: Token) -> Color {
    let rgb = cx
        .pixel_rgb(color, None)
        .or_else(|| cx.pixel_rgb(cx.token(fallback), None));
    rgb.map_or(color, |[r, g, b]| Color::Rgb(r, g, b))
}

/// Halfway from `color` to `toward`. Colors that are not RGB stay as they are.
pub(crate) fn dimmed(color: Color, toward: Color) -> Color {
    match (color, toward) {
        (Color::Rgb(r, g, b), Color::Rgb(tr, tg, tb)) => {
            Color::Rgb(r.midpoint(tr), g.midpoint(tg), b.midpoint(tb))
        }
        _ => color,
    }
}

fn pixels(value: usize) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

/// Where a pill sits: `thickness` pixels tall across `width` pixels from `left`, centered
/// vertically on `middle`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Track {
    pub(crate) left: usize,
    pub(crate) width: usize,
    pub(crate) middle: usize,
    pub(crate) thickness: usize,
}

impl Track {
    fn rect(self, width: usize, offset: usize) -> PixelRect {
        PixelRect {
            x: self.left + offset,
            y: self.middle.saturating_sub(self.thickness / 2),
            w: width,
            h: self.thickness,
        }
    }

    fn radius(self) -> f32 {
        pixels(self.thickness) / 2.0
    }

    /// `fraction` of the width, to the nearest pixel.
    fn at(self, fraction: f64) -> usize {
        let wide = u32::try_from(self.width).unwrap_or(u32::MAX);
        let target = f64::from(wide) * fraction.clamp(0.0, 1.0) + 0.5;
        let (mut low, mut high) = (0, wide);
        while low < high {
            let mid = low + (high - low).div_ceil(2);
            if f64::from(mid) <= target {
                low = mid;
            } else {
                high = mid - 1;
            }
        }
        usize::try_from(low).unwrap_or(self.width)
    }

    /// The pill in `rest`, with each band drawn from the left edge up to its `end`. Bands are
    /// drawn longest first, so a shorter band lies over a longer one and the colors meet in the
    /// order they were given.
    pub(crate) fn pill(self, px: &mut PixelCx<'_>, rest: Color, bands: &[Band]) {
        if self.width == 0 || self.thickness == 0 {
            return;
        }
        px.fill_rect(self.rect(self.width, 0), self.radius(), rest);
        for band in bands.iter().rev() {
            if band.end <= 0.0 {
                continue;
            }
            let span = self.at(band.end).max(self.thickness).min(self.width);
            px.fill_rect(self.rect(span, 0), self.radius(), band.color);
        }
    }

    /// The pill in `rest` with one block from `from` to `to` (0.0 to 1.0), for work with no
    /// known size.
    pub(crate) fn block(self, px: &mut PixelCx<'_>, rest: Color, span: (f64, f64), color: Color) {
        if self.width == 0 || self.thickness == 0 {
            return;
        }
        px.fill_rect(self.rect(self.width, 0), self.radius(), rest);
        let (start, end) = (self.at(span.0), self.at(span.1));
        let length = end
            .saturating_sub(start)
            .max(self.thickness)
            .min(self.width);
        let offset = start.min(self.width - length);
        px.fill_rect(self.rect(length, offset), self.radius(), color);
    }
}
