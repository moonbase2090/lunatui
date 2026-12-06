// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use std::time::Duration;

use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_runtime::{
    AccessibilityRole as Role, ActError, Action, ActionKind, Agent, Handle, HitId, HitMap, Outcome,
    ScrollPosition, SelectionMode, Selector, Snapshot,
};
use lunatui_term::Event;
use lunatui_test::{Component, Harness};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{ItemControls, List, ListState, RenderCx, VecSource, Widget};

const TOTAL: usize = 20;
const VISIBLE: u16 = 5;
const CONTAINER: u32 = 50;
const ROW_FIRST: u32 = 200;

struct App {
    state: ListState,
    offset: usize,
    report: bool,
    agent: Agent,
    hits: HitMap,
}

impl App {
    fn new(report: bool) -> Self {
        Self {
            state: ListState::new(SelectionMode::Multiple),
            offset: 0,
            report,
            agent: Agent::new(),
            hits: HitMap::new(),
        }
    }

    fn list(&self) -> List<VecSource> {
        let rows = (0..TOTAL)
            .map(|row| vec![format!("Person {row:02}")])
            .collect();
        let list = List::new(VecSource::from_rows(rows))
            .selected(self.state.focused())
            .offset(self.offset)
            .controls(ItemControls::new(HitId(ROW_FIRST)));
        if self.report {
            list.chosen(self.state.selection().chosen())
                .scroll_control(HitId(CONTAINER), "People")
        } else {
            list
        }
    }
}

impl Component for App {
    fn update(&mut self, event: &Event) {
        self.state.handle(event);
    }

    fn tick(&mut self, _: Duration) {
        while let Some(request) = self.agent.take() {
            let context = request.context();
            if request.id.0 == CONTAINER {
                let mut position = ScrollPosition::new(self.offset, usize::from(VISIBLE), TOTAL);
                request.apply(&mut position, context);
                self.offset = position.offset;
            } else {
                let row = usize::try_from(request.id.0 - ROW_FIRST).unwrap_or(0);
                self.state.act(row, &request.action);
            }
        }
    }

    fn render(&mut self, grid: &mut Grid, area: Rect, clusters: &mut ClusterTable) {
        self.state.sync(TOTAL, usize::from(VISIBLE));
        let theme = Theme::builtin(Variant::Dark);
        let list = self.list();
        self.hits = HitMap::new();
        let mut cx = RenderCx::new(grid, clusters, &theme).hit_map(&mut self.hits);
        list.render(Rect::new(0, 0, area.width, VISIBLE), &mut cx);
    }
}

type Test = Result<(), Box<dyn std::error::Error>>;

fn mount(report: bool) -> Harness<App> {
    Harness::mount(App::new(report), 24, 8)
}

fn act(harness: &mut Harness<App>, role: Role, name: &str, action: Action) -> Result<(), ActError> {
    let app = harness.component_mut();
    app.agent
        .act(&app.hits, Selector::new(role, name), action)?;
    harness.advance(Duration::ZERO);
    Ok(())
}

fn snapshot(harness: &Harness<App>) -> Snapshot {
    Agent::snapshot(&harness.component().hits, None)
}

fn checked(snapshot: &Snapshot, name: &str) -> Result<Option<bool>, Box<dyn std::error::Error>> {
    let control = snapshot
        .find(Selector::new(Role::ListItem, name))?
        .ok_or("the row is a control")?;
    Ok(control.checked)
}

#[test]
fn an_agent_scrolls_to_rows_that_were_out_of_view() -> Test {
    let mut harness = mount(true);
    assert!(matches!(
        act(&mut harness, Role::ListItem, "Person 12", Action::Select),
        Err(ActError::NotFound)
    ));
    act(&mut harness, Role::List, "People", Action::Scroll(10))?;
    assert_eq!(harness.component().offset, 10);
    let snapshot = snapshot(&harness);
    let list = snapshot
        .find(Selector::new(Role::List, "People"))?
        .ok_or("the list is a control")?;
    assert_eq!(list.scroll, Some(ScrollPosition::new(10, 5, TOTAL)));
    act(&mut harness, Role::ListItem, "Person 12", Action::Select)?;
    assert_eq!(harness.component().state.focused(), Some(12));
    assert!(harness.rows()[0].starts_with("Person 10"));
    Ok(())
}

#[test]
fn scrolling_stops_at_both_ends() -> Test {
    let mut harness = mount(true);
    act(&mut harness, Role::List, "People", Action::Scroll(1000))?;
    assert_eq!(harness.component().offset, TOTAL - usize::from(VISIBLE));
    act(&mut harness, Role::List, "People", Action::Scroll(-1000))?;
    assert_eq!(harness.component().offset, 0);
    Ok(())
}

#[test]
fn an_agent_chooses_and_clears_a_row_with_the_state_space_leaves() -> Test {
    let mut agent = mount(true);
    act(&mut agent, Role::ListItem, "Person 02", Action::Toggle)?;
    let mut keys = mount(true);
    keys.keys("Home Down Down Space");
    assert_eq!(agent.component().state.focused(), Some(2));
    assert_eq!(
        agent.component().state.focused(),
        keys.component().state.focused()
    );
    assert_eq!(
        agent.component().state.selection().chosen(),
        keys.component().state.selection().chosen()
    );
    assert_eq!(agent.component().state.selection().chosen(), [2]);
    assert_eq!(agent.styled(), keys.styled());

    act(&mut agent, Role::ListItem, "Person 02", Action::Toggle)?;
    keys.keys("Space");
    assert_eq!(
        agent.component().state.selection().chosen(),
        [] as [usize; 0]
    );
    assert_eq!(
        agent.component().state.selection().chosen(),
        keys.component().state.selection().chosen()
    );
    Ok(())
}

#[test]
fn the_snapshot_reports_which_rows_are_chosen() -> Test {
    let mut harness = mount(true);
    act(&mut harness, Role::ListItem, "Person 01", Action::Toggle)?;
    act(&mut harness, Role::ListItem, "Person 03", Action::Toggle)?;
    let snapshot = snapshot(&harness);
    assert_eq!(checked(&snapshot, "Person 00")?, Some(false));
    assert_eq!(checked(&snapshot, "Person 01")?, Some(true));
    assert_eq!(checked(&snapshot, "Person 02")?, Some(false));
    assert_eq!(checked(&snapshot, "Person 03")?, Some(true));
    let row = snapshot
        .find(Selector::new(Role::ListItem, "Person 01"))?
        .ok_or("the row is a control")?;
    let kinds: Vec<_> = row.actions.iter().map(|kind| kind.name()).collect();
    assert_eq!(kinds, ["focus", "select", "activate", "toggle"]);
    let list = snapshot
        .find(Selector::new(Role::List, "People"))?
        .ok_or("the list is a control")?;
    let kinds: Vec<_> = list.actions.iter().map(|kind| kind.name()).collect();
    assert_eq!(kinds, ["focus", "scroll"]);
    Ok(())
}

#[test]
fn a_list_that_does_not_report_chosen_rows_takes_no_toggle_and_no_scroll() -> Test {
    let mut harness = mount(false);
    let snapshot = snapshot(&harness);
    assert!(
        snapshot
            .find(Selector::new(Role::List, "People"))?
            .is_none()
    );
    assert_eq!(checked(&snapshot, "Person 00")?, None);
    assert!(matches!(
        act(&mut harness, Role::ListItem, "Person 00", Action::Toggle),
        Err(ActError::Unsupported(ActionKind::Toggle))
    ));
    Ok(())
}

#[test]
fn a_row_takes_no_scroll_and_the_list_takes_no_toggle() {
    let mut harness = mount(true);
    assert!(matches!(
        act(&mut harness, Role::ListItem, "Person 00", Action::Scroll(1)),
        Err(ActError::Unsupported(ActionKind::Scroll))
    ));
    assert!(matches!(
        act(&mut harness, Role::List, "People", Action::Toggle),
        Err(ActError::Unsupported(ActionKind::Toggle))
    ));
}

#[test]
fn reporting_chosen_rows_and_the_scroll_control_changes_nothing_drawn_or_picked() {
    let mut plain = mount(false);
    let mut named = mount(true);
    for harness in [&mut plain, &mut named] {
        harness.keys("Home Down Space");
    }
    assert_eq!(plain.rows(), named.rows());
    assert_eq!(plain.styled(), named.styled());
    let hits = &named.component().hits;
    assert_eq!(hits.pick(3, 2), Some(HitId(ROW_FIRST + 2)));
    assert_eq!(hits.pick(3, 0), Some(HitId(ROW_FIRST)));
    assert_eq!(
        plain.component().hits.pick(3, 2),
        Some(HitId(ROW_FIRST + 2))
    );
}

#[test]
fn the_state_answers_each_action_as_the_keyboard_would() {
    let mut state = ListState::new(SelectionMode::Multiple);
    state.sync(4, 4);
    assert_eq!(state.act(9, &Action::Select), Outcome::Ignored);
    assert_eq!(state.act(1, &Action::Select), Outcome::Changed);
    assert_eq!(state.act(1, &Action::Select), Outcome::Handled);
    assert_eq!(state.act(2, &Action::Activate), Outcome::Activated(2));
    assert_eq!(state.focused(), Some(2));
    assert_eq!(state.act(3, &Action::Toggle), Outcome::Toggled(3));
    assert_eq!(state.focused(), Some(3));
    assert_eq!(state.selection().chosen(), [3]);
    assert_eq!(state.act(3, &Action::Toggle), Outcome::Toggled(3));
    assert_eq!(state.selection().chosen(), [] as [usize; 0]);
    assert_eq!(
        state.act(0, &Action::SetValue("x".into())),
        Outcome::Ignored
    );
    assert_eq!(state.act(0, &Action::Scroll(1)), Outcome::Ignored);
}
