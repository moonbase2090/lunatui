// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use std::time::Duration;

use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_runtime::{
    AccessibilityRole as Role, ActError, Action, ActionKind, Agent, AgentControl, HitId, HitMap,
    Selector,
};
use lunatui_term::{Event, KeyCode};
use lunatui_test::{Component, Harness};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{
    Axis, Bar, BarChart, BarGroup, Baseline, Chart, Dataset, GraphType, NamedControl, PieChart,
    PieSlice, RenderCx, Sparkline, Widget, WidgetState,
};

struct App {
    samples: Vec<Option<u64>>,
    disabled: bool,
    hits: HitMap,
}

impl Component for App {
    fn update(&mut self, event: &Event) {
        if let Event::Key(key) = event {
            match key.code {
                KeyCode::Char('+') => self.samples.push(Some(8)),
                KeyCode::Char('d') => self.disabled = true,
                _ => {}
            }
        }
    }

    fn tick(&mut self, _: Duration) {}

    fn render(&mut self, grid: &mut Grid, _: Rect, clusters: &mut ClusterTable) {
        let theme = Theme::builtin(Variant::Dark);
        let state = if self.disabled {
            WidgetState::Disabled
        } else {
            WidgetState::Normal
        };
        let spark = Sparkline::new(&self.samples).pixels(false).state(state);
        let floor = Sparkline::new(&[2_u64, 4, 6][..])
            .baseline(Baseline::Minimum)
            .max(10)
            .pixels(false);
        let cpu = [(0.0, 1.5), (1.0, 2.0), (2.0, f64::NAN)];
        let disk = [(0.5, 40.0)];
        let datasets = [
            Dataset::new(&cpu).name("cpu").graph_type(GraphType::Line),
            Dataset::new(&disk),
        ];
        let line = Chart::new(&datasets)
            .x_axis(Axis::new().bounds([0.0, 2.0]).title("Time"))
            .y_axis(Axis::new().bounds([-1.0, 100.0]))
            .state(state)
            .pixels(false);
        let bars = [Bar::new(3).label("api"), Bar::new(12)];
        let bar = BarChart::from_bars(&bars).pixels(false);
        let q1 = [Bar::new(5).label("eu"), Bar::new(7).label("us")];
        let q2 = [Bar::new(1)];
        let groups = [BarGroup::new(&q1).label("Q1"), BarGroup::new(&q2)];
        let grouped = BarChart::from_groups(&groups).max(20).pixels(false);
        let pie = PieChart::new([
            PieSlice::new("Rust", 6.0),
            PieSlice::new("C", 3.0),
            PieSlice::new("Go", 1.0),
        ])
        .highlight(Some(1));
        self.hits = HitMap::new();
        let mut cx = RenderCx::new(grid, clusters, &theme).hit_map(&mut self.hits);
        NamedControl::new(HitId(1), Role::Chart, &spark)
            .name("Requests")
            .render(Rect::new(0, 0, 10, 1), &mut cx);
        NamedControl::new(HitId(2), Role::Chart, &floor)
            .name("Floor")
            .render(Rect::new(12, 0, 3, 1), &mut cx);
        NamedControl::new(HitId(3), Role::Chart, &line)
            .name("Load")
            .render(Rect::new(0, 2, 30, 8), &mut cx);
        NamedControl::new(HitId(4), Role::Chart, &bar)
            .name("Calls")
            .render(Rect::new(0, 11, 10, 4), &mut cx);
        NamedControl::new(HitId(5), Role::Chart, &grouped)
            .name("Regions")
            .render(Rect::new(12, 11, 18, 4), &mut cx);
        NamedControl::new(HitId(6), Role::Chart, &pie)
            .name("Languages")
            .render(Rect::new(0, 16, 30, 6), &mut cx);
    }
}

type Test = Result<(), Box<dyn std::error::Error>>;

fn mount() -> Harness<App> {
    Harness::mount(
        App {
            samples: vec![Some(0), Some(4), None, Some(8)],
            disabled: false,
            hits: HitMap::new(),
        },
        32,
        22,
    )
}

fn chart(harness: &Harness<App>, name: &str) -> Result<AgentControl, String> {
    Agent::snapshot(&harness.component().hits, None)
        .find(Selector::new(Role::Chart, name))
        .map_err(|error| error.to_string())?
        .cloned()
        .ok_or_else(|| format!("no {name} chart"))
}

fn value(harness: &Harness<App>, name: &str) -> Result<String, String> {
    chart(harness, name)?
        .value
        .ok_or_else(|| format!("{name} has no value"))
}

#[test]
fn an_agent_reads_a_sparkline_s_samples_and_the_scale_its_bars_are_drawn_on() -> Test {
    let mut harness = mount();
    assert!(
        harness.rows()[0].starts_with(" ▄ █ "),
        "{:?}",
        harness.rows()[0]
    );
    assert_eq!(
        value(&harness, "Requests")?,
        "values: 0, 4, -, 8\nscale: 0..8"
    );
    let range = chart(&harness, "Requests")?.range.ok_or("a range")?;
    assert_eq!((range.min, range.max, range.now), (0, 8, 8));

    harness.key("+");
    assert!(
        harness.rows()[0].starts_with(" ▄ ██"),
        "{:?}",
        harness.rows()[0]
    );
    assert_eq!(
        value(&harness, "Requests")?,
        "values: 0, 4, -, 8, 8\nscale: 0..8"
    );

    assert_eq!(value(&harness, "Floor")?, "values: 2, 4, 6\nscale: 2..10");
    let range = chart(&harness, "Floor")?.range.ok_or("a range")?;
    assert_eq!((range.min, range.max, range.now), (2, 10, 6));
    let floor: String = harness.rows()[0].chars().skip(12).collect();
    assert_eq!(floor, " ▂▄", "2, 4 and 6 drawn from 2 up to 10");
    Ok(())
}

#[test]
fn an_agent_reads_each_dataset_of_a_chart_and_both_axes() -> Test {
    let harness = mount();
    assert_eq!(
        value(&harness, "Load")?,
        "x: 0..2 Time\ny: -1..100\nline 0 cpu: (0, 1.5), (1, 2), (2, -)\nscatter 1: (0.5, 40)"
    );
    assert_eq!(chart(&harness, "Load")?.range, None);
    Ok(())
}

#[test]
fn an_agent_reads_bars_groups_and_the_scale_of_a_bar_chart() -> Test {
    let harness = mount();
    assert_eq!(value(&harness, "Calls")?, "scale: 0..12\nbars: api = 3, 12");
    assert_eq!(
        value(&harness, "Regions")?,
        "scale: 0..20\ngroup 0 Q1: eu = 5, us = 7\ngroup 1: 1"
    );
    Ok(())
}

#[test]
fn an_agent_reads_a_pie_s_slices_their_shares_and_the_highlight() -> Test {
    let harness = mount();
    assert_eq!(
        value(&harness, "Languages")?,
        "total: 10\nhighlight: C\nslice 0 Rust: 6 (60%)\nslice 1 C: 3 (30%)\nslice 2 Go: 1 (10%)"
    );
    Ok(())
}

#[test]
fn a_chart_takes_only_a_render_mode_and_a_disabled_one_says_so() -> Test {
    let mut harness = mount();
    let read = chart(&harness, "Requests")?;
    assert_eq!(read.actions, vec![ActionKind::SetChartRenderMode]);
    let mut agent = Agent::new();
    assert!(matches!(
        agent.act(
            &harness.component().hits,
            Selector::new(Role::Chart, "Requests"),
            Action::SetValue("1".to_owned())
        ),
        Err(ActError::Unsupported(ActionKind::SetValue))
    ));
    harness.key("d");
    for name in ["Requests", "Load"] {
        let read = chart(&harness, name)?;
        assert!(
            read.states
                .contains(&lunatui_runtime::ControlState::Disabled),
            "{name}"
        );
    }
    assert_eq!(
        value(&harness, "Requests")?,
        "values: 0, 4, -, 8\nscale: 0..8",
        "a disabled chart still reads its data"
    );
    Ok(())
}

#[cfg(feature = "pixel-pie-chart")]
#[test]
fn a_pixel_pie_reads_the_same_as_the_pie_it_draws() -> Test {
    use lunatui_image::ImageId;
    use lunatui_widgets::PixelPieChart;

    let theme = Theme::builtin(Variant::Dark);
    let mut grid = Grid::new(30, 6);
    let mut clusters = ClusterTable::new();
    let mut hits = HitMap::new();
    let pie = PieChart::new([PieSlice::new("Rust", 6.0), PieSlice::new("C", 3.0)])
        .state(WidgetState::Disabled);
    let pixel = PixelPieChart::new(ImageId::new(7).ok_or("nonzero ID")?, pie);
    let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme).hit_map(&mut hits);
    NamedControl::new(HitId(1), Role::Chart, &pixel)
        .name("Languages")
        .render(Rect::new(0, 0, 30, 6), &mut cx);
    let snapshot = Agent::snapshot(&hits, None);
    let read = snapshot
        .find(Selector::new(Role::Chart, "Languages"))?
        .ok_or("no Languages chart")?;
    assert_eq!(
        read.value.as_deref(),
        Some("total: 9\nslice 0 Rust: 6 (67%)\nslice 1 C: 3 (33%)")
    );
    assert!(
        read.states
            .contains(&lunatui_runtime::ControlState::Disabled)
    );
    Ok(())
}

#[test]
fn one_chart_control_carries_the_data_and_the_render_mode_an_agent_switches() -> Test {
    use lunatui_runtime::{ChartRenderMode as Mode, ControlMetadata, Outcome};

    let theme = Theme::builtin(Variant::Dark);
    let samples = [3_u64, 5, 9];
    let mut requested = Mode::PlainEighths;
    let draw = |requested: Mode, hits: &mut HitMap| {
        let mut grid = Grid::new(3, 1);
        let mut clusters = ClusterTable::new();
        let chart = Sparkline::new(&samples[..])
            .pixels(false)
            .chart_render_mode(requested);
        let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme).hit_map(hits);
        let area = Rect::new(0, 0, 3, 1);
        let state = chart.render_chart(area, &mut cx);
        cx.register_control(Some(HitId(1)), area, 0, || {
            let metadata = ControlMetadata::new("Latency", Role::Chart).chart_render_mode(state);
            let metadata = match chart.control_range() {
                Some(range) => metadata.range(range),
                None => metadata,
            };
            match chart.control_value() {
                Some(value) => metadata.value(value),
                None => metadata,
            }
        });
    };
    let mut hits = HitMap::new();
    draw(requested, &mut hits);
    let read = Agent::snapshot(&hits, None)
        .find(Selector::new(Role::Chart, "Latency"))?
        .cloned()
        .ok_or("no Latency chart")?;
    assert_eq!(read.value.as_deref(), Some("values: 3, 5, 9\nscale: 0..9"));
    assert_eq!(read.actions, vec![ActionKind::SetChartRenderMode]);
    assert_eq!(
        read.chart_render_mode
            .map(lunatui_runtime::ChartRenderState::requested),
        Some(Mode::PlainEighths)
    );

    let mut agent = Agent::new();
    agent.act(
        &hits,
        Selector::new(Role::Chart, "Latency"),
        Action::SetChartRenderMode(Mode::Braille),
    )?;
    let request = agent.take().ok_or("a queued request")?;
    assert_eq!(
        request
            .apply(&mut requested, request.context())
            .into_value(),
        Some(Outcome::Changed)
    );
    hits.clear();
    draw(requested, &mut hits);
    let read = Agent::snapshot(&hits, None)
        .find(Selector::new(Role::Chart, "Latency"))?
        .cloned()
        .ok_or("no Latency chart")?;
    assert_eq!(
        read.chart_render_mode
            .map(lunatui_runtime::ChartRenderState::requested),
        Some(Mode::Braille)
    );
    assert_eq!(read.value.as_deref(), Some("values: 3, 5, 9\nscale: 0..9"));
    Ok(())
}

#[test]
fn a_named_chart_carries_its_render_mode_without_a_second_registration() -> Test {
    use lunatui_runtime::{ChartRenderMode as Mode, ChartRenderState, Outcome};
    use lunatui_widgets::Paragraph;

    let theme = Theme::builtin(Variant::Dark);
    let samples = [3_u64, 5, 9];
    let mut requested = Mode::PlainEighths;
    let draw = |requested: Mode, hits: &mut HitMap| {
        let mut grid = Grid::new(10, 3);
        let mut clusters = ClusterTable::new();
        let chart = Sparkline::new(&samples[..])
            .pixels(false)
            .chart_render_mode(requested);
        let label = Paragraph::new("p95");
        let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme).hit_map(hits);
        NamedControl::new(HitId(1), Role::Chart, &chart)
            .name("Latency")
            .render(Rect::new(0, 0, 3, 1), &mut cx);
        NamedControl::new(HitId(2), Role::Text, &label)
            .name("Label")
            .render(Rect::new(0, 2, 10, 1), &mut cx);
        grid.row_display(0, &clusters).trim_end().to_owned()
    };
    let mut hits = HitMap::new();
    assert_eq!(draw(requested, &mut hits), "▂▄█");
    let snapshot = Agent::snapshot(&hits, None);
    let read = snapshot
        .find(Selector::new(Role::Chart, "Latency"))?
        .ok_or("no Latency chart")?;
    assert_eq!(read.value.as_deref(), Some("values: 3, 5, 9\nscale: 0..9"));
    assert_eq!(read.area, Rect::new(0, 0, 3, 1));
    assert_eq!(read.actions, vec![ActionKind::SetChartRenderMode]);
    assert_eq!(
        read.chart_render_mode.map(ChartRenderState::requested),
        Some(Mode::PlainEighths)
    );
    let label = snapshot
        .find(Selector::new(Role::Text, "Label"))?
        .ok_or("no Label")?;
    assert_eq!(label.chart_render_mode, None);

    let mut agent = Agent::new();
    agent.act(
        &hits,
        Selector::new(Role::Chart, "Latency"),
        Action::SetChartRenderMode(Mode::Braille),
    )?;
    let request = agent.take().ok_or("a queued request")?;
    assert_eq!(request.id, HitId(1));
    assert_eq!(
        request
            .apply(&mut requested, request.context())
            .into_value(),
        Some(Outcome::Changed)
    );
    hits.clear();
    assert_eq!(
        draw(requested, &mut hits),
        "▂▄█",
        "a cell sparkline cannot draw Braille, so it keeps its own eighths"
    );
    let read = Agent::snapshot(&hits, None)
        .find(Selector::new(Role::Chart, "Latency"))?
        .cloned()
        .ok_or("no Latency chart")?;
    let state = read.chart_render_mode.ok_or("no render mode")?;
    assert_eq!(
        (state.requested(), state.effective()),
        (Mode::Braille, None)
    );
    assert!(!state.supported().any(|mode| mode == Mode::Braille));
    assert_eq!(read.value.as_deref(), Some("values: 3, 5, 9\nscale: 0..9"));
    Ok(())
}
