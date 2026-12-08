// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use std::time::Duration;

use lunatui_core::{ClusterTable, Grid, Rect, Style};
use lunatui_runtime::{
    AccessibilityRole as Role, ActError, ActWith, Action, Agent, Change, ChangeReason,
    ControlRange, HitId, HitMap, Outcome, Selector, Snapshot,
};
use lunatui_term::{Event, KeyCode, KeyEvent, MouseButton, MouseEvent, MouseKind};
use lunatui_test::{Component, Harness};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{
    DividerId, ItemControls, PaneId, RenderCx, SplitAxis, SplitControls, SplitDrag, SplitTree,
};

const AREA: Rect = Rect::new(0, 0, 31, 9);
const PANE_FIRST: u32 = 100;
const DIVIDER_FIRST: u32 = 200;
const INBOX: PaneId = PaneId(0);
const PREVIEW: PaneId = PaneId(1);
const NOTES: PaneId = PaneId(2);
const SIDE: DividerId = DividerId(0);
const STACK: DividerId = DividerId(1);

fn tree() -> SplitTree {
    let (mut tree, inbox) = SplitTree::new();
    let preview = tree
        .split(inbox, SplitAxis::Horizontal, 500)
        .unwrap_or(inbox);
    tree.split(preview, SplitAxis::Vertical, 500);
    tree
}

fn name(pane: PaneId) -> String {
    match pane {
        INBOX => "Inbox",
        PREVIEW => "Preview",
        _ => "Notes",
    }
    .to_owned()
}

struct App {
    tree: SplitTree,
    drag: SplitDrag,
    report: bool,
    refuse: Option<ChangeReason>,
    seen: Vec<ChangeReason>,
    outcomes: Vec<Change<Outcome>>,
    agent: Agent,
    hits: HitMap,
}

impl App {
    fn new(report: bool) -> Self {
        Self {
            tree: tree(),
            drag: SplitDrag::new(),
            report,
            refuse: None,
            seen: Vec::new(),
            outcomes: Vec::new(),
            agent: Agent::new(),
            hits: HitMap::new(),
        }
    }
}

impl Component for App {
    fn update(&mut self, event: &Event) {
        match event {
            Event::Key(KeyEvent { code, .. }) => match code {
                KeyCode::Char('>') => {
                    self.tree.resize(SIDE, 3, AREA);
                }
                KeyCode::Char('<') => {
                    self.tree.resize(SIDE, -3, AREA);
                }
                KeyCode::Char('}') => {
                    self.tree.resize(STACK, 2, AREA);
                }
                KeyCode::Char('z') => self.tree.toggle_zoom(NOTES),
                KeyCode::Char('x') => {
                    self.tree.close(PREVIEW);
                }
                KeyCode::Char('c') => {
                    self.tree.close(NOTES);
                }
                _ => {}
            },
            Event::Mouse(MouseEvent {
                kind, column, row, ..
            }) => {
                let layout = self.tree.layout(AREA);
                match kind {
                    MouseKind::Down(MouseButton::Left) => {
                        self.drag.press(&self.tree, &layout, *column, *row);
                    }
                    MouseKind::Drag(MouseButton::Left) => {
                        self.drag.drag(&mut self.tree, *column, *row);
                    }
                    MouseKind::Up(MouseButton::Left) => {
                        self.drag.release();
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    fn tick(&mut self, _: Duration) {
        while let Some(request) = self.agent.take() {
            let panes = self.tree.panes();
            let refuse = self.refuse;
            let mut seen = Vec::new();
            let mut guard = |details: &mut lunatui_runtime::ChangeDetails| {
                seen.push(details.reason());
                details.cancel = refuse == Some(details.reason());
            };
            let context = request.context().guard(&mut guard);
            let tree = &mut self.tree;
            let change = if request.id.0 >= DIVIDER_FIRST {
                let divider = DividerId(usize::try_from(request.id.0 - DIVIDER_FIRST).unwrap_or(0));
                request.apply(
                    &mut ActWith(|action: &Action| tree.act_divider(divider, action, AREA)),
                    context,
                )
            } else {
                let index = usize::try_from(request.id.0 - PANE_FIRST).unwrap_or(0);
                let pane = panes.get(index).copied().unwrap_or(PaneId(u32::MAX));
                request.apply(
                    &mut ActWith(|action: &Action| tree.act_pane(pane, action)),
                    context,
                )
            };
            self.seen.extend(seen);
            self.outcomes.push(change);
        }
    }

    fn render(&mut self, grid: &mut Grid, _: Rect, clusters: &mut ClusterTable) {
        let theme = Theme::builtin(Variant::Dark);
        self.hits = HitMap::new();
        let mut cx = RenderCx::new(grid, clusters, &theme).hit_map(&mut self.hits);
        let layout = self.tree.layout(AREA);
        for pane in &layout.panes {
            cx.put_str(pane.rect.x, pane.rect.y, &name(pane.pane), Style::new());
        }
        layout.render_dividers(Style::new(), self.drag.active(), Style::new(), &mut cx);
        if self.report {
            let controls = SplitControls::new(
                ItemControls::new(HitId(PANE_FIRST)),
                ItemControls::new(HitId(DIVIDER_FIRST)),
            );
            self.tree.controls(&layout, controls, name, &mut cx);
        }
    }
}

type Test = Result<(), Box<dyn std::error::Error>>;

fn mount(report: bool) -> Harness<App> {
    Harness::mount(App::new(report), 31, 9)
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

fn last(harness: &Harness<App>) -> Result<Outcome, &'static str> {
    harness
        .component()
        .outcomes
        .last()
        .and_then(|change| change.value().copied())
        .ok_or("no change was applied")
}

fn same_screen(agent: &Harness<App>, input: &Harness<App>) {
    assert_eq!(agent.component().tree, input.component().tree);
    assert_eq!(agent.styled(), input.styled());
}

#[test]
fn an_agent_resizes_a_divider_as_the_resize_keys_and_a_drag_do() -> Test {
    let mut agent = mount(true);
    let mut keys = mount(true);
    let mut pointer = mount(false);
    let start = agent.component().tree.layout(AREA).dividers[0].rect;

    act(
        &mut agent,
        Role::Splitter,
        "Inbox and Preview",
        Action::Resize(3),
    )?;
    keys.keys(">");
    pointer.drag((start.x, 4), (start.x + 3, 4));
    same_screen(&agent, &keys);
    same_screen(&agent, &pointer);
    assert_eq!(last(&agent)?, Outcome::Changed);
    assert_eq!(agent.component().tree.ratio(SIDE), Some(600));

    act(
        &mut agent,
        Role::Splitter,
        "Inbox and Preview",
        Action::Resize(-3),
    )?;
    keys.keys("<");
    same_screen(&agent, &keys);
    assert_eq!(agent.component().tree.ratio(SIDE), Some(500));
    Ok(())
}

#[test]
fn a_nested_divider_moves_inside_its_own_split() -> Test {
    let mut agent = mount(true);
    let mut keys = mount(true);
    act(
        &mut agent,
        Role::Splitter,
        "Preview and Notes",
        Action::Resize(2),
    )?;
    keys.keys("}");
    same_screen(&agent, &keys);
    assert_eq!(agent.component().tree.ratio(SIDE), Some(500));
    assert_ne!(agent.component().tree.ratio(STACK), Some(500));
    Ok(())
}

#[test]
fn a_resize_stops_at_the_minimum_sizes_and_says_when_nothing_moved() -> Test {
    let mut agent = mount(true);
    agent.component_mut().tree.set_min(SIDE, 6, 6);
    let mut keys = mount(true);
    keys.component_mut().tree.set_min(SIDE, 6, 6);
    act(
        &mut agent,
        Role::Splitter,
        "Inbox and Preview",
        Action::Resize(500),
    )?;
    keys.component_mut().tree.resize(SIDE, 500, AREA);
    keys.advance(Duration::ZERO);
    same_screen(&agent, &keys);
    let layout = agent.component().tree.layout(AREA);
    assert_eq!(layout.panes[2].rect.width, 6);
    assert_eq!(last(&agent)?, Outcome::Changed);

    act(
        &mut agent,
        Role::Splitter,
        "Inbox and Preview",
        Action::Resize(500),
    )?;
    assert_eq!(last(&agent)?, Outcome::Handled);
    act(
        &mut agent,
        Role::Splitter,
        "Inbox and Preview",
        Action::Resize(0),
    )?;
    assert_eq!(last(&agent)?, Outcome::Handled);
    Ok(())
}

#[test]
fn an_agent_zooms_a_pane_and_leaves_zoom_as_the_key_does() -> Test {
    let mut agent = mount(true);
    let mut keys = mount(true);
    act(&mut agent, Role::Pane, "Notes", Action::Toggle)?;
    keys.keys("z");
    same_screen(&agent, &keys);
    assert_eq!(agent.component().tree.zoomed(), Some(NOTES));
    assert_eq!(last(&agent)?, Outcome::Changed);

    act(&mut agent, Role::Pane, "Notes", Action::Toggle)?;
    keys.keys("z");
    same_screen(&agent, &keys);
    assert_eq!(agent.component().tree.zoomed(), None);
    Ok(())
}

#[test]
fn a_zoomed_tree_offers_one_pane_and_no_divider() -> Test {
    let mut harness = mount(true);
    act(&mut harness, Role::Pane, "Notes", Action::Toggle)?;
    let zoomed = snapshot(&harness);
    assert!(
        zoomed
            .find(Selector::new(Role::Pane, "Notes"))?
            .is_some_and(|pane| pane.checked == Some(true))
    );
    assert!(matches!(
        act(&mut harness, Role::Pane, "Inbox", Action::Toggle),
        Err(ActError::NotFound)
    ));
    assert!(matches!(
        act(
            &mut harness,
            Role::Splitter,
            "Inbox and Preview",
            Action::Resize(1)
        ),
        Err(ActError::NotFound)
    ));
    Ok(())
}

#[test]
fn an_agent_closes_a_pane_and_its_sibling_takes_the_space() -> Test {
    let mut agent = mount(true);
    let mut keys = mount(true);
    act(&mut agent, Role::Pane, "Preview", Action::Close)?;
    keys.keys("x");
    same_screen(&agent, &keys);
    assert_eq!(agent.component().tree.panes(), [INBOX, NOTES]);
    assert_eq!(last(&agent)?, Outcome::Changed);
    assert!(matches!(
        act(&mut agent, Role::Pane, "Preview", Action::Close),
        Err(ActError::NotFound)
    ));
    let snapshot = snapshot(&agent);
    assert!(
        snapshot
            .find(Selector::new(Role::Splitter, "Inbox and Notes"))?
            .is_some()
    );
    assert!(
        snapshot
            .find(Selector::new(Role::Splitter, "Preview and Notes"))?
            .is_none()
    );
    Ok(())
}

#[test]
fn the_last_pane_cannot_be_closed() -> Test {
    let mut agent = mount(true);
    let mut keys = mount(true);
    act(&mut agent, Role::Pane, "Preview", Action::Close)?;
    act(&mut agent, Role::Pane, "Notes", Action::Close)?;
    keys.keys("x c");
    same_screen(&agent, &keys);
    assert_eq!(agent.component().tree.len(), 1);
    act(&mut agent, Role::Pane, "Inbox", Action::Close)?;
    assert_eq!(last(&agent)?, Outcome::Handled);
    keys.keys("x");
    assert_eq!(agent.component().tree.len(), 1);
    same_screen(&agent, &keys);
    Ok(())
}

#[test]
fn the_snapshot_reports_every_pane_size_the_zoom_and_each_divider_share() -> Test {
    let mut harness = mount(true);
    let before = snapshot(&harness);
    let layout = harness.component().tree.layout(AREA);
    for area in &layout.panes {
        let pane = before
            .find(Selector::new(Role::Pane, &name(area.pane)))?
            .ok_or("every pane is a control")?;
        assert_eq!(pane.area, area.rect);
        assert_eq!(pane.checked, Some(false));
    }
    let side = before
        .find(Selector::new(Role::Splitter, "Inbox and Preview"))?
        .ok_or("the divider is a control")?;
    assert_eq!(side.range, Some(ControlRange::new(0, 1000, 500)));
    assert_eq!(side.area, layout.dividers[0].rect);

    act(
        &mut harness,
        Role::Splitter,
        "Inbox and Preview",
        Action::Resize(3),
    )?;
    let after = snapshot(&harness);
    let side = after
        .find(Selector::new(Role::Splitter, "Inbox and Preview"))?
        .ok_or("the divider is a control")?;
    assert_eq!(side.range, Some(ControlRange::new(0, 1000, 600)));
    let inbox = after
        .find(Selector::new(Role::Pane, "Inbox"))?
        .ok_or("the pane is a control")?;
    assert_eq!(
        inbox.area.width,
        harness.component().tree.layout(AREA).panes[0].rect.width
    );
    assert_ne!(
        inbox.area,
        before
            .find(Selector::new(Role::Pane, "Inbox"))?
            .ok_or("pane")?
            .area
    );

    act(&mut harness, Role::Pane, "Preview", Action::Toggle)?;
    let zoom = snapshot(&harness);
    assert_eq!(
        zoom.find(Selector::new(Role::Pane, "Preview"))?
            .map(|pane| (pane.checked, pane.area)),
        Some((Some(true), AREA))
    );
    Ok(())
}

#[test]
fn each_role_offers_only_the_actions_it_takes() -> Test {
    let harness = mount(true);
    let snapshot = snapshot(&harness);
    let kinds = |role, name| -> Result<Vec<&'static str>, Box<dyn std::error::Error>> {
        let control = snapshot
            .find(Selector::new(role, name))?
            .ok_or("the control is registered")?;
        Ok(control.actions.iter().map(|kind| kind.name()).collect())
    };
    assert_eq!(kinds(Role::Pane, "Inbox")?, ["focus", "toggle", "close"]);
    assert_eq!(
        kinds(Role::Splitter, "Preview and Notes")?,
        ["focus", "resize"]
    );
    let mut harness = harness;
    assert!(matches!(
        act(&mut harness, Role::Pane, "Inbox", Action::Resize(1)),
        Err(ActError::Unsupported(_))
    ));
    assert!(matches!(
        act(
            &mut harness,
            Role::Splitter,
            "Inbox and Preview",
            Action::Close
        ),
        Err(ActError::Unsupported(_))
    ));
    Ok(())
}

#[test]
fn a_guard_sees_the_reason_and_a_refusal_leaves_the_split_alone() -> Test {
    let mut harness = mount(true);
    harness.component_mut().refuse = Some(ChangeReason::Resize);
    let before = harness.component().tree.clone();
    act(
        &mut harness,
        Role::Splitter,
        "Inbox and Preview",
        Action::Resize(3),
    )?;
    assert_eq!(harness.component().tree, before);
    assert!(harness.component().outcomes[0].is_canceled());

    harness.component_mut().refuse = Some(ChangeReason::Remove);
    act(&mut harness, Role::Pane, "Preview", Action::Close)?;
    assert_eq!(harness.component().tree, before);
    act(&mut harness, Role::Pane, "Notes", Action::Toggle)?;
    assert_eq!(harness.component().tree.zoomed(), Some(NOTES));
    assert_eq!(
        harness.component().seen,
        [
            ChangeReason::Resize,
            ChangeReason::Remove,
            ChangeReason::Toggle
        ]
    );
    Ok(())
}

#[test]
fn a_split_that_registers_nothing_gives_an_agent_nothing_to_find() {
    let mut harness = mount(false);
    assert!(matches!(
        act(&mut harness, Role::Pane, "Inbox", Action::Toggle),
        Err(ActError::NotFound)
    ));
    assert!(matches!(
        act(
            &mut harness,
            Role::Splitter,
            "Inbox and Preview",
            Action::Resize(1)
        ),
        Err(ActError::NotFound)
    ));
}
