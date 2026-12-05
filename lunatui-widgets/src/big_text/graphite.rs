// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::Rect;
use lunatui_runtime::RenderMode;
use lunatui_theme::Token;

use super::{Alignment, BigText, WidgetState, aligned_offset_pixels};
use crate::RenderCx;
use crate::graphite::Face;
use crate::pixel_track::solid;

/// Share of the rows' height that the type's em box takes.
const EM: f32 = 0.9;

/// Draws the text as large smooth type that fills the rows the bitmap would use, shrunk to fit
/// the width when it is wider. Returns `false`, having drawn nothing, when the frame is not
/// Graphite, the sink takes no pixels or the text asked for the bitmap.
pub(super) fn paint(text: &BigText<'_>, area: Rect, rows: u16, cx: &mut RenderCx<'_>) -> bool {
    if !text.pixels || cx.mode() != RenderMode::Graphite {
        return false;
    }
    let shown: String = text.glyphs().collect();
    if shown.trim().is_empty() {
        return false;
    }
    let style = text.paint_style(cx);
    let fg = if text.styled || text.row_styles.is_empty() {
        style.fg
    } else {
        text.row_style(0, style).fg
    };
    let fallback = if matches!(text.state, WidgetState::Disabled) && !text.styled {
        Token::TextMuted
    } else {
        Token::TextPrimary
    };
    let color = solid(cx, fg, fallback);
    let alignment: Alignment = text.alignment;
    let face = Face::SemiBold;
    cx.replace_with_pixels(Rect::new(area.x, area.y, area.width, rows), |px| {
        let (Ok(width), Ok(height)) = (u16::try_from(px.width()), u16::try_from(px.height()))
        else {
            return;
        };
        let (width, height) = (f32::from(width), f32::from(height));
        let mut size = height * EM;
        let natural = px.measure(face, size, &shown);
        if natural > width && natural > 0.0 {
            size *= width / natural;
        }
        let measured = px.measure(face, size, &shown);
        let base = px.line_metrics(face, size).map_or(height * 0.75, |line| {
            (height + line.ascent - line.descent) / 2.0
        });
        let x = aligned_offset_pixels(alignment, width, measured);
        px.text(face, size, (x, base), &shown, color);
    })
}
