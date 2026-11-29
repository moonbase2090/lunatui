// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use ab_glyph_rasterizer::{Point, Rasterizer, point};
use skrifa::instance::{LocationRef, Size};
use skrifa::metrics::GlyphMetrics;
use skrifa::outline::{DrawSettings, OutlineGlyphCollection, OutlinePen};
use skrifa::raw::FileRef;
use skrifa::{FontRef, GlyphId, MetadataProvider, charmap::Charmap};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Metrics {
    pub(crate) xmin: i32,
    pub(crate) ymin: i32,
    pub(crate) width: usize,
    pub(crate) height: usize,
}

#[derive(Clone, Copy, Debug)]
struct Lines {
    ascent: f32,
    descent: f32,
    line_gap: f32,
}

pub(crate) struct Font {
    charmap: Charmap<'static>,
    advances: GlyphMetrics<'static>,
    outlines: OutlineGlyphCollection<'static>,
    lines: Lines,
    units_per_em: f32,
}

impl Font {
    pub(crate) fn parse(data: &'static [u8]) -> Option<Self> {
        let font = match FileRef::new(data).ok()? {
            FileRef::Font(font) => font,
            FileRef::Collection(collection) => collection.get(0).ok()?,
        };
        Self::from_font(&font)
    }

    fn from_font(font: &FontRef<'static>) -> Option<Self> {
        let unscaled = font.metrics(Size::unscaled(), LocationRef::default());
        if unscaled.units_per_em == 0 {
            return None;
        }
        Some(Self {
            charmap: font.charmap(),
            advances: font.glyph_metrics(Size::unscaled(), LocationRef::default()),
            outlines: font.outline_glyphs(),
            lines: Lines {
                ascent: unscaled.ascent,
                descent: unscaled.descent,
                line_gap: unscaled.leading,
            },
            units_per_em: f32::from(unscaled.units_per_em),
        })
    }

    fn scale(&self, px: f32) -> f32 {
        px / self.units_per_em
    }

    pub(crate) fn line_metrics(&self, px: f32) -> (f32, f32, f32) {
        let scale = self.scale(px);
        (
            self.lines.ascent * scale,
            self.lines.descent * scale,
            self.lines.line_gap * scale,
        )
    }

    pub(crate) fn glyph_index(&self, character: char) -> u32 {
        self.charmap.map(character).map_or(0, GlyphId::to_u32)
    }

    pub(crate) fn advance(&self, index: u32, px: f32) -> f32 {
        self.advances
            .advance_width(GlyphId::new(index))
            .unwrap_or(0.0)
            * self.scale(px)
    }

    pub(crate) fn rasterize(&self, index: u32, px: f32) -> (Metrics, Vec<u8>) {
        let mut path = Path {
            scale: self.scale(px),
            ..Path::default()
        };
        let drawn = self.outlines.get(GlyphId::new(index)).is_some_and(|glyph| {
            glyph
                .draw(
                    DrawSettings::unhinted(Size::unscaled(), LocationRef::default()),
                    &mut path,
                )
                .is_ok()
        });
        if !drawn {
            return (Metrics::default(), Vec::new());
        }
        path.close();
        path.rasterize()
    }
}

#[derive(Clone, Copy)]
enum Segment {
    Line(Point, Point),
    Quad(Point, Point, Point),
    Cubic(Point, Point, Point, Point),
}

#[derive(Default)]
struct Path {
    scale: f32,
    segments: Vec<Segment>,
    start: Option<Point>,
    pen: Point,
    min: Option<Point>,
    max: Point,
}

impl Path {
    fn at(&self, x: f32, y: f32) -> Point {
        point(x * self.scale, y * self.scale)
    }

    fn see(&mut self, p: Point) {
        match &mut self.min {
            None => {
                self.min = Some(p);
                self.max = p;
            }
            Some(min) => {
                min.x = min.x.min(p.x);
                min.y = min.y.min(p.y);
                self.max.x = self.max.x.max(p.x);
                self.max.y = self.max.y.max(p.y);
            }
        }
    }

    fn rasterize(&self) -> (Metrics, Vec<u8>) {
        let Some(min) = self.min else {
            return (Metrics::default(), Vec::new());
        };
        let (left, bottom) = (min.x.floor(), min.y.floor());
        let (right, top) = (self.max.x.ceil(), self.max.y.ceil());
        let (xmin, ymin) = (whole(left), whole(bottom));
        let width = usize::try_from(whole(right).saturating_sub(xmin)).unwrap_or(0);
        let height = usize::try_from(whole(top).saturating_sub(ymin)).unwrap_or(0);
        let metrics = Metrics {
            xmin,
            ymin,
            width,
            height,
        };
        if width == 0 || height == 0 {
            return (metrics, Vec::new());
        }
        let place = |p: Point| point(p.x - left, top - p.y);
        let mut raster = Rasterizer::new(width, height);
        for segment in &self.segments {
            match *segment {
                Segment::Line(a, b) => raster.draw_line(place(a), place(b)),
                Segment::Quad(a, b, c) => raster.draw_quad(place(a), place(b), place(c)),
                Segment::Cubic(a, b, c, d) => {
                    raster.draw_cubic(place(a), place(b), place(c), place(d));
                }
            }
        }
        let mut coverage = vec![0; width * height];
        raster.for_each_pixel(|index, alpha| {
            if let Some(cell) = coverage.get_mut(index) {
                *cell = byte(alpha);
            }
        });
        (metrics, coverage)
    }
}

impl OutlinePen for Path {
    fn move_to(&mut self, x: f32, y: f32) {
        self.close();
        let p = self.at(x, y);
        self.see(p);
        self.start = Some(p);
        self.pen = p;
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.at(x, y);
        self.see(p);
        self.segments.push(Segment::Line(self.pen, p));
        self.pen = p;
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        let (from, control, to) = (self.pen, self.at(cx0, cy0), self.at(x, y));
        self.see(to);
        let turns = [
            quad_turn(from.x, control.x, to.x),
            quad_turn(from.y, control.y, to.y),
        ];
        for turn in turns.into_iter().flatten() {
            self.see(quad_at(from, control, to, turn));
        }
        self.segments.push(Segment::Quad(from, control, to));
        self.pen = to;
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        let (a, c0, c1, p) = (
            self.pen,
            self.at(cx0, cy0),
            self.at(cx1, cy1),
            self.at(x, y),
        );
        self.see(p);
        for t in cubic_turns(a.x, c0.x, c1.x, p.x)
            .into_iter()
            .chain(cubic_turns(a.y, c0.y, c1.y, p.y))
            .flatten()
        {
            self.see(cubic_at(a, c0, c1, p, t));
        }
        self.segments.push(Segment::Cubic(a, c0, c1, p));
        self.pen = p;
    }

    fn close(&mut self) {
        if let Some(start) = self.start.take() {
            self.segments.push(Segment::Line(self.pen, start));
            self.pen = start;
        }
    }
}

fn quad_turn(a: f32, c: f32, b: f32) -> Option<f32> {
    let denominator = a - 2.0 * c + b;
    let t = (a - c) / denominator;
    (denominator != 0.0 && t > 0.0 && t < 1.0).then_some(t)
}

fn quad_at(from: Point, control: Point, to: Point, turn: f32) -> Point {
    let rest = 1.0 - turn;
    let (w0, w1, w2) = (rest * rest, 2.0 * rest * turn, turn * turn);
    point(
        w0 * from.x + w1 * control.x + w2 * to.x,
        w0 * from.y + w1 * control.y + w2 * to.y,
    )
}

fn cubic_turns(a: f32, c0: f32, c1: f32, b: f32) -> [Option<f32>; 2] {
    let qa = -a + 3.0 * c0 - 3.0 * c1 + b;
    let qb = 2.0 * (a - 2.0 * c0 + c1);
    let qc = c0 - a;
    let inside = |t: f32| (t > 0.0 && t < 1.0).then_some(t);
    if qa.abs() < 1e-6 {
        return [(qb != 0.0).then(|| -qc / qb).and_then(inside), None];
    }
    let discriminant = qb * qb - 4.0 * qa * qc;
    if discriminant < 0.0 {
        return [None, None];
    }
    let root = discriminant.sqrt();
    [
        inside((-qb + root) / (2.0 * qa)),
        inside((-qb - root) / (2.0 * qa)),
    ]
}

fn cubic_at(a: Point, c0: Point, c1: Point, b: Point, t: f32) -> Point {
    let u = 1.0 - t;
    let (w0, w1, w2, w3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
    point(
        w0 * a.x + w1 * c0.x + w2 * c1.x + w3 * b.x,
        w0 * a.y + w1 * c0.y + w2 * c1.y + w3 * b.y,
    )
}

fn whole(value: f32) -> i32 {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "inputs are finite glyph bounds or coverage, far inside the i32 range, and the cast saturates"
    )]
    let value = value as i32;
    value
}

fn byte(alpha: f32) -> u8 {
    u8::try_from(whole(alpha.abs() * 255.9).clamp(0, 255)).unwrap_or(u8::MAX)
}
