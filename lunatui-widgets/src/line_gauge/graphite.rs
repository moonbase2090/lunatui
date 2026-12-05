// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::Rect;
use lunatui_runtime::RenderMode;
use lunatui_theme::Token;

use super::LineGauge;
use crate::RenderCx;
use crate::pixel_track::{Band, Track, solid};

/// Draws the line as a rounded track whose fill ends at the exact ratio. Returns `false`,
/// having drawn nothing, when the frame is not Graphite or the sink takes no pixels.
pub(super) fn paint(gauge: &LineGauge, area: Rect, cx: &mut RenderCx<'_>) -> bool {
    if cx.mode() != RenderMode::Graphite {
        return false;
    }
    let filled = solid(cx, gauge.filled.fg, Token::Accent);
    let rest = solid(cx, gauge.unfilled.fg, Token::Surface1);
    let row = Rect::new(area.x, area.y + area.height / 2, area.width, 1);
    let ratio = f64::from(gauge.ratio);
    cx.replace_with_pixels(row, |px| {
        let cell_h = usize::from(px.cell_size().height_px());
        let (Ok(width), Ok(height)) = (usize::try_from(px.width()), usize::try_from(px.height()))
        else {
            return;
        };
        let track = Track {
            left: 0,
            width,
            middle: height / 2,
            thickness: (cell_h / 4).max(2),
        };
        track.pill(
            px,
            rest,
            &[Band {
                end: ratio,
                color: filled,
            }],
        );
    })
}
