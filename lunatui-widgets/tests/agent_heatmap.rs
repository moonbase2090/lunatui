// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use std::time::Duration;

use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_runtime::{
    AccessibilityRole as Role, ActError, ActWith, Action, ActionKind, Agent, AgentControl, Change,
    HitId, HitMap, Outcome, Selector,
};
use lunatui_term::{Event, KeyCode, KeyEvent, MouseButton, MouseEvent, MouseKind};
use lunatui_test::{Component, Harness};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{
    Heatmap, HeatmapCell, HeatmapRow, NamedControl, RenderCx, Widget, WidgetState,
};

const AREA: Rect = Rect::new(0, 0, 20, 5);
const COLUMNS: [&str; 4] = ["00", "06", "12", "18"];
const MON: [Option<u64>; 4] = [Some(0), None, Some(100), Some(40)];
const TUE: [Option<u64>; 3] = [Some(20), Some(60), Some(80)];
const WED: [Option<u64>; 4] = [None, Some(10), Some(30), Some(90)];

struct App {
    selected: Option<HeatmapCell>,
    disabled: bool,
    outcomes: Vec<Outcome>,
    changes: Vec<Change<Outcome>>,
    agent: Agent,
    hits: HitMap,
}

fn rows() -> [HeatmapRow<'static>; 3] {
    [
        HeatmapRow::new("Mon", &MON),
        HeatmapRow::new("Tue", &TUE),
        HeatmapRow::new("Wed", &WED),
    ]
}

impl App {
    fn map<'a>(&self, rows: &'a [HeatmapRow<'a>]) -> Heatmap<'a> {
        let state = if self.disabled {
            WidgetState::Disabled
        } else {
            WidgetState::Focused
        };
        Heatmap::new(rows)
            .column_labels(&COLUMNS)
            .selected(self.selected)
            .state(state)
    }
}

impl Component for App {
    fn update(&mut self, event: &Event) {
        let rows = rows();
        let map = self.map(&rows);
        let mut selected = self.selected;
        let outcome = match event {
            Event::Key(key) => map.step(&mut selected, key),
            Event::Mouse(MouseEvent {
                kind: MouseKind::Down(MouseButton::Left),
                column,
                row,
                ..
            }) => map
                .cell_at(AREA, *column, *row)
                .map_or(Outcome::Ignored, |cell| map.select(&mut selected, cell)),
            _ => return,
        };
        self.selected = selected;
        self.outcomes.push(outcome);
    }

    fn tick(&mut self, _: Duration) {
        while let Some(request) = self.agent.take() {
            let rows = rows();
            let map = self.map(&rows);
            let mut selected = self.selected;
            let context = request.context();
            let change = request.apply(
                &mut ActWith(|action: &Action| map.act(&mut selected, action)),
                context,
            );
            self.selected = selected;
            self.changes.push(change);
        }
    }

    fn render(&mut self, grid: &mut Grid, _: Rect, clusters: &mut ClusterTable) {
        let theme = Theme::builtin(Variant::Dark);
        let rows = rows();
        let map = self.map(&rows);
        self.hits = HitMap::new();
        let mut cx = RenderCx::new(grid, clusters, &theme).hit_map(&mut self.hits);
        NamedControl::new(HitId(1), Role::Heatmap, &map)
            .name("Load")
            .render(AREA, &mut cx);
    }
}

type Test = Result<(), Box<dyn std::error::Error>>;

fn mount(selected: Option<HeatmapCell>) -> Harness<App> {
    Harness::mount(
        App {
            selected,
            disabled: false,
            outcomes: Vec::new(),
            changes: Vec::new(),
            agent: Agent::new(),
            hits: HitMap::new(),
        },
        AREA.width,
        AREA.height,
    )
}

const fn at(row: usize, column: usize) -> HeatmapCell {
    HeatmapCell { row, column }
}

fn control(harness: &Harness<App>) -> Result<AgentControl, String> {
    Agent::snapshot(&harness.component().hits, None)
        .find(Selector::new(Role::Heatmap, "Load"))
        .map_err(|error| error.to_string())?
        .cloned()
        .ok_or_else(|| "no Load heatmap in the snapshot".to_owned())
}

fn pick(harness: &mut Harness<App>, text: &str) -> Result<Option<Outcome>, ActError> {
    let app = harness.component_mut();
    app.agent.act(
        &app.hits,
        Selector::new(Role::Heatmap, "Load"),
        Action::SetValue(text.to_owned()),
    )?;
    harness.advance(Duration::ZERO);
    Ok(harness
        .component()
        .changes
        .last()
        .and_then(|change| change.value().copied()))
}

fn mark(harness: &Harness<App>, row: u16, column: u16) -> Option<char> {
    harness
        .rows()
        .get(usize::from(1 + row))?
        .chars()
        .nth(usize::from(4 + 2 * column))
}

#[test]
fn keys_a_click_and_an_agent_select_the_same_cell_and_draw_the_same_frame() -> Test {
    let mut keys = mount(None);
    keys.keys("Down Down Right Right");
    let mut click = mount(None);
    click.click(8, 2);
    let mut agent = mount(None);
    assert_eq!(pick(&mut agent, "1,2")?, Some(Outcome::Changed));

    for harness in [&keys, &click, &agent] {
        assert_eq!(harness.component().selected, Some(at(1, 2)));
        assert_eq!(mark(harness, 1, 2), Some('◆'));
    }
    assert_eq!(keys.styled(), agent.styled());
    assert_eq!(click.styled(), agent.styled());
    assert_eq!(keys.component().outcomes, vec![Outcome::Changed; 4]);
    assert_eq!(click.component().outcomes, vec![Outcome::Changed]);

    let read = control(&agent)?;
    assert_eq!(read.value, control(&keys)?.value);
    assert_eq!(
        read.actions,
        vec![
            ActionKind::Focus,
            ActionKind::SetValue,
            ActionKind::SetChartRenderMode
        ]
    );
    Ok(())
}

#[test]
fn an_agent_reads_the_selected_cell_its_reading_the_scale_and_every_row() -> Test {
    let mut harness = mount(None);
    let read = control(&harness)?;
    assert_eq!(
        read.value.as_deref(),
        Some(
            "selected: none\nscale: 0..100\ncolumns: 00, 06, 12, 18\nrow 0 Mon: 0, -, 100, 40\n\
             row 1 Tue: 20, 60, 80, -\nrow 2 Wed: -, 10, 30, 90"
        )
    );
    assert_eq!(read.range, None);

    harness.keys("Down Down Right Right");
    let read = control(&harness)?;
    assert_eq!(
        read.value.as_deref().and_then(|text| text.lines().next()),
        Some("selected: 1,2")
    );
    assert_eq!(
        read.value.as_deref().and_then(|text| text.lines().nth(1)),
        Some("reading: 80")
    );
    let range = read.range.ok_or("a selected reading has a range")?;
    assert_eq!((range.min, range.max, range.now), (0, 100, 80));
    Ok(())
}

#[test]
fn a_missing_cell_of_a_short_row_is_selected_the_same_way_and_reads_as_missing() -> Test {
    let mut agent = mount(None);
    assert_eq!(pick(&mut agent, " 1 , 3 ")?, Some(Outcome::Changed));
    let mut keys = mount(None);
    keys.keys("Down Down End");
    let mut click = mount(None);
    click.click(10, 2);
    for harness in [&agent, &keys, &click] {
        assert_eq!(harness.component().selected, Some(at(1, 3)));
        assert_eq!(mark(harness, 1, 3), Some('◆'));
        let read = control(harness)?;
        assert_eq!(
            read.value
                .as_deref()
                .map(|text| text.lines().take(2).collect::<Vec<_>>()),
            Some(vec!["selected: 1,3", "reading: -"])
        );
        assert_eq!(read.range, None);
    }
    assert_eq!(keys.styled(), agent.styled());
    assert_eq!(click.styled(), agent.styled());
    Ok(())
}

#[test]
fn what_keys_cannot_reach_an_agent_cannot_select_either() -> Test {
    let mut harness = mount(Some(at(1, 2)));
    let before = harness.styled();
    for text in ["3,0", "0,4", "1", "a,2", "1,2,3", "-1,0", ""] {
        assert_eq!(
            pick(&mut harness, text)?,
            Some(Outcome::Ignored),
            "{text:?}"
        );
        assert_eq!(harness.component().selected, Some(at(1, 2)), "{text:?}");
        assert_eq!(harness.styled(), before, "{text:?}");
    }
    assert_eq!(pick(&mut harness, "1,2")?, Some(Outcome::Handled));

    let mut edge = mount(Some(at(2, 3)));
    edge.keys("Down Right");
    assert_eq!(edge.component().selected, Some(at(2, 3)));
    assert_eq!(
        edge.component().outcomes,
        vec![Outcome::Handled, Outcome::Handled]
    );
    edge.key("Tab");
    edge.inject(&Event::Key(KeyEvent::press(KeyCode::Char('x'))));
    edge.key("S-Up");
    assert_eq!(edge.component().selected, Some(at(2, 3)));
    assert_eq!(
        edge.component().outcomes[2..],
        [Outcome::Ignored, Outcome::Ignored, Outcome::Ignored]
    );
    edge.click(1, 2);
    edge.click(4, 0);
    assert_eq!(edge.component().selected, Some(at(2, 3)));
    Ok(())
}

#[test]
fn home_end_page_up_and_page_down_match_the_cells_an_agent_names() -> Test {
    for (keys, text) in [
        ("Down Down Right End", "1,3"),
        ("Down Down Right Home", "1,0"),
        ("Down Right PageDown", "2,1"),
        ("Down Down Right PageUp", "0,1"),
        ("PageDown", "0,0"),
        ("Left Up", "0,0"),
    ] {
        let mut by_keys = mount(None);
        by_keys.keys(keys);
        let mut by_agent = mount(None);
        pick(&mut by_agent, text)?;
        assert_eq!(
            by_keys.component().selected,
            by_agent.component().selected,
            "{keys}"
        );
        assert_eq!(by_keys.styled(), by_agent.styled(), "{keys}");
        let (row, column) = text.split_once(',').ok_or("row,column")?;
        assert_eq!(
            by_keys.component().selected,
            Some(at(row.parse()?, column.parse()?)),
            "{keys}"
        );
    }
    Ok(())
}

#[test]
fn a_disabled_map_refuses_the_agent_and_the_keys_and_reads_as_unselected() -> Test {
    let mut harness = mount(Some(at(0, 0)));
    harness.component_mut().disabled = true;
    harness.advance(Duration::ZERO);
    assert!(matches!(pick(&mut harness, "1,1"), Err(ActError::Disabled)));
    harness.keys("Down Right");
    harness.click(8, 2);
    assert_eq!(harness.component().selected, Some(at(0, 0)));
    assert_eq!(
        harness.component().outcomes,
        vec![Outcome::Ignored, Outcome::Ignored, Outcome::Ignored]
    );
    let read = control(&harness)?;
    assert_eq!(
        read.value.as_deref().and_then(|text| text.lines().next()),
        Some("selected: none")
    );
    assert_eq!(read.actions, Vec::<ActionKind>::new());
    Ok(())
}
