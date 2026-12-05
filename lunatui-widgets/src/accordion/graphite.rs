// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Rect, Style};
use lunatui_runtime::RenderMode;
use lunatui_theme::Token;

use crate::RenderCx;
use crate::graphite::{Face, Rect as PixelRect};
use crate::graphite_ui::{TEXT_SIZE, baseline, ink, mix, pixels, whole};

pub(super) struct Header<'t> {
    pub(super) open: bool,
    pub(super) focused: bool,
    pub(super) disabled: bool,
    pub(super) text: Style,
    pub(super) badge_style: Style,
    pub(super) title: (u16, u16, &'t str),
    pub(super) badge: Option<&'t str>,
}

pub(super) fn header(cx: &mut RenderCx<'_>, area: Rect, header: &Header<'_>) -> bool {
    if cx.mode() != RenderMode::Graphite {
        return false;
    }
    let strong = cx.token(Token::TextPrimary);
    let ground = cx.token(Token::Surface0);
    let surface = cx.token(Token::Surface1);
    let accent = cx.token(Token::Accent);
    let ring = cx.token(Token::FocusRing);
    let ink_color = ink(header.text.fg, strong);
    let title_color = if header.disabled {
        mix(ink_color, ground, 0.55)
    } else {
        ink_color
    };
    let quiet = mix(ink(header.badge_style.fg, strong), ground, 0.45);
    cx.replace_with_pixels(area, |px| {
        let cell = px.cell_size();
        let (cell_w, cell_h) = (usize::from(cell.width_px()), usize::from(cell.height_px()));
        let Ok(width) = usize::try_from(px.width()) else {
            return;
        };
        let size = pixels(cell_h) * TEXT_SIZE;
        let inset = (cell_h / 16).max(1);
        let band = PixelRect {
            x: 0,
            y: inset,
            w: width,
            h: cell_h.saturating_sub(inset * 2).max(1),
        };
        if header.focused {
            px.fill_rect_with_opacity(band, pixels(band.h) * 0.25, ring, 0.18);
            let thick = (cell_h * 3 / 28).max(2);
            px.fill_rect(
                PixelRect {
                    x: 0,
                    y: band.y,
                    w: thick,
                    h: band.h,
                },
                pixels(thick) / 2.0,
                accent,
            );
        }
        let reach = pixels(cell_h) * 0.14;
        let (centre_x, centre_y) = (pixels(cell_w) * 1.0, pixels(cell_h) / 2.0);
        let chevron = if header.open {
            [
                (centre_x - reach * 1.4, centre_y - reach * 0.7),
                (centre_x + reach * 1.4, centre_y - reach * 0.7),
                (centre_x, centre_y + reach * 0.9),
            ]
        } else {
            [
                (centre_x - reach * 0.7, centre_y - reach * 1.4),
                (centre_x + reach * 0.9, centre_y),
                (centre_x - reach * 0.7, centre_y + reach * 1.4),
            ]
        };
        px.polygon(&chevron, title_color);
        let face = if header.focused {
            Face::SemiBold
        } else {
            Face::Regular
        };
        let (from, to, title) = header.title;
        let room = pixels(cell_w) * f32::from(to.saturating_sub(from));
        let shown = px.fit(face, size, title, room).into_owned();
        let y = baseline(px, face, size, pixels(cell_h));
        px.text(
            face,
            size,
            (pixels(cell_w) * f32::from(from), y),
            &shown,
            title_color,
        );
        if let Some(badge) = header.badge {
            let size = pixels(cell_h) * TEXT_SIZE;
            let pad = pixels(cell_w) / 2.0;
            let room = (pixels(width) - pad * 2.0).max(1.0);
            let label = px.fit(Face::Regular, size, badge, room).into_owned();
            let text_w = px.measure(Face::Regular, size, &label);
            let pill_w = text_w + pad * 2.0;
            let pill_h = pixels(cell_h) * 0.66;
            let left = (pixels(width) - pill_w).max(0.0);
            px.fill_rect(
                PixelRect {
                    x: whole(left),
                    y: whole((pixels(cell_h) - pill_h) / 2.0),
                    w: whole(pill_w),
                    h: whole(pill_h),
                },
                pill_h / 2.0,
                surface,
            );
            px.text(Face::Regular, size, (left + pad, y), &label, quiet);
        }
    })
}
