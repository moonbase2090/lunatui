// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::Rect;
use lunatui_runtime::RenderMode;
use lunatui_theme::Token;

use super::Tabs;
use crate::RenderCx;
use crate::graphite::Rect as PixelRect;
use crate::graphite_ui::{TEXT_SIZE, baseline, face, ink, mix, pixels};

const TRACK_OPACITY: f32 = 0.55;

pub(super) fn paint(tabs: &Tabs, area: Rect, cx: &mut RenderCx<'_>) -> bool {
    if cx.mode() != RenderMode::Graphite {
        return false;
    }
    let boxed = tabs.boxed.is_some() && area.height >= 3;
    let (rows, label_row) = if boxed { (3, 1) } else { (1, 0) };
    let slots: Vec<(usize, Rect)> = tabs
        .tab_areas(area)
        .into_iter()
        .map(|(index, rect)| {
            if boxed && rect.width > 4 {
                (
                    index,
                    Rect::new(rect.x + 2, rect.y, rect.width - 4, rect.height),
                )
            } else {
                (index, rect)
            }
        })
        .collect();
    if slots.is_empty() {
        return false;
    }
    let strip = Rect::new(area.x, area.y, area.width, rows.min(area.height));
    let surface = cx.token(Token::Surface1);
    let ground = cx.token(Token::Surface0);
    let strong = cx.token(Token::TextPrimary);
    let chosen = ink(tabs.highlight.fg, strong);
    let quiet = mix(ink(tabs.style.fg, strong), ground, 0.35);
    let titles: Vec<(usize, Rect, bool, &str)> = slots
        .iter()
        .filter_map(|&(index, rect)| {
            tabs.titles
                .get(index)
                .map(|title| (index, rect, index == tabs.selected, title.as_str()))
        })
        .collect();
    let weight = |selected: bool| {
        if selected {
            lunatui_core::Style::new().with_attrs(lunatui_core::Attrs::new().set_bold(true))
        } else {
            tabs.style
        }
    };
    cx.replace_with_pixels(strip, |px| {
        let cell = px.cell_size();
        let (cell_w, cell_h) = (usize::from(cell.width_px()), usize::from(cell.height_px()));
        let Ok(width) = usize::try_from(px.width()) else {
            return;
        };
        let size = pixels(cell_h) * TEXT_SIZE;
        let row = label_row * cell_h;
        let inset = (cell_h / 16).max(1);
        let local = |rect: &Rect| {
            (
                usize::from(rect.x - area.x) * cell_w,
                usize::from(rect.width) * cell_w,
            )
        };
        let pad = cell_w / 2;
        let (first, _) = local(&titles[0].1);
        let (last_x, last_w) = local(&titles[titles.len() - 1].1);
        let track_x = first.saturating_sub(pad);
        let track_right = (last_x + last_w + pad).min(width);
        let track = PixelRect {
            x: track_x,
            y: row + inset,
            w: track_right.saturating_sub(track_x),
            h: cell_h.saturating_sub(inset * 2).max(1),
        };
        px.fill_rect_with_opacity(track, pixels(track.h) * 0.3, surface, TRACK_OPACITY);
        for &(_, rect, selected, title) in &titles {
            let (x, w) = local(&rect);
            let left = x.saturating_sub(pad);
            let pill = PixelRect {
                x: left,
                y: track.y + inset,
                w: (x + w + pad).min(width).saturating_sub(left),
                h: track.h.saturating_sub(inset * 2).max(1),
            };
            if selected {
                px.fill_rect(pill, pixels(pill.h) * 0.3, surface);
            }
            let style = weight(selected);
            let face = face(style);
            let shown = px
                .fit(face, size, title, pixels(pill.w).max(1.0))
                .into_owned();
            let left = pixels(pill.x) + (pixels(pill.w) - px.measure(face, size, &shown)) / 2.0;
            let y = pixels(row) + baseline(px, face, size, pixels(cell_h));
            let color = if selected { chosen } else { quiet };
            px.text(face, size, (left, y), &shown, color);
        }
    })
}
