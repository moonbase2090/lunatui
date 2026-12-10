// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::Attrs;
use lunatui_core::{Color, Rect, Style};
use lunatui_image::PixelSize;

use crate::RenderCx;
use crate::raster::Window;

#[derive(Clone, Copy)]
pub(super) struct PlotGeometry {
    window: Window,
    width: f64,
    height: f64,
    column: f64,
}

impl PlotGeometry {
    pub(super) fn new(window: Window, size: PixelSize, cells: Rect) -> Self {
        let width = f64::from(size.width());
        Self {
            window,
            width,
            height: f64::from(size.height()),
            column: width / f64::from(cells.width),
        }
    }

    fn position(self, point: (f64, f64)) -> Option<(f64, f64)> {
        let (x, y) = self.window.normalized(point);
        (x.is_finite() && y.is_finite()).then(|| {
            (
                x.clamp(0.0, 1.0) * (self.width - 1.0) + 0.5,
                (1.0 - y.clamp(0.0, 1.0)) * (self.height - 1.0) + 0.5,
            )
        })
    }

    pub(super) fn point(self, point: (f64, f64)) -> Option<(f64, f64)> {
        self.window.contains(point).then_some(())?;
        self.position(point)
    }

    pub(super) fn segment(self, from: (f64, f64), to: (f64, f64)) -> Option<[(f64, f64); 2]> {
        let (from, to) = self.window.clip(from, to)?;
        Some([self.position(from)?, self.position(to)?])
    }

    pub(super) fn bar(self, point: (f64, f64)) -> Option<[f64; 4]> {
        self.window.contains(point).then_some(())?;
        let (x, y) = self.window.normalized(point);
        let left = x.clamp(0.0, 1.0) * (self.width - self.column);
        let height = y.clamp(0.0, 1.0) * self.height;
        Some([left, self.height - height, self.column, height])
    }

    pub(super) fn span(self, from: f64, to: f64, y: f64) -> [f64; 4] {
        let (left, height) = self.window.normalized((from, y));
        let (right, _) = self.window.normalized((to, y));
        let start = left.clamp(0.0, 1.0) * (self.width - self.column);
        let end = right.clamp(0.0, 1.0) * (self.width - self.column);
        let height = height.clamp(0.0, 1.0) * self.height;
        if to > from {
            [
                start.min(end),
                self.height - height,
                (end - start).abs(),
                height,
            ]
        } else {
            [start, self.height - height, self.column, height]
        }
    }

    pub(super) fn point_radius(self) -> f64 {
        (self.column * 0.18).clamp(1.5, 3.0)
    }

    pub(super) fn stroke_width(self) -> f64 {
        (self.column * 0.16).clamp(1.5, 3.0)
    }
}

pub(super) fn series_rgb(style: Style, cx: &RenderCx<'_>) -> Option<[u8; 3]> {
    let supported = Attrs::new().set_dim(true).to_bits();
    if style.attrs.to_bits() & !supported != 0 || style.bg != Color::Default {
        return None;
    }
    let mut rgb = cx.pixel_rgb(style.fg, None)?;
    if style.attrs.dim() {
        for channel in &mut rgb {
            *channel /= 2;
        }
    }
    Some(rgb)
}
