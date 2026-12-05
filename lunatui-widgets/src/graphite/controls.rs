// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use super::{Face, Rect as Pixels};
use crate::{PixelCx, RenderCx};
use lunatui_core::{Color, Rect, Style};

/// Draws one fitted line centered vertically. Returns its right edge in pixels.
pub fn label(px: &mut PixelCx<'_>, x: f32, text: &str, face: Face, size: f32, color: Color) -> f32 {
    let width = f32::from(u16::try_from(px.width()).unwrap_or(u16::MAX));
    let height = f32::from(u16::try_from(px.height()).unwrap_or(u16::MAX));
    let shown = px.fit(face, size, text, (width - x).max(0.0)).into_owned();
    let baseline = px.line_metrics(face, size).map_or(height * 0.7, |line| {
        (height + line.ascent - line.descent) * 0.5
    });
    px.text(face, size, (x, baseline), &shown, color);
    x + px.measure(face, size, &shown)
}

fn row_label(px: &mut PixelCx<'_>, x: u16, text: &str, style: Style, muted: Color) {
    let face = if style.attrs.bold() {
        Face::SemiBold
    } else {
        Face::Regular
    };
    let color = if style.attrs.dim() { muted } else { style.fg };
    label(
        px,
        f32::from(x),
        text,
        face,
        f32::from(px.cell_size().height_px()) * 0.56,
        color,
    );
}

fn rounded(px: &mut PixelCx<'_>, x: u16, y: u16, w: u16, h: u16, color: Color) {
    px.fill_rect(
        Pixels {
            x: x.into(),
            y: y.into(),
            w: w.into(),
            h: h.into(),
        },
        f32::from(h.min(w)) * 0.5,
        color,
    );
}

/// Paints a radio option inside its existing one-row hit rectangle.
pub fn radio(
    cx: &mut RenderCx<'_>,
    rect: Rect,
    name: &str,
    checked: bool,
    mark: Style,
    text: Style,
) -> bool {
    let muted = cx
        .token_named("text.muted")
        .unwrap_or_else(|| cx.token(lunatui_theme::Token::TextPrimary));
    cx.replace_with_text_pixels(rect, |px| {
        let cell = px.cell_size();
        let h = cell.height_px();
        let d = (h - h / 3).min(cell.width_px().saturating_mul(2)).max(1);
        let ring = if mark.attrs.dim() { muted } else { mark.fg };
        let top = (h - d) / 2;
        px.stroke_rect(
            Pixels {
                x: 0,
                y: top.into(),
                w: d.into(),
                h: d.into(),
            },
            f32::from(d) * 0.5,
            (f32::from(h) * if text.attrs.bold() { 0.10 } else { 0.06 }).max(1.0),
            ring,
        );
        if checked {
            let dot = (d / 2).max(1);
            rounded(px, (d - dot) / 2, top + (d - dot) / 2, dot, dot, ring);
        }
        row_label(px, cell.width_px().saturating_mul(2), name, text, muted);
    })
}

/// Paints a switch and label in the same track cells used for hit testing.
pub fn switch(
    cx: &mut RenderCx<'_>,
    rect: Rect,
    name: &str,
    checked: bool,
    cells: u16,
    styles: (Style, Style, Style),
) -> bool {
    let (track, knob, text) = styles;
    let muted = cx
        .token_named("text.muted")
        .unwrap_or_else(|| cx.token(lunatui_theme::Token::TextPrimary));
    let focus_ring = cx.token(lunatui_theme::Token::FocusRing);
    let rail = if track.attrs.dim() { muted } else { track.fg };
    let thumb = if knob.attrs.dim() || knob.fg == rail {
        cx.token(lunatui_theme::Token::Surface0)
    } else {
        knob.fg
    };
    cx.replace_with_text_pixels(rect, |px| {
        let cell = px.cell_size();
        let height = cell.height_px();
        let width = cell.width_px().saturating_mul(cells);
        let band = (height - height / 4).min(width).max(1);
        let top = (height - band) / 2;
        rounded(px, 0, top, width, band, rail);
        if text.attrs.bold() {
            px.stroke_rect(
                Pixels {
                    x: 0,
                    y: top.into(),
                    w: width.into(),
                    h: band.into(),
                },
                f32::from(band) * 0.5,
                1.5,
                focus_ring,
            );
        }
        let inset = (band / 8).max(1).min(band / 2);
        let diameter = band.saturating_sub(inset * 2).max(1);
        let left = if checked {
            width.saturating_sub(diameter + inset)
        } else {
            inset
        };
        rounded(px, left, top + inset, diameter, diameter, thumb);
        row_label(px, width.saturating_add(cell.width_px()), name, text, muted);
    })
}
