// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Color, Rect};
use lunatui_image::vector::{El, MAX_ELEMENTS, Paint, fill, point, rect_path, stroke};

use super::{Chart, LegendLayout, Look, PlotTarget, pixel::color};
use crate::raster::Window;
use crate::{RenderCx, vector};

impl Chart<'_> {
    pub(super) fn draw_vectors(
        &self,
        area: Rect,
        legend: Option<&LegendLayout<'_>>,
        look: &Look,
        cx: &mut RenderCx<'_>,
    ) -> bool {
        let window = Window {
            x: self.x_axis.bounds,
            y: self.y_axis.bounds,
        };
        if !window.usable() || self.datasets.len() > 256 {
            return false;
        }
        if self
            .datasets
            .iter()
            .try_fold(0_usize, |total, set| total.checked_add(set.data.len()))
            .is_none_or(|points| points > MAX_ELEMENTS / 5)
        {
            return false;
        }
        let colors: Option<Vec<_>> = (0..self.datasets.len())
            .map(|index| color(self.series_style(cx, index), cx))
            .collect();
        let Some(colors) = colors else {
            return false;
        };
        let legend_ink = legend.and_then(|_| cx.pixel_rgb(look.legend_bg, None));
        if legend.is_some() && legend_ink.is_none() {
            return false;
        }
        let drawn = vector::draw(
            cx,
            area,
            self.requested_mode,
            "Chart",
            Color::Default,
            |w, h| {
                let mut draws = Vec::new();
                for (dataset, &[r, g, b]) in self.datasets.iter().zip(&colors) {
                    let mut plot = VectorPlot {
                        window,
                        width: f64::from(w),
                        height: f64::from(h),
                        cell: f64::from(w) / f64::from(area.width),
                        fills: Vec::new(),
                        strokes: Vec::new(),
                    };
                    dataset.plot_into(&mut plot);
                    let paint = Paint::Solid([r, g, b, 255]);
                    if !plot.fills.is_empty() {
                        draws.push(fill(plot.fills, paint.clone()));
                    }
                    if !plot.strokes.is_empty() {
                        draws.push(stroke(plot.strokes, paint));
                    }
                }
                if let (Some(legend), Some([r, g, b])) = (legend, legend_ink) {
                    let x = f64::from(w) / f64::from(area.width);
                    let y = f64::from(h) / f64::from(area.height);
                    let left = f64::from(legend.area.x - area.x) * x;
                    let top = f64::from(legend.area.y - area.y) * y;
                    let path = rect_path(
                        left,
                        top,
                        left + f64::from(legend.area.width) * x,
                        top + f64::from(legend.area.height) * y,
                    );
                    draws.push(fill(path.to_vec(), Paint::Solid([r, g, b, 255])));
                }
                (!draws.is_empty()).then_some(draws)
            },
        );
        if drawn && let Some(legend) = legend {
            self.draw_legend(legend, look, cx, true);
        }
        drawn
    }
}

struct VectorPlot {
    window: Window,
    width: f64,
    height: f64,
    cell: f64,
    fills: Vec<El>,
    strokes: Vec<El>,
}

impl VectorPlot {
    fn position(&self, sample: (f64, f64)) -> (f64, f64) {
        let (x, y) = self.window.normalized(sample);
        (
            x.clamp(0.0, 1.0) * (self.width - 1.0) + 0.5,
            (1.0 - y.clamp(0.0, 1.0)) * (self.height - 1.0) + 0.5,
        )
    }

    fn column(&mut self, left: f64, right: f64, level: f64) {
        if right > left && level > 0.0 {
            self.fills.extend(rect_path(
                left,
                (1.0 - level.min(1.0)) * self.height,
                right,
                self.height,
            ));
        }
    }
}

impl PlotTarget for VectorPlot {
    fn point(&mut self, sample: (f64, f64)) {
        if self.window.contains(sample) {
            let (x, y) = self.position(sample);
            let reach = (self.cell * 0.18).clamp(1.5, 3.0);
            self.fills.extend(rect_path(
                (x - reach).max(0.0),
                (y - reach).max(0.0),
                (x + reach).min(self.width),
                (y + reach).min(self.height),
            ));
        }
    }

    fn segment(&mut self, from: (f64, f64), to: (f64, f64)) {
        if let Some((from, to)) = self.window.clip(from, to) {
            let (x0, y0) = self.position(from);
            let (x1, y1) = self.position(to);
            self.strokes
                .extend([El::Move(point(x0, y0)), El::Line(point(x1, y1))]);
        }
    }

    fn bar(&mut self, sample: (f64, f64)) {
        if self.window.contains(sample) {
            let (x, y) = self.window.normalized(sample);
            let left = x.clamp(0.0, 1.0) * (self.width - self.cell);
            self.column(left, left + self.cell, y);
        }
    }

    fn span(&mut self, from: f64, to: f64, level: f64) {
        let (from_x, level) = self.window.normalized((from, level));
        let (to_x, _) = self.window.normalized((to, 0.0));
        let left = from_x.clamp(0.0, 1.0) * (self.width - self.cell);
        let right = to_x.clamp(0.0, 1.0) * (self.width - self.cell);
        if to > from {
            self.column(left.min(right), left.max(right), level);
        } else {
            self.column(left, left + self.cell, level);
        }
    }
}
