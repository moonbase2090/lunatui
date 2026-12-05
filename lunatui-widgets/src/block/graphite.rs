// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Color, Rect};
use lunatui_runtime::RenderMode;
use lunatui_theme::Token;

use super::{Alignment, Block, TitlePosition};
use crate::RenderCx;
use crate::borders::Borders;
use crate::graphite::{Face, Rect as PixelRect};
use crate::graphite_ui::{TEXT_SIZE, baseline, face, ink, mix, pixels, whole};

const UNDER_TEXT: i32 = -1;

struct Label {
    left: usize,
    row: usize,
    text: String,
    face: Face,
    color: Color,
}

pub(super) fn paint(block: &Block, area: Rect, cx: &mut RenderCx<'_>) -> bool {
    if cx.mode() != RenderMode::Graphite
        || block.borders != Borders::ALL
        || area.width < 2
        || area.height < 2
    {
        return false;
    }
    let strong = cx.token(Token::TextPrimary);
    let ground = cx.token(Token::Surface0);
    let line = ink(block.border_style.fg, mix(strong, ground, 0.7));
    let fallback = cx
        .pixel_target(area)
        .and_then(lunatui_image::PixelTarget::background)
        .unwrap_or([0, 0, 0]);
    let gap = cx
        .pixel_backdrop(Rect::new(area.x, area.y, 1, 1), Some(fallback), true)
        .and_then(|colors| colors.first().copied())
        .map_or(ground, |[red, green, blue]| Color::Rgb(red, green, blue));
    let mut labels = Vec::new();
    for position in [TitlePosition::Top, TitlePosition::Bottom] {
        let row = match position {
            TitlePosition::Top => 0,
            TitlePosition::Bottom => usize::from(area.height - 1),
        };
        for alignment in [Alignment::Left, Alignment::Center, Alignment::Right] {
            block.visit_titles(position, alignment, area, |placement| {
                labels.push((
                    usize::from(placement.x - area.x),
                    row,
                    placement.text.to_owned(),
                    placement.style,
                ));
            });
        }
    }
    cx.paint_pixels(area, UNDER_TEXT, |px| {
        let cell = px.cell_size();
        let (cell_w, cell_h) = (usize::from(cell.width_px()), usize::from(cell.height_px()));
        let (Ok(width), Ok(height)) = (usize::try_from(px.width()), usize::try_from(px.height()))
        else {
            return;
        };
        let hairline = (cell_h / 16).max(1);
        let outline = PixelRect {
            x: cell_w / 2,
            y: cell_h / 2,
            w: width.saturating_sub(cell_w),
            h: height.saturating_sub(cell_h),
        };
        px.stroke_rect(outline, pixels(cell_h) * 0.3, pixels(hairline), line);
        let size = pixels(cell_h) * TEXT_SIZE;
        let drawn: Vec<Label> = labels
            .iter()
            .map(|(column, row, text, style)| Label {
                left: column * cell_w,
                row: *row,
                text: text.clone(),
                face: face(*style),
                color: ink(style.fg, strong),
            })
            .collect();
        for label in &drawn {
            let shown = px.fit(
                label.face,
                size,
                &label.text,
                pixels(width.saturating_sub(label.left)),
            );
            let text_w = px.measure(label.face, size, &shown);
            let pad = pixels(cell_w) * 0.35;
            let top = label.row * cell_h;
            px.fill_rect(
                PixelRect {
                    x: label.left.saturating_sub(whole(pad)),
                    y: top + cell_h / 2 - hairline,
                    w: whole(text_w + pad * 2.0),
                    h: hairline * 3,
                },
                0.0,
                gap,
            );
            let y = pixels(top) + baseline(px, label.face, size, pixels(cell_h));
            px.text(
                label.face,
                size,
                (pixels(label.left), y),
                &shown,
                label.color,
            );
        }
    })
}
