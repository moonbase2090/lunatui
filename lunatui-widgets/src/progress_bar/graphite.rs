// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Color, Rect};
use lunatui_runtime::RenderMode;
use lunatui_theme::Token;

use super::{EIGHTHS, ProgressBar};
use crate::graphite::Face;
use crate::pixel_cx::PixelCx;
use crate::pixel_track::{Band, Track, dimmed, solid};
use crate::{RenderCx, WidgetState};

const TEXT_SIZE: f32 = 0.56;

fn baseline(px: &PixelCx<'_>, face: Face, size: f32, height: f32) -> f32 {
    px.line_metrics(face, size).map_or(height * 0.7, |line| {
        (height + line.ascent - line.descent) / 2.0
    })
}

fn pixel_count(value: usize) -> f32 {
    f32::from(u16::try_from(value).unwrap_or(u16::MAX))
}

fn pixels(columns: u16, cell: u16) -> f32 {
    f32::from(columns) * f32::from(cell)
}

/// Draws the label, a rounded track with continuous fills, and the percentage as proportional
/// text. The cells are the same as in Cell mode, so the layout does not move. Returns `false`,
/// having drawn nothing, when the frame is not Graphite, the sink takes no pixels or the bar asked
/// for cells.
pub(super) fn paint(bar: &ProgressBar<'_>, area: Rect, cx: &mut RenderCx<'_>) -> bool {
    if !bar.pixels || cx.mode() != RenderMode::Graphite {
        return false;
    }
    let track_area = bar.track_area(area);
    let disabled = matches!(bar.state, WidgetState::Disabled);
    let rest = solid(cx, cx.token(Token::Surface1), Token::Surface1);
    let tint = |color: Color| if disabled { dimmed(color, rest) } else { color };
    let ink = if disabled {
        solid(cx, cx.token(Token::TextMuted), Token::TextMuted)
    } else {
        solid(cx, cx.token(Token::TextPrimary), Token::TextPrimary)
    };
    let total = track_area.width.saturating_mul(EIGHTHS);
    let mut bands = Vec::new();
    let mut block = None;
    if bar.sweep.is_some() {
        if let Some(&(start, end, tone)) = bar.spans(total).first() {
            let whole = f64::from(total.max(1));
            let color = tint(solid(cx, bar.color(cx, tone), Token::Accent));
            block = Some((f64::from(start) / whole, f64::from(end) / whole, color));
        }
    } else {
        let mut so_far = 0.0;
        for segment in &bar.segments {
            so_far += super::amount(segment.amount);
            bands.push(Band {
                end: so_far.min(1.0),
                color: tint(solid(cx, bar.color(cx, Some(segment.tone)), Token::Accent)),
            });
        }
    }
    let label = bar.label.as_deref().map(ToString::to_string);
    let percent = bar.percent_text();
    let focused = matches!(bar.state, WidgetState::Focused);
    let track_left = track_area.x.saturating_sub(area.x);
    let track_width = track_area.width;
    cx.replace_with_pixels(area, |px| {
        let cell = px.cell_size();
        let (cell_w, cell_h) = (cell.width_px(), cell.height_px());
        let (Ok(width), Ok(height)) = (usize::try_from(px.width()), usize::try_from(px.height()))
        else {
            return;
        };
        let face = if focused {
            Face::SemiBold
        } else {
            Face::Regular
        };
        let size = f32::from(cell_h) * TEXT_SIZE;
        let middle = pixel_count(height) / 2.0;
        let base = baseline(px, face, size, f32::from(cell_h)) + middle - f32::from(cell_h) / 2.0;
        if let Some(label) = label {
            let room = pixels(track_left, cell_w) - f32::from(cell_w) / 2.0;
            let shown = px.fit(face, size, &label, room).into_owned();
            px.text(face, size, (0.0, base), &shown, ink);
        }
        let track = Track {
            left: usize::from(track_left) * usize::from(cell_w),
            width: usize::from(track_width) * usize::from(cell_w),
            middle: height / 2,
            thickness: (usize::from(cell_h) * 3 / 8).max(3).min(height.max(1)),
        };
        match block {
            Some((from, to, color)) => track.block(px, rest, (from, to), color),
            None => track.pill(px, rest, &bands),
        }
        let shown = percent.trim_start();
        if !shown.is_empty() {
            let edge = pixel_count(width);
            let left = pixels(track_left.saturating_add(track_width), cell_w);
            let room = (edge - left - f32::from(cell_w) / 2.0).max(0.0);
            let shown = px.fit(face, size, shown, room).into_owned();
            let x = edge - px.measure(face, size, &shown);
            px.text(face, size, (x, base), &shown, ink);
        }
    })
}
