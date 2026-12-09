// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use lunatui_core::{ClusterTable, Color, Grid, Rect, Style};
use lunatui_runtime::{
    AccessibilityRole as Role, ActError, Action, ActionKind, Agent, HitId, HitMap, Selector,
};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{NamedControl, RenderCx, StackedBar, Widget};

const GREEN: Color = Color::Rgb(0, 200, 120);
const BLUE: Color = Color::Rgb(0, 120, 200);
const GREY: Color = Color::Rgb(60, 60, 60);

fn render(bar: &StackedBar, width: u16, height: u16) -> (Grid, ClusterTable) {
    let theme = Theme::builtin(Variant::Dark);
    let mut grid = Grid::new(width, height);
    let mut clusters = ClusterTable::new();
    let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme);
    bar.render(Rect::new(0, 0, width, height), &mut cx);
    (grid, clusters)
}

fn style(grid: &Grid, x: u16, y: u16) -> Style {
    grid.get(x, y)
        .map(lunatui_core::Cell::style)
        .unwrap_or_default()
}

#[test]
fn a_part_that_ends_inside_a_cell_is_an_eighth_block_on_the_next_part() {
    let bar = StackedBar::new(10.0).part(2.25, GREEN).part(3.0, BLUE);
    let (grid, clusters) = render(&bar, 10, 1);
    assert_eq!(grid.row_display(0, &clusters), "  ▎  ▎····");
    assert_eq!(style(&grid, 0, 0).bg, GREEN);
    assert_eq!(style(&grid, 2, 0).fg, GREEN);
    assert_eq!(style(&grid, 2, 0).bg, BLUE);
    assert_eq!(style(&grid, 4, 0).bg, BLUE);
    assert_eq!(style(&grid, 5, 0).fg, BLUE);
}

#[test]
fn the_tail_is_dotted_or_blank_and_takes_the_empty_style() {
    let tail = Style::new().fg(GREY);
    let bar = StackedBar::new(4.0).part(1.0, GREEN).empty_style(tail);
    let (grid, clusters) = render(&bar, 4, 1);
    assert_eq!(grid.row_display(0, &clusters), " ···");
    assert_eq!(style(&grid, 3, 0).fg, GREY);
    let (grid, clusters) = render(&bar.dotted(false), 4, 1);
    assert_eq!(grid.row_display(0, &clusters), "    ");
}

#[test]
fn parts_past_the_total_are_cut_and_odd_amounts_count_as_zero() {
    let bar = StackedBar::new(4.0)
        .part(3.0, GREEN)
        .part(f64::NAN, GREY)
        .part(-1.0, GREY)
        .part(9.0, BLUE);
    let (grid, _) = render(&bar, 4, 1);
    assert_eq!(style(&grid, 2, 0).bg, GREEN);
    assert_eq!(style(&grid, 3, 0).bg, BLUE);
    assert_eq!(bar.percent(), 100);
}

#[test]
fn it_fills_every_row_and_draws_nothing_in_an_empty_area() {
    let bar = StackedBar::new(2.0).part(1.0, GREEN);
    let (grid, _) = render(&bar, 4, 3);
    for y in 0..3 {
        assert_eq!(style(&grid, 0, y).bg, GREEN, "row {y}");
    }
    let (grid, clusters) = render(&bar, 0, 1);
    assert_eq!(grid.row_display(0, &clusters), "");
}

#[test]
fn a_total_of_zero_draws_only_the_tail_and_reads_zero_percent() {
    let bar = StackedBar::new(0.0).part(5.0, GREEN);
    let (grid, clusters) = render(&bar, 3, 1);
    assert_eq!(grid.row_display(0, &clusters), "···");
    assert_eq!(bar.percent(), 0);
}

#[test]
fn the_control_range_reads_the_covered_percent() {
    let bar = StackedBar::new(8.0).part(1.0, GREEN).part(1.0, BLUE);
    assert_eq!(bar.percent(), 25);
    let range = bar.control_range();
    assert_eq!(range, Some(lunatui_runtime::ControlRange::new(0, 100, 25)));
}

#[test]
fn an_agent_reads_the_covered_share_and_has_no_action_to_take()
-> Result<(), Box<dyn std::error::Error>> {
    let theme = Theme::builtin(Variant::Dark);
    let mut grid = Grid::new(20, 1);
    let mut clusters = ClusterTable::new();
    let mut hits = HitMap::new();
    let bar = StackedBar::new(8.0).part(2.0, GREEN).part(2.0, BLUE);
    {
        let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme).hit_map(&mut hits);
        NamedControl::new(HitId(1), Role::Meter, &bar)
            .name("Memory")
            .render(Rect::new(0, 0, 20, 1), &mut cx);
    }
    let snapshot = Agent::snapshot(&hits, None);
    let control = snapshot
        .find(Selector::new(Role::Meter, "Memory"))?
        .ok_or("the bar is a control")?;
    let range = control.range.ok_or("the bar has a reading")?;
    assert_eq!((range.min, range.max, range.now), (0, 100, 50));
    let mut agent = Agent::new();
    assert!(matches!(
        agent.act(
            &hits,
            Selector::new(Role::Meter, "Memory"),
            Action::Scroll(1)
        ),
        Err(ActError::Unsupported(ActionKind::Scroll))
    ));
    Ok(())
}

#[test]
fn parts_that_overflow_to_infinity_still_read_a_full_bar() {
    let bar = StackedBar::new(1.0)
        .part(f64::MAX, GREEN)
        .part(f64::MAX, GREY);
    assert_eq!(bar.percent(), 100);
    let (grid, _) = render(&bar, 4, 1);
    assert_eq!(style(&grid, 3, 0).bg, GREEN);
}
