// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use std::time::Duration;

use lunatui_core::{ClusterTable, Grid, Rect, Style};
use lunatui_layout::Constraint;
use lunatui_runtime::{
    AccessibilityRole as Role, ActError, Action, ActionKind, Agent, ControlRange, ControlState,
    HitId, HitMap, Outcome, ScrollPosition, Selector, Snapshot,
};
use lunatui_term::{Event, KeyCode};
use lunatui_test::{Component, Harness};
use lunatui_text::source::VecSource;
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{ItemControls, RenderCx, Table, TableControls, TableState, Widget};

const TABLE: u32 = 50;
const FIRST: u32 = 200;
const HEADERS: u32 = 100;
const NAMES: [&str; 3] = ["Service", "p95", "Region"];
const ROWS: usize = 12;
const SHOWN: u16 = 5;

struct App {
    source: VecSource,
    state: TableState,
    report: bool,
    agent: Agent,
    hits: HitMap,
}

impl App {
    fn new(report: bool) -> Self {
        let rows = (0..ROWS)
            .map(|row| {
                vec![
                    format!("Row {row:02}"),
                    format!("{}", (row * 37) % 101),
                    ["eu", "us", "ap"][row % 3].to_owned(),
                ]
            })
            .collect();
        Self {
            source: VecSource::from_rows(rows),
            state: TableState::new(),
            report,
            agent: Agent::new(),
            hits: HitMap::new(),
        }
    }
}

impl Component for App {
    fn update(&mut self, event: &Event) {
        let Event::Key(key) = event else {
            return;
        };
        let extend = key.modifiers.is_shift();
        match key.code {
            KeyCode::Down => self.state.down(1, extend),
            KeyCode::Up => self.state.up(1, extend),
            KeyCode::PageDown => self.state.page_down(extend),
            KeyCode::PageUp => self.state.page_up(extend),
            KeyCode::Char('a') if key.modifiers.is_control() => self.state.select_all(),
            KeyCode::Esc => self.state.clear_selection(),
            _ => {}
        }
    }

    fn tick(&mut self, _: Duration) {
        while let Some(request) = self.agent.take() {
            if request.id.0 == TABLE {
                self.state.act_viewport(&request.action);
                continue;
            }
            if request.id.0 >= FIRST {
                let at = usize::try_from(request.id.0 - FIRST).unwrap_or(usize::MAX);
                self.state.act(at, &request.action);
            } else {
                let at = usize::try_from(request.id.0 - HEADERS).unwrap_or(usize::MAX);
                self.state
                    .act_header(&self.source, at, NAMES.len(), &request.action);
            }
        }
    }

    fn render(&mut self, grid: &mut Grid, area: Rect, clusters: &mut ClusterTable) {
        let theme = Theme::builtin(Variant::Dark);
        self.state.fit(ROWS, usize::from(SHOWN));
        self.hits = HitMap::new();
        let mut cx = RenderCx::new(grid, clusters, &theme).hit_map(&mut self.hits);
        let table = Table::new(
            self.state.view(&self.source),
            vec![Constraint::Length(10); 3],
        )
        .header(NAMES.map(|name| (name, Style::new())))
        .state(&self.state);
        let table = if self.report {
            table.controls(TableControls::new(
                HitId(TABLE),
                "Services",
                ItemControls::new(HitId(FIRST)),
                ItemControls::new(HitId(HEADERS)),
            ))
        } else {
            table
        };
        table.render(Rect::new(0, 0, area.width, SHOWN + 1), &mut cx);
    }
}

type Test = Result<(), Box<dyn std::error::Error>>;

fn mount(report: bool) -> Harness<App> {
    Harness::mount(App::new(report), 40, 8)
}

fn act(harness: &mut Harness<App>, role: Role, name: &str, action: Action) -> Result<(), ActError> {
    let app = harness.component_mut();
    app.agent
        .act(&app.hits, Selector::new(role, name), action)?;
    harness.advance(Duration::ZERO);
    Ok(())
}

fn row(harness: &mut Harness<App>, name: &str, action: Action) -> Result<(), ActError> {
    act(harness, Role::ListItem, name, action)
}

fn table(harness: &mut Harness<App>, action: Action) -> Result<(), ActError> {
    act(harness, Role::Table, "Services", action)
}

fn snapshot(harness: &Harness<App>) -> Snapshot {
    Agent::snapshot(&harness.component().hits, None)
}

fn state(harness: &Harness<App>) -> &TableState {
    &harness.component().state
}

#[test]
fn an_agent_scrolls_to_rows_that_were_out_of_view() -> Test {
    let mut harness = mount(true);
    assert!(matches!(
        row(&mut harness, "Row 09", Action::Select),
        Err(ActError::NotFound)
    ));
    table(&mut harness, Action::Scroll(7))?;
    assert_eq!(state(&harness).offset(), 7);
    let snapshot = snapshot(&harness);
    let control = snapshot
        .find(Selector::new(Role::Table, "Services"))?
        .ok_or("the table is a control")?;
    assert_eq!(control.scroll, Some(ScrollPosition::new(7, 5, ROWS)));
    row(&mut harness, "Row 09", Action::Select)?;
    assert_eq!(state(&harness).cursor(), Some(9));
    Ok(())
}

#[test]
fn scrolling_shows_the_rows_the_keys_would_and_stops_at_both_ends() -> Test {
    let mut agent = mount(true);
    let mut keys = mount(true);
    table(&mut agent, Action::Scroll(5))?;
    keys.keys("Down Down Down Down Down Down Down Down Down Down");
    assert_eq!(agent.rows(), keys.rows());
    table(&mut agent, Action::Scroll(1000))?;
    assert_eq!(state(&agent).offset(), ROWS - usize::from(SHOWN));
    table(&mut agent, Action::Scroll(-1000))?;
    assert_eq!(state(&agent).offset(), 0);
    Ok(())
}

#[test]
fn a_cursor_the_scroll_would_hide_moves_to_the_nearest_row_in_view_as_the_keys_do() -> Test {
    let mut agent = mount(true);
    let mut keys = mount(true);
    row(&mut agent, "Row 00", Action::Select)?;
    keys.keys("Down");
    table(&mut agent, Action::Scroll(6))?;
    keys.keys("Down Down Down Down Down Down");
    assert_eq!(state(&agent).cursor(), Some(6));
    assert_eq!(state(&agent).cursor(), state(&keys).cursor());
    assert_eq!(state(&agent).offset(), 6);
    Ok(())
}

#[test]
fn an_agent_builds_a_range_as_shift_does() -> Test {
    let mut agent = mount(true);
    let mut keys = mount(true);
    row(&mut agent, "Row 01", Action::Select)?;
    row(&mut agent, "Row 04", Action::Toggle)?;
    keys.keys("Down Down S-Down S-Down S-Down");
    assert_eq!(state(&agent).selection(), Some(1..=4));
    assert_eq!(state(&agent), state(&keys));
    assert_eq!(agent.styled(), keys.styled());
    row(&mut agent, "Row 03", Action::Toggle)?;
    keys.keys("S-Up");
    assert_eq!(state(&agent).selection(), Some(1..=3));
    assert_eq!(state(&agent), state(&keys));
    row(&mut agent, "Row 03", Action::Select)?;
    keys.keys("Esc");
    assert_eq!(state(&agent).selection(), Some(3..=3));
    assert_eq!(state(&agent), state(&keys));
    Ok(())
}

#[test]
fn an_agent_selects_every_row_and_clears_the_range_as_the_keys_do() -> Test {
    let mut agent = mount(true);
    let mut keys = mount(true);
    table(&mut agent, Action::Toggle)?;
    keys.keys("C-a");
    assert!(state(&agent).all_selected());
    assert_eq!(state(&agent), state(&keys));
    assert_eq!(agent.styled(), keys.styled());
    table(&mut agent, Action::Toggle)?;
    keys.keys("Esc");
    assert!(!state(&agent).all_selected());
    assert_eq!(state(&agent), state(&keys));
    Ok(())
}

#[test]
fn an_agent_sets_a_column_width_as_dragging_the_divider_does() -> Test {
    let mut agent = mount(true);
    let mut dragged = mount(true);
    act(
        &mut agent,
        Role::ColumnHeader,
        "p95",
        Action::SetValue("14".into()),
    )?;
    {
        let state = &mut dragged.component_mut().state;
        state.start_resize(1, 10, 19);
        state.drag_resize(23);
        state.end_resize();
    }
    dragged.advance(Duration::ZERO);
    assert_eq!(state(&agent).column_width(1), Some(14));
    assert_eq!(
        state(&agent).column_width(1),
        state(&dragged).column_width(1)
    );
    assert_eq!(agent.rows(), dragged.rows());
    assert_eq!(agent.styled(), dragged.styled());
    let snapshot = snapshot(&agent);
    let header = snapshot
        .find(Selector::new(Role::ColumnHeader, "p95"))?
        .ok_or("the header is a control")?;
    assert_eq!(header.value.as_deref(), Some("14"));
    for refused in ["wide", "0", "-3", ""] {
        let before = state(&agent).clone();
        act(
            &mut agent,
            Role::ColumnHeader,
            "p95",
            Action::SetValue(refused.into()),
        )?;
        assert_eq!(state(&agent), &before, "{refused:?}");
    }
    Ok(())
}

#[test]
fn the_snapshot_reads_the_cursor_the_range_the_sort_and_the_widths() -> Test {
    let mut harness = mount(true);
    let before = snapshot(&harness);
    let table = before
        .find(Selector::new(Role::Table, "Services"))?
        .ok_or("the table is a control")?;
    assert_eq!(table.range, Some(ControlRange::new(0, 11, 0)));
    assert_eq!(table.checked, Some(false));
    assert_eq!(table.value, None);
    row(&mut harness, "Row 02", Action::Select)?;
    row(&mut harness, "Row 04", Action::Toggle)?;
    act(&mut harness, Role::ColumnHeader, "p95", Action::Activate)?;
    let after = snapshot(&harness);
    let table = after
        .find(Selector::new(Role::Table, "Services"))?
        .ok_or("the table is a control")?;
    assert!(table.range.is_some());
    assert_eq!(table.checked, Some(false));
    let header = after
        .find(Selector::new(Role::ColumnHeader, "p95"))?
        .ok_or("the header is a control")?;
    assert_eq!(header.checked, Some(true));
    assert!(header.states.contains(&ControlState::Selected));
    assert_eq!(header.value.as_deref(), Some("10"));
    let kinds: Vec<_> = header.actions.iter().map(|kind| kind.name()).collect();
    assert_eq!(kinds, ["focus", "activate", "set_value"]);
    let other = after
        .find(Selector::new(Role::ColumnHeader, "Region"))?
        .ok_or("the header is a control")?;
    assert_eq!(other.checked, None);
    assert!(!other.states.contains(&ControlState::Selected));
    act(&mut harness, Role::ColumnHeader, "p95", Action::Activate)?;
    let descending = snapshot(&harness);
    let header = descending
        .find(Selector::new(Role::ColumnHeader, "p95"))?
        .ok_or("the header is a control")?;
    assert_eq!(header.checked, Some(false));
    Ok(())
}

#[test]
fn the_snapshot_reads_the_cursor_row_the_range_and_whether_every_row_is_selected() -> Test {
    let mut harness = mount(true);
    row(&mut harness, "Row 01", Action::Select)?;
    row(&mut harness, "Row 03", Action::Toggle)?;
    let snapshot_after = snapshot(&harness);
    let table = snapshot_after
        .find(Selector::new(Role::Table, "Services"))?
        .ok_or("the table is a control")?;
    assert_eq!(table.range, Some(ControlRange::new(0, 11, 3)));
    assert_eq!(table.value.as_deref(), Some("rows 2 to 4 selected"));
    let kinds: Vec<_> = table.actions.iter().map(|kind| kind.name()).collect();
    assert_eq!(kinds, ["focus", "scroll", "toggle"]);
    let checked = |name: &str| -> Result<Option<bool>, Box<dyn std::error::Error>> {
        Ok(snapshot_after
            .find(Selector::new(Role::ListItem, name))?
            .ok_or("the row is a control")?
            .checked)
    };
    assert_eq!(checked("Row 00")?, Some(false));
    assert_eq!(checked("Row 01")?, Some(true));
    assert_eq!(checked("Row 02")?, Some(true));
    assert_eq!(checked("Row 03")?, Some(true));
    assert_eq!(checked("Row 04")?, Some(false));
    let cursor = snapshot_after
        .find(Selector::new(Role::ListItem, "Row 03"))?
        .ok_or("the row is a control")?;
    assert!(cursor.states.contains(&ControlState::Selected));
    let kinds: Vec<_> = cursor.actions.iter().map(|kind| kind.name()).collect();
    assert_eq!(kinds, ["focus", "select", "activate", "toggle"]);
    table_all(&mut harness)?;
    let all = snapshot(&harness);
    assert_eq!(
        all.find(Selector::new(Role::Table, "Services"))?
            .ok_or("the table is a control")?
            .checked,
        Some(true)
    );
    Ok(())
}

fn table_all(harness: &mut Harness<App>) -> Result<(), ActError> {
    table(harness, Action::Toggle)
}

#[test]
fn wrong_actions_are_refused_and_an_unreported_table_registers_nothing() {
    let mut harness = mount(true);
    assert!(matches!(
        row(&mut harness, "Row 00", Action::Scroll(1)),
        Err(ActError::Unsupported(ActionKind::Scroll))
    ));
    assert!(matches!(
        act(&mut harness, Role::ColumnHeader, "p95", Action::Toggle),
        Err(ActError::Unsupported(ActionKind::Toggle))
    ));
    assert!(matches!(
        table(&mut harness, Action::Select),
        Err(ActError::Unsupported(ActionKind::Select))
    ));
    let plain = mount(false);
    assert_eq!(snapshot(&plain).controls().len(), 0);
}

#[test]
fn reporting_changes_nothing_drawn() {
    let mut plain = mount(false);
    let mut named = mount(true);
    for harness in [&mut plain, &mut named] {
        harness.keys("Down Down S-Down");
    }
    assert_eq!(plain.rows(), named.rows());
    assert_eq!(plain.styled(), named.styled());
}

#[test]
fn the_state_answers_each_action() {
    let mut state = TableState::new();
    state.fit(10, 4);
    assert_eq!(state.act(20, &Action::Select), Outcome::Ignored);
    assert_eq!(state.act(2, &Action::Select), Outcome::Changed);
    assert_eq!(state.act(2, &Action::Select), Outcome::Handled);
    assert_eq!(state.act(2, &Action::Toggle), Outcome::Handled);
    assert_eq!(state.act(5, &Action::Toggle), Outcome::Changed);
    assert_eq!(state.selection(), Some(2..=5));
    assert_eq!(state.act(0, &Action::Scroll(1)), Outcome::Ignored);
    assert_eq!(state.act_viewport(&Action::Select), Outcome::Ignored);
    assert_eq!(state.act_viewport(&Action::Scroll(0)), Outcome::Handled);
    assert_eq!(state.act_viewport(&Action::Toggle), Outcome::Changed);
    assert!(state.all_selected());
    assert_eq!(state.act_viewport(&Action::Toggle), Outcome::Changed);
    assert!(!state.all_selected());
    let mut empty = TableState::new();
    assert_eq!(empty.act_viewport(&Action::Toggle), Outcome::Handled);
    assert_eq!(empty.act_viewport(&Action::Scroll(3)), Outcome::Handled);
}
