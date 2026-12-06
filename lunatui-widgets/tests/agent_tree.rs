// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use std::time::Duration;

use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_runtime::{
    AccessibilityRole as Role, ActError, Action, ActionKind, Agent, ControlState, HitId, HitMap,
    Outcome, ScrollPosition, Selector, Snapshot,
};
use lunatui_term::{Event, KeyCode, KeyEvent};
use lunatui_test::{Component, Harness};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{ItemControls, Tree, TreeItem, TreeState, Widget};

const HEIGHT: u16 = 4;
const CONTAINER: u32 = 50;
const ROW_FIRST: u32 = 200;

fn items() -> Vec<TreeItem> {
    vec![TreeItem::node(
        "Root",
        vec![
            TreeItem::leaf("Child 1"),
            TreeItem::leaf("Child 2"),
            TreeItem::leaf("Child 3"),
            TreeItem::leaf("Child 4"),
            TreeItem::node(
                "Sub",
                vec![TreeItem::leaf("Deep 1"), TreeItem::leaf("Deep 2")],
            ),
            TreeItem::leaf("Tail 1"),
            TreeItem::leaf("Tail 2"),
            TreeItem::leaf("Tail 3"),
        ],
    )]
}

struct App {
    state: TreeState,
    report: bool,
    agent: Agent,
    hits: HitMap,
}

impl App {
    fn new(report: bool) -> Self {
        Self {
            state: TreeState::new(items()),
            report,
            agent: Agent::new(),
            hits: HitMap::new(),
        }
    }
}

impl Component for App {
    fn update(&mut self, event: &Event) {
        let Event::Key(KeyEvent { code, .. }) = event else {
            return;
        };
        match code {
            KeyCode::Down => self.state.move_down(),
            KeyCode::Up => self.state.move_up(),
            KeyCode::Right => self.state.move_right(),
            KeyCode::Left => self.state.move_left(),
            KeyCode::Char('+') => {
                self.state.expand_all();
                true
            }
            KeyCode::Char('-') => {
                self.state.collapse_all();
                true
            }
            _ => false,
        };
    }

    fn tick(&mut self, _: Duration) {
        while let Some(request) = self.agent.take() {
            if request.id.0 == CONTAINER {
                self.state.act_tree(&request.action, HEIGHT);
            } else {
                let row = usize::try_from(request.id.0 - ROW_FIRST).unwrap_or(0);
                let path = self.state.visible().get(row).map(|row| row.path.clone());
                if let Some(path) = path {
                    self.state.act(&path, &request.action);
                }
            }
        }
    }

    fn render(&mut self, grid: &mut Grid, area: Rect, clusters: &mut ClusterTable) {
        let theme = Theme::builtin(Variant::Dark);
        self.hits = HitMap::new();
        let mut cx = lunatui_widgets::RenderCx::new(grid, clusters, &theme).hit_map(&mut self.hits);
        let tree = Tree::new(&self.state);
        let tree = if self.report {
            tree.controls(ItemControls::new(HitId(ROW_FIRST)))
                .scroll_control(HitId(CONTAINER), "Files")
        } else {
            tree
        };
        tree.render(Rect::new(0, 0, area.width, HEIGHT), &mut cx);
    }
}

type Test = Result<(), Box<dyn std::error::Error>>;

fn mount(report: bool) -> Harness<App> {
    Harness::mount(App::new(report), 24, 6)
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

fn checked(
    snapshot: &Snapshot,
    role: Role,
    name: &str,
) -> Result<Option<bool>, Box<dyn std::error::Error>> {
    Ok(snapshot
        .find(Selector::new(role, name))?
        .ok_or("the control is registered")?
        .checked)
}

#[test]
fn an_agent_opens_and_closes_every_branch_as_the_keys_do() -> Test {
    let mut agent = mount(true);
    let mut keys = mount(true);
    act(&mut agent, Role::Tree, "Files", Action::Toggle)?;
    keys.keys("+");
    assert!(agent.component().state.all_open());
    assert!(agent.component().state.is_open(&[0, 4]));
    assert_eq!(agent.component().state, keys.component().state);
    assert_eq!(agent.styled(), keys.styled());

    act(&mut agent, Role::Tree, "Files", Action::Toggle)?;
    keys.keys("-");
    assert!(!agent.component().state.is_open(&[0]));
    assert_eq!(agent.component().state, keys.component().state);
    assert_eq!(agent.rows(), keys.rows());
    Ok(())
}

#[test]
fn the_snapshot_reports_which_branches_are_open() -> Test {
    let mut harness = mount(true);
    let before = snapshot(&harness);
    assert_eq!(checked(&before, Role::ListItem, "Root")?, Some(false));
    assert_eq!(checked(&before, Role::Tree, "Files")?, Some(false));
    harness.keys("Down Right");
    let one = snapshot(&harness);
    assert_eq!(checked(&one, Role::ListItem, "Root")?, Some(true));
    assert_eq!(checked(&one, Role::ListItem, "Child 1")?, None);
    assert_eq!(checked(&one, Role::Tree, "Files")?, Some(false));
    act(&mut harness, Role::Tree, "Files", Action::Toggle)?;
    let all = snapshot(&harness);
    assert_eq!(checked(&all, Role::Tree, "Files")?, Some(true));
    harness.component_mut().state.select(&[0, 4]);
    harness.advance(Duration::ZERO);
    let sub = snapshot(&harness);
    assert_eq!(checked(&sub, Role::ListItem, "Sub")?, Some(true));
    let row = sub
        .find(Selector::new(Role::ListItem, "Sub"))?
        .ok_or("the row is a control")?;
    assert!(row.states.contains(&ControlState::Selected));
    let kinds: Vec<_> = row.actions.iter().map(|kind| kind.name()).collect();
    assert_eq!(kinds, ["focus", "select", "activate", "toggle"]);
    let leaf = sub
        .find(Selector::new(Role::ListItem, "Child 3"))?
        .ok_or("the row is a control")?;
    let kinds: Vec<_> = leaf.actions.iter().map(|kind| kind.name()).collect();
    assert_eq!(kinds, ["focus", "select", "activate"]);
    let tree = sub
        .find(Selector::new(Role::Tree, "Files"))?
        .ok_or("the tree is a control")?;
    let kinds: Vec<_> = tree.actions.iter().map(|kind| kind.name()).collect();
    assert_eq!(kinds, ["focus", "scroll", "toggle"]);
    Ok(())
}

#[test]
fn an_agent_opens_and_closes_one_branch_with_toggle_as_right_and_left_do() -> Test {
    let mut agent = mount(true);
    let mut keys = mount(true);
    act(&mut agent, Role::ListItem, "Root", Action::Toggle)?;
    keys.keys("Down Right");
    assert!(agent.component().state.is_open(&[0]));
    assert_eq!(
        agent.component().state.is_open(&[0]),
        keys.component().state.is_open(&[0])
    );
    act(&mut agent, Role::ListItem, "Root", Action::Toggle)?;
    keys.keys("Left");
    assert!(!agent.component().state.is_open(&[0]));
    assert_eq!(
        agent.component().state.is_open(&[0]),
        keys.component().state.is_open(&[0])
    );
    Ok(())
}

#[test]
fn an_agent_scrolls_to_rows_that_were_out_of_view() -> Test {
    let mut harness = mount(true);
    act(&mut harness, Role::Tree, "Files", Action::Toggle)?;
    assert!(matches!(
        act(&mut harness, Role::ListItem, "Tail 3", Action::Select),
        Err(ActError::NotFound)
    ));
    act(&mut harness, Role::Tree, "Files", Action::Scroll(7))?;
    let snapshot = snapshot(&harness);
    let tree = snapshot
        .find(Selector::new(Role::Tree, "Files"))?
        .ok_or("the tree is a control")?;
    assert_eq!(tree.scroll, Some(ScrollPosition::new(7, 4, 11)));
    act(&mut harness, Role::ListItem, "Tail 3", Action::Select)?;
    assert_eq!(harness.component().state.selected_path(), Some(&[0, 7][..]));
    Ok(())
}

#[test]
fn scrolling_shows_the_rows_the_keys_would_and_stops_at_both_ends() -> Test {
    let mut agent = mount(true);
    let mut keys = mount(true);
    act(&mut agent, Role::Tree, "Files", Action::Toggle)?;
    keys.keys("+");
    act(&mut agent, Role::Tree, "Files", Action::Scroll(3))?;
    keys.keys("Down Down Down Down Down Down Down");
    assert_eq!(agent.component().state.selected_path(), None);
    assert_eq!(agent.rows()[..4], keys.rows()[..4]);

    act(&mut agent, Role::Tree, "Files", Action::Scroll(1000))?;
    assert_eq!(agent.component().state.offset(), 7);
    act(&mut agent, Role::Tree, "Files", Action::Scroll(-1000))?;
    assert_eq!(agent.component().state.offset(), 0);
    Ok(())
}

#[test]
fn a_selection_the_scroll_would_hide_moves_to_the_nearest_row_in_view() -> Test {
    let mut agent = mount(true);
    let mut keys = mount(true);
    act(&mut agent, Role::Tree, "Files", Action::Toggle)?;
    keys.keys("+ Down");
    agent.component_mut().state.select(&[0]);
    act(&mut agent, Role::Tree, "Files", Action::Scroll(5))?;
    keys.keys("Down Down Down Down Down");
    assert_eq!(agent.component().state.selected_path(), Some(&[0, 4][..]));
    assert_eq!(
        agent.component().state.selected_path(),
        keys.component().state.selected_path()
    );
    assert_eq!(agent.component().state.offset(), 5);
    Ok(())
}

#[test]
fn wrong_actions_and_an_unreported_tree_are_refused() -> Test {
    let mut harness = mount(true);
    assert!(matches!(
        act(&mut harness, Role::ListItem, "Root", Action::Scroll(1)),
        Err(ActError::Unsupported(ActionKind::Scroll))
    ));
    assert!(matches!(
        act(&mut harness, Role::ListItem, "Root", Action::Select),
        Ok(())
    ));
    harness.keys("Right");
    assert!(matches!(
        act(&mut harness, Role::ListItem, "Child 1", Action::Toggle),
        Err(ActError::Unsupported(ActionKind::Toggle))
    ));
    let plain = mount(false);
    let snapshot = snapshot(&plain);
    assert!(snapshot.find(Selector::new(Role::Tree, "Files"))?.is_none());
    assert_eq!(snapshot.controls().len(), 0);
    Ok(())
}

#[test]
fn reporting_changes_nothing_drawn() {
    let mut plain = mount(false);
    let mut named = mount(true);
    for harness in [&mut plain, &mut named] {
        harness.keys("Down Right Down");
    }
    assert_eq!(plain.rows(), named.rows());
    assert_eq!(plain.styled(), named.styled());
}

#[test]
fn the_state_answers_each_action() {
    let mut state = TreeState::new(items());
    assert_eq!(state.act_tree(&Action::Toggle, 4), Outcome::Changed);
    assert!(state.all_open());
    assert_eq!(state.act_tree(&Action::Scroll(0), 4), Outcome::Handled);
    assert_eq!(state.act_tree(&Action::Scroll(2), 4), Outcome::Changed);
    assert_eq!(state.act_tree(&Action::Focus, 4), Outcome::Ignored);
    assert_eq!(state.act_tree(&Action::Toggle, 4), Outcome::Changed);
    assert!(!state.is_open(&[0]));
    let mut empty = TreeState::new(vec![TreeItem::leaf("Only")]);
    assert_eq!(empty.act_tree(&Action::Toggle, 4), Outcome::Handled);
    assert_eq!(state.act(&[0], &Action::Toggle), Outcome::Changed);
    assert!(state.is_open(&[0]));
    state.expand_all();
    assert_eq!(state.act(&[0, 1], &Action::Toggle), Outcome::Ignored);
}

#[test]
fn a_disabled_boundary_row_never_sends_the_selection_out_of_view() {
    let rows = |disabled: &[&str]| {
        let leaf = |label: &str| {
            let item = TreeItem::leaf(label.to_owned());
            if disabled.contains(&label) {
                item.disabled()
            } else {
                item
            }
        };
        let mut state = TreeState::new(vec![TreeItem::node(
            "Root",
            [
                "Child 1", "Child 2", "Child 3", "Child 4", "Tail 1", "Tail 2",
            ]
            .iter()
            .map(|label| leaf(label))
            .collect(),
        )]);
        state.expand_all();
        state
    };
    // Rows 0 to 3 show after scrolling to the top; row 3 is the disabled boundary.
    let mut state = rows(&["Child 3"]);
    state.select(&[0, 5]);
    assert_eq!(state.act_tree(&Action::Scroll(-10), 4), Outcome::Changed);
    assert_eq!(state.offset(), 0);
    assert_eq!(state.selected_path(), Some(&[0, 1][..]));

    // Scrolling down puts row 3 at the top of the view and the selection above it.
    let mut state = rows(&["Child 2"]);
    state.select(&[0]);
    assert_eq!(state.act_tree(&Action::Scroll(2), 4), Outcome::Changed);
    assert_eq!(state.offset(), 2);
    assert_eq!(state.selected_path(), Some(&[0, 2][..]));

    // Every row in view disabled: nothing in view can be selected.
    let mut state = rows(&["Child 1", "Child 2", "Child 3", "Child 4"]);
    state.select(&[0, 5]);
    assert_eq!(state.act_tree(&Action::Scroll(-10), 3), Outcome::Changed);
    assert_eq!(state.selected_path(), Some(&[0][..]));
    let mut state = rows(&["Child 1", "Child 2", "Child 3"]);
    state.select(&[0]);
    assert_eq!(state.act_tree(&Action::Scroll(1), 3), Outcome::Changed);
    assert_eq!(state.offset(), 1);
    assert_eq!(state.selected_path(), None);
}
