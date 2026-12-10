// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Color, Grid, Rect, Style, oklab};

use crate::rgb_of;

/// `color` moved toward `to` by `t` (0 keeps `color`, 1 gives `to`), blended in `OKLab`. Colours
/// that are not truecolour are returned unchanged.
#[must_use]
pub fn fade_color(color: Color, to: Color, t: f32) -> Color {
    match (rgb_of(color), rgb_of(to)) {
        (Some(from), Some(end)) => {
            let [r, g, b] = oklab::lerp_rgb(from, end, t);
            Color::Rgb(r, g, b)
        }
        _ => color,
    }
}

/// Moves the foreground and background of every cell in `area` toward `to` by `t`, keeping
/// glyphs. With `t` at 1 the area shows as `to` everywhere.
pub fn fade_rect(grid: &mut Grid, area: Rect, to: Color, t: f32) {
    if t <= 0.0 {
        return;
    }
    let end_x = area.x.saturating_add(area.width).min(grid.width());
    let end_y = area.y.saturating_add(area.height).min(grid.height());
    for y in area.y..end_y {
        for x in area.x..end_x {
            let Some(cell) = grid.get(x, y) else {
                continue;
            };
            let style = cell.style();
            let faded = Style {
                fg: fade_color(style.fg, to, t),
                bg: fade_color(style.bg, to, t),
                ..style
            };
            grid.set_style(Rect::new(x, y, 1, 1), faded);
        }
    }
}

/// Fades every cell of `area` right of the wipe line to `to`, where the line sits at `progress`
/// (0 to 1) of the width. A reveal moves it from 0 to 1.
pub fn wipe(grid: &mut Grid, area: Rect, to: Color, progress: f32) {
    let progress = progress.clamp(0.0, 1.0);
    let shown = f32::from(area.width) * progress;
    let whole = whole_cells(shown, area.width);
    let edge = shown - f32::from(whole);
    let right = Rect::new(
        area.x + whole.saturating_add(1).min(area.width),
        area.y,
        area.width.saturating_sub(whole.saturating_add(1)),
        area.height,
    );
    fade_rect(grid, right, to, 1.0);
    if whole < area.width {
        fade_rect(
            grid,
            Rect::new(area.x + whole, area.y, 1, area.height),
            to,
            1.0 - edge,
        );
    }
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the width is at most u16::MAX and shown is not negative"
)]
fn whole_cells(shown: f32, width: u16) -> u16 {
    (shown.floor() as u32).min(u32::from(width)) as u16
}
