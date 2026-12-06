// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use crate::graphite::{Face, Rect as Pixels};
use crate::{Alignment, PixelCx, RenderCx};
use lunatui_core::{Color, Rect, Style};
use lunatui_theme::Token;

pub(crate) fn edge(px: f32) -> u16 {
    u16::try_from(super::text::round(px.max(0.0))).unwrap_or(u16::MAX)
}

#[derive(Clone, Copy)]
pub(crate) struct Ink {
    normal: Color,
    muted: Color,
}

impl Ink {
    pub(crate) fn new(cx: &RenderCx<'_>) -> Self {
        Self {
            normal: cx.token(Token::TextPrimary),
            muted: cx
                .token_named("text.muted")
                .unwrap_or_else(|| cx.token(Token::TextPrimary)),
        }
    }

    pub(crate) fn line(
        self,
        px: &mut PixelCx<'_>,
        bounds: std::ops::Range<u16>,
        text: &str,
        style: Style,
        align: Alignment,
    ) -> f32 {
        let face = if style.attrs.bold() {
            Face::SemiBold
        } else {
            Face::Regular
        };
        let height = f32::from(px.cell_size().height_px());
        let size = height * 0.56;
        let room = f32::from(bounds.end.saturating_sub(bounds.start));
        let shown = px.fit(face, size, text, room).into_owned();
        let width = px.measure(face, size, &shown);
        let spare = (room - width).max(0.0);
        let x = f32::from(bounds.start)
            + match align {
                Alignment::Left => 0.0,
                Alignment::Right => spare,
                Alignment::Center => spare * 0.5,
            };
        let baseline = px.line_metrics(face, size).map_or(height * 0.7, |metrics| {
            (height + metrics.ascent - metrics.descent) * 0.5
        });
        let color = if style.attrs.dim() {
            self.muted
        } else if style.fg == Color::Default {
            self.normal
        } else {
            style.fg
        };
        if style.bg != Color::Default {
            px.fill_rect(
                Pixels {
                    x: usize::from(edge(x)),
                    y: 0,
                    w: usize::from(edge(width)),
                    h: usize::from(px.cell_size().height_px()),
                },
                0.0,
                style.bg,
            );
        }
        px.text(face, size, (x, baseline), &shown, color);
        x + width
    }
}

pub(crate) fn width(px: &PixelCx<'_>) -> u16 {
    u16::try_from(px.width()).unwrap_or(u16::MAX)
}

pub(crate) fn cell(
    cx: &mut RenderCx<'_>,
    area: Rect,
    text: &str,
    style: Style,
    align: Alignment,
) -> bool {
    marked_cell(cx, area, text, style, align, None)
}

pub(crate) fn marked_cell(
    cx: &mut RenderCx<'_>,
    area: Rect,
    text: &str,
    style: Style,
    align: Alignment,
    marker: Option<crate::SortDirection>,
) -> bool {
    if cx.mode() != lunatui_runtime::RenderMode::Graphite
        || cx.drawing_text().is_none()
        || (text.is_empty() && marker.is_none())
        || style.attrs.reverse()
    {
        return false;
    }
    let ink = Ink::new(cx);
    cx.replace_with_pixels(area, |px| {
        let room = width(px);
        if style.bg != Color::Default {
            px.fill_rect(
                Pixels {
                    x: 0,
                    y: 0,
                    w: usize::from(room),
                    h: usize::from(px.cell_size().height_px()),
                },
                0.0,
                style.bg,
            );
        }
        let fore = style.bg(Color::Default);
        if let Some(direction) = marker {
            let end = room.saturating_sub(px.cell_size().width_px());
            ink.line(px, 0..end, text, fore, align);
            let mid_x = f32::midpoint(f32::from(end), f32::from(room));
            let mid_y = f32::from(px.cell_size().height_px()) * 0.5;
            let radius = (f32::from(room - end) * 0.4).min(mid_y);
            let sign = if direction == crate::SortDirection::Ascending {
                -1.0
            } else {
                1.0
            };
            let tip = mid_y + sign * radius * 0.7;
            let base = mid_y - sign * radius * 0.7;
            let color = if fore.fg == Color::Default {
                ink.normal
            } else {
                fore.fg
            };
            px.polygon(
                &[(mid_x, tip), (mid_x - radius, base), (mid_x + radius, base)],
                color,
            );
        } else {
            ink.line(px, 0..room, text, fore, align);
        }
    })
}
