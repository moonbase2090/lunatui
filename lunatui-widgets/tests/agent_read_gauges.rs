// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use std::time::Duration;

use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_runtime::{
    AccessibilityRole as Role, ActError, Action, Agent, HitId, HitMap, Selector,
};
use lunatui_term::{Event, KeyCode};
use lunatui_test::{Component, Harness};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{BigText, LineGauge, NamedControl, ProgressBar, RenderCx, Widget};

struct App {
    quarters: u8,
    clock: String,
    hits: HitMap,
}

impl Component for App {
    fn update(&mut self, event: &Event) {
        if let Event::Key(key) = event
            && key.code == KeyCode::Char('+')
        {
            self.quarters = (self.quarters + 1).min(4);
            self.clock = format!("12:0{}", self.quarters);
        }
    }

    fn tick(&mut self, _: Duration) {}

    fn render(&mut self, grid: &mut Grid, area: Rect, clusters: &mut ClusterTable) {
        let theme = Theme::builtin(Variant::Dark);
        let ratio = f64::from(self.quarters) / 4.0;
        let line = LineGauge::new(f32::from(self.quarters) / 4.0);
        let bar = ProgressBar::new()
            .ratio(ratio)
            .label("Disk")
            .show_percent(true);
        let big = BigText::new(&self.clock);
        self.hits = HitMap::new();
        let mut cx = RenderCx::new(grid, clusters, &theme).hit_map(&mut self.hits);
        NamedControl::new(HitId(1), Role::Meter, &line)
            .name("Upload")
            .render(Rect::new(0, 0, 20, 1), &mut cx);
        NamedControl::new(HitId(2), Role::Meter, &bar).render(Rect::new(0, 2, 30, 1), &mut cx);
        NamedControl::new(HitId(3), Role::Text, &big)
            .name("Clock")
            .render(Rect::new(0, 4, area.width, 5), &mut cx);
    }
}

type Test = Result<(), Box<dyn std::error::Error>>;

fn app() -> Harness<App> {
    let app = App {
        quarters: 0,
        clock: "12:00".to_owned(),
        hits: HitMap::new(),
    };
    Harness::mount(app, 40, 10)
}

fn reading(harness: &Harness<App>, role: Role, name: &str) -> Option<(i64, i64, i64)> {
    let snapshot = Agent::snapshot(&harness.component().hits, None);
    let range = snapshot.find(Selector::new(role, name)).ok()??.range?;
    Some((range.min, range.max, range.now))
}

fn filled_cells(harness: &Harness<App>) -> usize {
    harness.rows()[0].matches('━').count()
}

fn shown_percent(harness: &Harness<App>) -> Option<i64> {
    let row = harness.rows().get(2)?.clone();
    row.split_whitespace()
        .last()?
        .trim_end_matches('%')
        .parse()
        .ok()
}

#[test]
fn an_agent_reads_the_same_reading_a_person_sees_as_the_gauges_fill() -> Test {
    let mut harness = app();
    for step in 0..=4_i64 {
        let percent = step * 25;
        assert_eq!(
            reading(&harness, Role::Meter, "Upload"),
            Some((0, 100, percent))
        );
        assert_eq!(
            reading(&harness, Role::Meter, "Disk"),
            Some((0, 100, percent)),
            "the bar is named by its label"
        );
        assert_eq!(shown_percent(&harness), Some(percent));
        assert_eq!(
            i64::try_from(filled_cells(&harness))? * 100 / 20,
            percent,
            "the cells a person sees fill to the reading the agent gets"
        );
        harness.key("+");
    }
    Ok(())
}

#[test]
fn a_progress_bar_reading_follows_the_percent_it_prints_and_none_when_it_sweeps() -> Test {
    let mut harness = app();
    harness.key("+").key("+");
    let snapshot = Agent::snapshot(&harness.component().hits, None);
    let bar = snapshot
        .controls()
        .iter()
        .find(|control| control.id == HitId(2))
        .ok_or("the bar is registered")?;
    assert_eq!(bar.name, "Disk");
    assert_eq!(bar.range.map(|range| range.now), Some(50));
    assert_eq!(shown_percent(&harness), Some(50));
    let sweeping = ProgressBar::new().indeterminate(3);
    assert!(sweeping.control_range().is_none());
    Ok(())
}

#[test]
fn an_agent_reads_the_text_big_text_draws_and_has_no_action_to_take() -> Test {
    let mut harness = app();
    harness.key("+");
    let snapshot = Agent::snapshot(&harness.component().hits, None);
    let clock = snapshot
        .find(Selector::new(Role::Text, "Clock"))
        .ok()
        .flatten()
        .ok_or("the clock is registered")?;
    assert_eq!(clock.value.as_deref(), Some("12:01"));
    let gauge = snapshot
        .find(Selector::new(Role::Meter, "Upload"))
        .ok()
        .flatten()
        .ok_or("the gauge is registered")?;
    assert!(gauge.actions.is_empty() && clock.actions.is_empty());
    let mut agent = Agent::new();
    let refused = agent.act(
        &harness.component().hits,
        Selector::new(Role::Meter, "Upload"),
        Action::Scroll(1),
    );
    assert!(
        matches!(refused, Err(ActError::Unsupported(..))),
        "{refused:?}"
    );
    let refused = agent.act(
        &harness.component().hits,
        Selector::new(Role::Meter, "Disk"),
        Action::Scroll(1),
    );
    assert!(
        matches!(refused, Err(ActError::Unsupported(..))),
        "a progress bar refuses it too: {refused:?}"
    );
    Ok(())
}

#[test]
fn a_line_gauge_and_a_progress_bar_round_every_ratio_to_the_same_percent() {
    let ratios = [
        0.0_f32, 0.004, 0.005, 0.006, 0.125, 0.33, 0.375, 0.5, 0.625, 0.875, 0.985, 0.99, 0.994,
        0.995, 0.999, 1.0,
    ];
    for ratio in ratios {
        let gauge = LineGauge::new(ratio).control_range().map(|range| range.now);
        let bar = ProgressBar::new()
            .ratio(f64::from(ratio))
            .control_range()
            .map(|range| range.now);
        assert_eq!(gauge, bar, "ratio {ratio}");
    }
    let now = |ratio: f32| LineGauge::new(ratio).control_range().map(|range| range.now);
    assert_eq!(now(0.99), Some(99));
    assert_eq!(now(0.984), Some(98));
    assert_eq!(now(0.125), Some(12));
    assert_eq!(
        now(0.025),
        Some(3),
        "a decimal half-way value rounds by its stored value"
    );
    let bar = ProgressBar::new()
        .ratio(0.025)
        .control_range()
        .map(|range| range.now);
    assert_eq!(bar, Some(3));
    let stored = ProgressBar::new()
        .ratio(0.045)
        .control_range()
        .map(|range| range.now);
    assert_eq!((now(0.045), stored), (Some(5), Some(4)), "f32 against f64");
}
