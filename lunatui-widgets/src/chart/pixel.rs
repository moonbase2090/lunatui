// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::Rect;
use lunatui_image::{ImageSource, PixelSize};
use tiny_skia::{FillRule, LineCap, Paint, PathBuilder, Pixmap, Stroke, Transform};

use super::pixel_geometry::{PlotGeometry, series_rgb};
use super::{Chart, GraphType, LegendLayout, Look, PlotTarget};
use crate::RenderCx;
use crate::raster::Window;

impl Chart<'_> {
    pub(super) fn draw_pixels(
        &self,
        plot: Rect,
        legend: Option<&LegendLayout<'_>>,
        look: &Look,
        cx: &mut RenderCx<'_>,
    ) -> bool {
        let Some(target) = cx.pixel_target(plot) else {
            return false;
        };
        let size = target.size();
        if size.width() > 4096
            || size.height() > 4096
            || size
                .width()
                .checked_mul(size.height())
                .is_none_or(|n| n > 1_048_576)
            || self.datasets.len() > 256
            || work(self, plot, size).is_none_or(|cost| cost > 32 * 1024 * 1024)
            || (legend.is_some() && !target.text_underlay())
        {
            return false;
        }
        let window = Window {
            x: self.x_axis.bounds,
            y: self.y_axis.bounds,
        };
        if !window.usable() {
            return false;
        }
        let colors: Option<Vec<_>> = (0..self.datasets.len())
            .map(|index| series_rgb(self.series_style(cx, index), cx))
            .collect();
        let Some(colors) = colors else {
            return false;
        };
        if let Some(legend) = legend {
            self.draw_legend(legend, look, cx, false);
        }
        let Some(backdrop) = cx.pixel_backdrop(plot, target.background(), target.text_underlay())
        else {
            return false;
        };
        let Some(mut pixels) = Pixmap::new(size.width(), size.height()) else {
            return false;
        };
        background(&mut pixels, plot, &backdrop, None);
        let geometry = PlotGeometry::new(window, size, plot);
        for (set, rgb) in self.datasets.iter().zip(&colors) {
            let mut paths = PixelPlot {
                fills: PathBuilder::new(),
                strokes: PathBuilder::new(),
                geometry,
            };
            set.plot_into(&mut paths);
            paths.paint(&mut pixels, *rgb);
        }
        if let Some(legend) = legend {
            background(&mut pixels, plot, &backdrop, Some(legend.area));
            swatches(&mut pixels, plot, legend, &colors);
        }
        let Ok(source) = ImageSource::rgba8(
            size.width(),
            size.height(),
            pixels.take().into_boxed_slice(),
        ) else {
            return false;
        };
        cx.submit_raster(&source, plot, if legend.is_some() { -1 } else { 0 })
    }
}

fn work(chart: &Chart<'_>, plot: Rect, size: PixelSize) -> Option<u64> {
    let width = u64::from(size.width());
    let height = u64::from(size.height());
    let pixels = width.checked_mul(height)?;
    let mut total = pixels.checked_mul(3)?;
    let mut count = 0_u64;
    for set in chart.datasets {
        let points = u64::try_from(set.data.len()).ok()?;
        count = count.checked_add(points).filter(|value| *value <= 65_536)?;
        if points == 0 {
            continue;
        }
        let primitive = match set.graph_type {
            GraphType::Line if points > 1 => points
                .checked_sub(1)?
                .checked_mul(width.checked_add(height)?)?
                .checked_mul(12)?,
            GraphType::Step if points > 1 => points
                .checked_sub(1)?
                .checked_mul(width.checked_add(height)?)?
                .checked_mul(24)?,
            GraphType::Line | GraphType::Scatter | GraphType::Step => points.checked_mul(64)?,
            GraphType::StepArea => points
                .checked_mul(width.checked_add(2)?)?
                .checked_mul(height.checked_add(2)?)?,
            GraphType::Bar => points
                .checked_mul(width.div_ceil(u64::from(plot.width)).checked_add(2)?)?
                .checked_mul(height.checked_add(2)?)?,
        };
        total = total.checked_add(pixels)?.checked_add(primitive)?;
    }
    Some(total)
}

fn background(pixels: &mut Pixmap, plot: Rect, colors: &[[u8; 3]], only: Option<Rect>) {
    let width = usize::try_from(pixels.width()).unwrap_or(0);
    let height = usize::try_from(pixels.height()).unwrap_or(0);
    for (index, pixel) in pixels
        .data_mut()
        .as_chunks_mut::<4>()
        .0
        .iter_mut()
        .enumerate()
    {
        let x = index % width * usize::from(plot.width) / width;
        let y = index / width * usize::from(plot.height) / height;
        if let Some(only) = only {
            let column = usize::from(plot.x) + x;
            let row = usize::from(plot.y) + y;
            if column < usize::from(only.x)
                || column >= usize::from(only.x) + usize::from(only.width)
                || row < usize::from(only.y)
                || row >= usize::from(only.y) + usize::from(only.height)
            {
                continue;
            }
        }
        pixel[..3].copy_from_slice(&colors[y * usize::from(plot.width) + x]);
        pixel[3] = 255;
    }
}

fn swatches(pixels: &mut Pixmap, plot: Rect, legend: &LegendLayout<'_>, colors: &[[u8; 3]]) {
    let width = f64::from(pixels.width()) / f64::from(plot.width);
    let height = f64::from(pixels.height()) / f64::from(plot.height);
    let side = (width * 0.6).min(height * 0.6);
    for (row, (series, _)) in (0_u16..).zip(&legend.entries) {
        let x = f64::from(legend.area.x - plot.x + 2) * width + (width - side) / 2.0;
        let y = f64::from(legend.area.y - plot.y + 1 + row) * height + (height - side) / 2.0;
        if let Some(rect) =
            tiny_skia::Rect::from_xywh(scalar(x), scalar(y), scalar(side), scalar(side))
        {
            let mut paint = Paint::default();
            let [red, green, blue] = colors[*series];
            paint.set_color_rgba8(red, green, blue, 255);
            pixels.fill_rect(rect, &paint, Transform::identity(), None);
        }
    }
}

struct PixelPlot {
    fills: PathBuilder,
    strokes: PathBuilder,
    geometry: PlotGeometry,
}

impl PixelPlot {
    fn paint(self, pixels: &mut Pixmap, [red, green, blue]: [u8; 3]) {
        let mut paint = Paint::default();
        paint.set_color_rgba8(red, green, blue, 255);
        if let Some(path) = self.fills.finish() {
            pixels.fill_path(
                &path,
                &paint,
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
        if let Some(path) = self.strokes.finish() {
            let stroke = Stroke {
                width: scalar(self.geometry.stroke_width()),
                line_cap: LineCap::Round,
                ..Stroke::default()
            };
            pixels.stroke_path(&path, &paint, &stroke, Transform::identity(), None);
        }
    }
}

impl PlotTarget for PixelPlot {
    fn point(&mut self, point: (f64, f64)) {
        if let Some((x, y)) = self.geometry.point(point) {
            self.fills
                .push_circle(scalar(x), scalar(y), scalar(self.geometry.point_radius()));
        }
    }

    fn segment(&mut self, from: (f64, f64), to: (f64, f64)) {
        if let Some([(x0, y0), (x1, y1)]) = self.geometry.segment(from, to) {
            self.strokes.move_to(scalar(x0), scalar(y0));
            self.strokes.line_to(scalar(x1), scalar(y1));
        }
    }

    fn span(&mut self, from_x: f64, to_x: f64, y: f64) {
        self.rectangle(self.geometry.span(from_x, to_x, y));
    }

    fn bar(&mut self, point: (f64, f64)) {
        if let Some(rect) = self.geometry.bar(point) {
            self.rectangle(rect);
        }
    }
}

impl PixelPlot {
    fn rectangle(&mut self, [x, y, width, height]: [f64; 4]) {
        if let Some(rect) =
            tiny_skia::Rect::from_xywh(scalar(x), scalar(y), scalar(width), scalar(height))
        {
            self.fills.push_rect(rect);
        }
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "finite clipped coordinates and raster dimensions are bounded to 4096 pixels"
)]
fn scalar(value: f64) -> f32 {
    value as f32
}
