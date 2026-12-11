// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{ClusterTable, Color, Grid, Rect};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::RenderCx;

use crate::{Area, GradientBar, Ramp, Spark, fade_rect, wipe};

const GROUND: Color = Color::Rgb(5, 15, 14);

fn ramp() -> Ramp {
    Ramp::new(&[[0, 200, 100], [0, 100, 200], [60, 60, 60]])
}

fn draw(width: u16, height: u16, paint: impl FnOnce(&mut RenderCx<'_>)) -> (Grid, ClusterTable) {
    let theme = Theme::builtin(Variant::Dark);
    let mut grid = Grid::new(width, height);
    let mut clusters = ClusterTable::new();
    {
        let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme);
        paint(&mut cx);
    }
    (grid, clusters)
}

#[test]
fn ramp_hits_its_stops_and_blends_between_them() {
    let ramp = ramp();
    assert_eq!(ramp.at(0.0), [0, 200, 100]);
    assert_eq!(ramp.at(0.5), [0, 100, 200]);
    assert_eq!(ramp.at(1.0), [60, 60, 60]);
    let middle = ramp.at(0.25);
    assert!(middle[1] < 200 && middle[1] > 100);
}

#[test]
fn cycling_bounces_instead_of_seaming() {
    let ramp = ramp();
    let color = |[r, g, b]: [u8; 3]| lunatui_core::Color::Rgb(r, g, b);
    assert_eq!(crate::cycle(&ramp, 0.0, 1.0), color(ramp.at(1.0)));
    assert_eq!(crate::cycle(&ramp, 0.5, 1.0), color(ramp.at(0.5)));
    assert_eq!(crate::cycle(&ramp, 0.0, 2.0), color(ramp.at(0.0)));
}

#[test]
fn a_bar_colours_cells_by_gradient_and_dots_the_tail() {
    let ramp = ramp();
    let (grid, clusters) = draw(8, 1, |cx| {
        GradientBar::new(&ramp, 8.0, GROUND)
            .part(4.0, 0.0, 1.0)
            .render(Rect::new(0, 0, 8, 1), cx);
    });
    let left = grid.get(0, 0).map(|cell| cell.style().bg);
    let right = grid.get(3, 0).map(|cell| cell.style().bg);
    assert_ne!(left, right);
    assert_eq!(grid.row_display(0, &clusters), "    ····");
}

#[test]
fn a_spark_follows_the_series_and_a_flat_one_stays_low() {
    let ramp = ramp();
    let (grid, clusters) = draw(4, 1, |cx| {
        Spark::new(&ramp, &[0.0, 1.0, 2.0, 3.0], GROUND)
            .least_span(1.0)
            .render(Rect::new(0, 0, 4, 1), cx);
    });
    assert_eq!(grid.row_display(0, &clusters), "⣀⣤⣶⣿");
    let (grid, clusters) = draw(4, 1, |cx| {
        Spark::new(&ramp, &[5.0, 5.0, 5.0, 5.0], GROUND)
            .least_span(16.0)
            .render(Rect::new(0, 0, 4, 1), cx);
    });
    assert_eq!(grid.row_display(0, &clusters), "⣀⣀⣀⣀");
}

#[test]
fn an_area_rises_with_the_values_and_scrolling_moves_the_line() {
    let ramp = ramp();
    let values = [0.0, 0.0, 4.0, 4.0];
    let top_row = |scroll: f64| {
        let (grid, _) = draw(4, 4, |cx| {
            Area::new(&ramp, &values, (0.0, 4.0), GROUND)
                .scroll(scroll)
                .render(Rect::new(0, 0, 4, 4), cx);
        });
        (0..4)
            .map(|x| grid.get(x, 0).map(|cell| cell.style().bg != GROUND))
            .collect::<Vec<_>>()
    };
    let glyphs = |scroll: f64| {
        let (grid, clusters) = draw(4, 4, |cx| {
            Area::new(&ramp, &values, (0.0, 4.0), GROUND)
                .scroll(scroll)
                .render(Rect::new(0, 0, 4, 4), cx);
        });
        (0..4)
            .map(|row| grid.row_display(row, &clusters))
            .collect::<String>()
    };
    let before = top_row(0.0);
    assert_eq!(before.first(), Some(&Some(false)));
    assert_eq!(before.last(), Some(&Some(true)));
    assert_ne!(glyphs(0.0), glyphs(1.0));
}

#[test]
fn fading_and_wiping_move_cells_to_the_ground() {
    let ramp = ramp();
    let (mut grid, _) = draw(8, 1, |cx| {
        GradientBar::new(&ramp, 8.0, GROUND)
            .part(8.0, 0.0, 1.0)
            .render(Rect::new(0, 0, 8, 1), cx);
    });
    let full = grid.get(7, 0).map(|cell| cell.style().bg);
    wipe(&mut grid, Rect::new(0, 0, 8, 1), GROUND, 0.5);
    assert_eq!(grid.get(7, 0).map(|cell| cell.style().bg), Some(GROUND));
    assert_ne!(grid.get(0, 0).map(|cell| cell.style().bg), Some(GROUND));
    fade_rect(&mut grid, Rect::new(0, 0, 8, 1), GROUND, 1.0);
    assert_eq!(grid.get(0, 0).map(|cell| cell.style().bg), Some(GROUND));
    assert_ne!(full, Some(GROUND));
}
