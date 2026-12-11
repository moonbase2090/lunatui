// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_runtime::{
    AccessibilityRole as Role, ActError, Action, ActionKind, Agent, Change, ChangeContext,
    ChangeDetails, ChangeSource, FocusManager, HitId, HitMap, LayerStack, Selector,
};
use lunatui_term::{Event, KeyCode, KeyEvent, MouseButton, MouseEvent, MouseKind};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{
    Dialog, DialogAct, DialogControl, DialogFocus, DialogKind, DialogOutcome, DialogState,
    ItemControls, RenderCx, Widget,
};

const SCREEN: Rect = Rect::new(0, 0, 44, 14);
const LIST: HitId = HitId(2);
const FIRST: u32 = 100;
const TEXT: &str = "draft";

type Test = Result<(), Box<dyn std::error::Error>>;

struct Screen {
    layers: LayerStack,
    focus: FocusManager,
    state: DialogState,
    kind: DialogKind,
    destructive: bool,
    agent: Agent,
    hits: HitMap,
    answers: Vec<DialogOutcome>,
    texts: Vec<String>,
    veto: bool,
}

impl Screen {
    fn open(kind: DialogKind, destructive: bool) -> Self {
        let mut screen = Self {
            layers: LayerStack::new(),
            focus: FocusManager::new(),
            state: DialogState::new(),
            kind,
            destructive,
            agent: Agent::new(),
            hits: HitMap::new(),
            answers: Vec::new(),
            texts: Vec::new(),
            veto: false,
        };
        screen.frame();
        screen.focus.focus(LIST);
        screen
            .state
            .open(kind, &mut screen.layers, screen.focus.focused());
        screen.frame();
        screen
    }

    fn dialog(&self) -> Dialog<'static> {
        let dialog = match self.kind {
            DialogKind::Alert => Dialog::alert("Heads up", "The build finished."),
            DialogKind::Prompt => Dialog::prompt("Rename", "Enter the new name.", TEXT, 5),
            _ => Dialog::confirm("Delete branch", "Its 3 unmerged commits will be lost."),
        };
        let dialog = if self.destructive {
            dialog.confirm_label("Delete").destructive(true)
        } else {
            dialog
        };
        dialog
            .width(36)
            .state(&self.state)
            .controls(ItemControls::new(HitId(FIRST)).layer(self.state.layer()))
    }

    fn frame(&mut self) {
        let theme = Theme::builtin(Variant::Dark);
        if self.state.is_open() {
            let panel = self.dialog().area(SCREEN);
            self.state.place(&mut self.layers, panel);
        }
        let base = vec![(LIST, Rect::new(0, 0, 44, 14))];
        self.focus.sync(self.layers.focus_entries(base));
        let mut grid = Grid::new(SCREEN.width, SCREEN.height);
        let mut clusters = ClusterTable::new();
        self.hits = HitMap::new();
        let dialog = self.dialog();
        let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme).hit_map(&mut self.hits);
        if self.state.is_open() {
            dialog.render(SCREEN, &mut cx);
        }
    }

    fn answered(&mut self, outcome: Option<DialogOutcome>) {
        self.answers.extend(outcome);
    }

    fn esc(&mut self) {
        let event = Event::Key(KeyEvent::press(KeyCode::Esc));
        let route = self.layers.handle(&event, &mut self.focus);
        let closed = self.state.sync(&self.layers, &route).into_value();
        self.answered(closed.map(|closed| closed.outcome()));
        self.frame();
    }

    fn tab(&mut self, forward: bool) {
        if forward {
            self.state.next();
        } else {
            self.state.previous();
        }
        self.frame();
    }

    fn enter(&mut self) {
        let closed = self
            .state
            .activate(&mut self.layers, &mut self.focus)
            .into_value();
        self.answered(closed.map(|closed| closed.outcome()));
        self.frame();
    }

    fn press(&mut self, focus: DialogFocus) -> Result<(), &'static str> {
        let panel = self.dialog().area(SCREEN);
        let (column, row) = (panel.y..panel.y + panel.height)
            .flat_map(|row| (panel.x..panel.x + panel.width).map(move |column| (column, row)))
            .find(|(column, row)| self.dialog().control_at(SCREEN, *column, *row) == Some(focus))
            .ok_or("the control is drawn")?;
        let event = Event::Mouse(MouseEvent::new(
            MouseKind::Down(MouseButton::Left),
            column,
            row,
        ));
        let route = self.layers.handle(&event, &mut self.focus);
        if route.delivers() {
            let target = self.dialog().control_at(SCREEN, column, row);
            let closed = self
                .state
                .click(target, &mut self.layers, &mut self.focus)
                .into_value()
                .flatten();
            self.answered(closed.map(|closed| closed.outcome()));
        }
        self.frame();
        Ok(())
    }

    fn selector<'a>(&self, role: Role, name: &'a str) -> Selector<'a> {
        Selector::new(role, name).layer(self.state.layer())
    }

    fn ask(&mut self, role: Role, name: &str, action: Action) -> Result<(), ActError> {
        let selector = self.selector(role, name);
        self.agent.act(&self.hits, selector, action)?;
        self.serve();
        Ok(())
    }

    fn serve(&mut self) {
        while let Some(request) = self.agent.take() {
            let Some(control) = request
                .id
                .0
                .checked_sub(FIRST)
                .and_then(|index| DialogControl::from_index(usize::try_from(index).ok()?))
            else {
                continue;
            };
            let veto = self.veto;
            let mut guard = |details: &mut ChangeDetails| details.cancel = veto;
            let context = ChangeContext::new(ChangeSource::Agent).guard(&mut guard);
            let change = self.state.act(
                control,
                &request.action,
                &mut self.layers,
                &mut self.focus,
                context,
            );
            match change.into_value() {
                Some(DialogAct::Answered(closed)) => self.answers.push(closed.outcome()),
                Some(DialogAct::Text(text)) => self.texts.push(text),
                _ => {}
            }
        }
        self.frame();
    }

    fn view(&self) -> (bool, DialogFocus, usize, Option<HitId>, Vec<DialogOutcome>) {
        (
            self.state.is_open(),
            self.state.focus(),
            self.layers.len(),
            self.focus.focused(),
            self.answers.clone(),
        )
    }
}

#[test]
fn an_open_confirm_registers_its_panel_and_buttons_with_names_roles_and_actions() -> Test {
    let screen = Screen::open(DialogKind::Confirm, true);
    let snapshot = Agent::snapshot(&screen.hits, None);
    let panel = snapshot
        .find(Selector::new(Role::Dialog, "Delete branch").layer(screen.state.layer()))
        .map_err(|_| "one panel")?
        .ok_or("the panel is registered")?;
    assert_eq!(panel.value.as_deref(), Some("confirm"));
    assert_eq!(panel.id, HitId(FIRST));
    let actions: Vec<_> = panel.actions.iter().map(|kind| kind.name()).collect();
    assert_eq!(actions, ["dismiss"]);
    let confirm = snapshot
        .find(Selector::new(Role::Button, "Delete").layer(screen.state.layer()))
        .map_err(|_| "one button")?
        .ok_or("the confirm button is registered")?;
    assert!(confirm.destructive, "a destructive confirm is marked");
    let cancel = snapshot
        .find(Selector::new(Role::Button, "Cancel").layer(screen.state.layer()))
        .map_err(|_| "one button")?
        .ok_or("the cancel button is registered")?;
    assert!(!cancel.destructive);
    assert!(
        snapshot
            .find(Selector::new(Role::TextInput, "Delete branch").layer(screen.state.layer()))
            .map_err(|_| "at most one")?
            .is_none(),
        "a confirmation has no field"
    );
    assert_eq!(cancel.actions, [ActionKind::Focus, ActionKind::Activate]);
    Ok(())
}

#[test]
fn the_dialog_panel_rejects_focus_without_moving_it() {
    let mut screen = Screen::open(DialogKind::Confirm, false);
    let before = screen.view();
    assert!(matches!(
        screen.ask(Role::Dialog, "Delete branch", Action::Focus),
        Err(ActError::Unsupported(ActionKind::Focus))
    ));
    assert_eq!(screen.view(), before);
}

#[test]
fn a_closed_dialog_registers_nothing() {
    let mut screen = Screen::open(DialogKind::Confirm, false);
    screen.esc();
    assert!(screen.hits.controls().next().is_none());
}

#[test]
fn an_alert_has_a_panel_and_one_button_and_a_prompt_adds_its_field() -> Test {
    let alert = Screen::open(DialogKind::Alert, false);
    let snapshot = Agent::snapshot(&alert.hits, None);
    assert_eq!(snapshot.controls().len(), 2);
    assert!(
        snapshot
            .find(Selector::new(Role::Button, "OK").layer(alert.state.layer()))
            .map_err(|_| "one")?
            .is_some()
    );

    let prompt = Screen::open(DialogKind::Prompt, false);
    let snapshot = Agent::snapshot(&prompt.hits, None);
    let field = snapshot
        .find(Selector::new(Role::TextInput, "Rename").layer(prompt.state.layer()))
        .map_err(|_| "one")?
        .ok_or("the field is registered")?;
    assert_eq!(field.value.as_deref(), Some(TEXT));
    assert_eq!(snapshot.controls().len(), 4);
    Ok(())
}

#[test]
fn confirm_cancel_and_dismiss_reach_the_same_state_by_pointer_keys_and_agent() -> Test {
    let mut pointer = Screen::open(DialogKind::Confirm, false);
    pointer.press(DialogFocus::Confirm)?;
    let mut keys = Screen::open(DialogKind::Confirm, false);
    keys.enter();
    let mut agent = Screen::open(DialogKind::Confirm, false);
    agent.ask(Role::Button, "OK", Action::Activate)?;
    assert_eq!(pointer.view(), keys.view());
    assert_eq!(pointer.view(), agent.view());
    assert_eq!(agent.answers, vec![DialogOutcome::Confirmed]);
    assert!(!agent.state.is_open() && agent.layers.is_empty());
    assert_eq!(
        agent.focus.focused(),
        Some(LIST),
        "focus goes back to the opener"
    );

    let mut pointer = Screen::open(DialogKind::Confirm, false);
    pointer.press(DialogFocus::Cancel)?;
    let mut keys = Screen::open(DialogKind::Confirm, false);
    keys.tab(false);
    keys.enter();
    let mut agent = Screen::open(DialogKind::Confirm, false);
    agent.ask(Role::Button, "Cancel", Action::Activate)?;
    assert_eq!(pointer.view(), keys.view());
    assert_eq!(pointer.view(), agent.view());
    assert_eq!(agent.answers, vec![DialogOutcome::Cancelled]);

    let mut keys = Screen::open(DialogKind::Confirm, false);
    keys.esc();
    let mut agent = Screen::open(DialogKind::Confirm, false);
    agent.ask(Role::Dialog, "Delete branch", Action::Dismiss)?;
    assert_eq!(keys.view(), agent.view());
    assert_eq!(agent.answers, vec![DialogOutcome::Cancelled]);
    assert_eq!(agent.focus.focused(), Some(LIST));
    Ok(())
}

#[test]
fn focus_moves_by_tab_pointer_and_agent_to_the_same_button() -> Test {
    let mut keys = Screen::open(DialogKind::Confirm, false);
    keys.tab(false);
    let mut agent = Screen::open(DialogKind::Confirm, false);
    agent.ask(Role::Button, "Cancel", Action::Focus)?;
    assert_eq!(keys.state.focus(), DialogFocus::Cancel);
    assert_eq!(agent.state.focus(), DialogFocus::Cancel);
    assert_eq!(agent.state.focused_control(), Some(DialogControl::Cancel));
    assert!(agent.state.is_open(), "moving focus does not answer");
    agent.ask(Role::Button, "OK", Action::Focus)?;
    keys.tab(true);
    assert_eq!(keys.state.focus(), agent.state.focus());

    let mut prompt = Screen::open(DialogKind::Prompt, false);
    prompt.tab(true);
    assert_eq!(prompt.state.focus(), DialogFocus::Cancel);
    prompt.ask(Role::TextInput, "Rename", Action::Focus)?;
    assert_eq!(prompt.state.focus(), DialogFocus::Input);
    Ok(())
}

#[test]
fn an_agent_sets_the_prompt_text_and_enter_in_the_field_confirms() -> Test {
    let mut screen = Screen::open(DialogKind::Prompt, false);
    screen.tab(true);
    assert_eq!(screen.state.focus(), DialogFocus::Cancel);
    screen.ask(Role::TextInput, "Rename", Action::SetValue("final".into()))?;
    assert_eq!(screen.texts, vec!["final".to_string()]);
    assert_eq!(
        screen.state.focus(),
        DialogFocus::Input,
        "typing focuses the field"
    );
    assert!(screen.state.is_open(), "setting text does not answer");
    screen.ask(Role::Button, "OK", Action::Activate)?;
    assert_eq!(screen.answers, vec![DialogOutcome::Confirmed]);
    Ok(())
}

#[test]
fn a_destructive_confirm_waits_for_the_app_and_only_a_confirmed_request_acts() -> Test {
    let mut screen = Screen::open(DialogKind::Confirm, true);
    let held = screen.ask(Role::Button, "Delete", Action::Activate);
    let Err(ActError::NeedsConfirmation(id)) = held else {
        return Err(format!("expected a held request, got {held:?}").into());
    };
    assert!(screen.state.is_open());
    assert!(screen.answers.is_empty(), "nothing was performed");
    assert_eq!(screen.agent.awaiting().len(), 1);

    assert!(screen.agent.decline(id));
    screen.serve();
    assert!(screen.state.is_open() && screen.answers.is_empty());

    let held = screen.ask(Role::Button, "Delete", Action::Activate);
    let Err(ActError::NeedsConfirmation(id)) = held else {
        return Err(format!("expected a held request, got {held:?}").into());
    };
    screen.agent.confirm(&screen.hits, id)?;
    screen.serve();
    assert_eq!(screen.answers, vec![DialogOutcome::Confirmed]);
    assert!(!screen.state.is_open());

    let mut screen = Screen::open(DialogKind::Confirm, true);
    screen.ask(Role::Button, "Cancel", Action::Activate)?;
    assert_eq!(screen.answers, vec![DialogOutcome::Cancelled]);
    let mut screen = Screen::open(DialogKind::Confirm, true);
    screen.ask(Role::Dialog, "Delete branch", Action::Dismiss)?;
    assert_eq!(screen.answers, vec![DialogOutcome::Cancelled]);
    Ok(())
}

#[test]
fn a_policy_veto_leaves_the_dialog_open_with_its_focus_and_layer() -> Test {
    let mut screen = Screen::open(DialogKind::Confirm, false);
    let before = screen.view();
    screen.veto = true;
    screen.ask(Role::Button, "OK", Action::Activate)?;
    screen.ask(Role::Button, "Cancel", Action::Focus)?;
    screen.ask(Role::Dialog, "Delete branch", Action::Dismiss)?;
    assert_eq!(screen.view(), before);
    screen.veto = false;
    screen.ask(Role::Button, "Cancel", Action::Focus)?;
    assert_eq!(screen.state.focus(), DialogFocus::Cancel);
    Ok(())
}

#[test]
fn actions_a_control_does_not_take_are_refused_or_ignored() {
    let mut screen = Screen::open(DialogKind::Confirm, false);
    for (role, name, action) in [
        (Role::Button, "OK", Action::Dismiss),
        (Role::Button, "OK", Action::SetValue("x".into())),
        (Role::Dialog, "Delete branch", Action::Activate),
    ] {
        let result = screen.ask(role, name, action);
        assert!(
            matches!(result, Err(ActError::Unsupported(_))),
            "{result:?}"
        );
    }
    assert!(screen.state.is_open() && screen.answers.is_empty());

    let (mut layers, mut focus) = (LayerStack::new(), FocusManager::new());
    let mut alert = DialogState::new();
    alert.open(DialogKind::Alert, &mut layers, None);
    let ignored = alert.act(
        DialogControl::Cancel,
        &Action::Activate,
        &mut layers,
        &mut focus,
        ChangeContext::new(ChangeSource::Agent),
    );
    assert_eq!(
        ignored,
        Change::<DialogAct>::ignored(),
        "an alert has no cancel button"
    );
    let ignored = alert.act(
        DialogControl::Field,
        &Action::SetValue("x".into()),
        &mut layers,
        &mut focus,
        ChangeContext::new(ChangeSource::Agent),
    );
    assert_eq!(
        ignored,
        Change::<DialogAct>::ignored(),
        "an alert has no field"
    );

    let mut closed = DialogState::new();
    let ignored = closed.act(
        DialogControl::Confirm,
        &Action::Activate,
        &mut layers,
        &mut focus,
        ChangeContext::new(ChangeSource::Agent),
    );
    assert_eq!(
        ignored,
        Change::<DialogAct>::ignored(),
        "a closed dialog takes nothing"
    );
}

#[test]
fn control_indexes_round_trip() {
    for control in [
        DialogControl::Panel,
        DialogControl::Field,
        DialogControl::Cancel,
        DialogControl::Confirm,
    ] {
        assert_eq!(DialogControl::from_index(control.index()), Some(control));
    }
    assert_eq!(DialogControl::from_index(4), None);
}
