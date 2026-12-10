// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! Border draw-in, wipes and cross-fades painted on real grids.

use core::time::Duration;

use lunatui_core::{ClusterTable, Color, Grid, Rect, Style};
use lunatui_motion::effect::{Effect, Palette, crossfade, wipe_between};
use lunatui_motion::{BorderDraw, Ease, Wipe, WipeFrom};

const BG: [u8; 3] = [10, 10, 20];
const FG: [u8; 3] = [230, 230, 240];

fn screen(ch: char, rgb: [u8; 3], width: u16, height: u16) -> Grid {
    let mut grid = Grid::new(width, height);
    let mut clusters = ClusterTable::new();
    let color = Color::Rgb(rgb[0], rgb[1], rgb[2]);
    grid.fill(
        Rect::new(0, 0, width, height),
        Style::new().fg(color).bg(color),
        ch,
        &mut clusters,
    );
    grid
}

fn glyph_row(grid: &Grid, y: u16) -> String {
    let clusters = ClusterTable::new();
    grid.row_display(y, &clusters)
}

#[test]
fn outline_reversed_draws_the_border_in() {
    let palette = Palette::new(FG, BG);
    let area = Rect::new(0, 0, 12, 4);
    let draw = Effect::outline(
        BorderDraw::FromTop,
        Duration::from_millis(400),
        Ease::Linear,
    )
    .reversed();
    let hidden = Color::Rgb(BG[0], BG[1], BG[2]);
    let count_hidden = |elapsed: u64| {
        let mut grid = screen('#', [200, 120, 40], 12, 4);
        draw.render(Duration::from_millis(elapsed), &mut grid, area, &palette);
        let mut edge_hidden = 0;
        for y in 0..4 {
            for x in 0..12 {
                let style = grid.get(x, y).map(lunatui_core::Cell::style);
                let is_edge = x == 0 || y == 0 || x == 11 || y == 3;
                let gone = style.map(|s| s.bg) == Some(hidden);
                assert!(!gone || is_edge, "inside cells are never touched");
                edge_hidden += usize::from(gone);
            }
        }
        edge_hidden
    };
    assert_eq!(count_hidden(0), 28, "all 28 edge cells start hidden");
    let half = count_hidden(200);
    assert!(
        half > 6 && half < 22,
        "about half drawn at half time: {half}"
    );
    assert_eq!(count_hidden(400), 0, "fully drawn at the end");
    // The top centre is drawn before the bottom centre.
    let mut grid = screen('#', [200, 120, 40], 12, 4);
    draw.render(Duration::from_millis(100), &mut grid, area, &palette);
    assert_ne!(grid.get(5, 0).map(|c| c.style().bg), Some(hidden));
    assert_eq!(grid.get(5, 3).map(|c| c.style().bg), Some(hidden));
}

#[test]
fn wipe_between_shows_old_ahead_and_new_behind() {
    let palette = Palette::new(FG, BG);
    let old = screen('o', [200, 40, 40], 20, 3);
    let new = screen('n', [40, 40, 200], 20, 3);
    let area = Rect::new(0, 0, 20, 3);
    let wipe = Wipe::new(WipeFrom::Left, 4.0);
    let mut start = new.clone();
    wipe_between(&old, &mut start, area, wipe, 0.0, &palette);
    assert_eq!(glyph_row(&start, 1), "o".repeat(20));
    let mut end = new.clone();
    wipe_between(&old, &mut end, area, wipe, 1.0, &palette);
    assert_eq!(glyph_row(&end, 1), "n".repeat(20));
    let mut mid = new.clone();
    wipe_between(&old, &mut mid, area, wipe, 0.5, &palette);
    let row = glyph_row(&mid, 1);
    assert!(row.starts_with("nnnn") && row.ends_with("oooo"), "{row}");
    let blended = (0..20)
        .filter_map(|x| mid.get(x, 1))
        .filter(|cell| {
            let bg = cell.style().bg;
            bg != Color::Rgb(200, 40, 40) && bg != Color::Rgb(40, 40, 200)
        })
        .count();
    assert!(blended >= 2, "the soft edge blends colors: {blended}");
}

#[test]
fn crossfade_swaps_glyphs_halfway_and_blends_colors() {
    let palette = Palette::new(FG, BG);
    let old = screen('o', [255, 0, 0], 6, 1);
    let new = screen('n', [0, 0, 255], 6, 1);
    let area = Rect::new(0, 0, 6, 1);
    let mut early = new.clone();
    crossfade(&old, &mut early, area, 0.25, &palette);
    assert_eq!(glyph_row(&early, 0), "oooooo");
    let mut late = new.clone();
    crossfade(&old, &mut late, area, 0.75, &palette);
    assert_eq!(glyph_row(&late, 0), "nnnnnn");
    let bg = late.get(0, 0).map(|cell| cell.style().bg);
    assert!(
        !matches!(bg, Some(Color::Rgb(0, 0, 255) | Color::Rgb(255, 0, 0))),
        "colors are mid-blend: {bg:?}"
    );
}
