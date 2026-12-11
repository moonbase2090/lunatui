// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]
#![cfg(all(feature = "popover", feature = "notification-center"))]

use std::error::Error;
use std::time::Duration;

use lunatui_core::{ClusterTable, Grid, Rect, Size};
use lunatui_runtime::{
    AccessibilityRole as Role, ActError, ActWith, Action, ActionKind, Agent, ChangeReason,
    ChangeSource, FocusManager, HitId, HitMap, LayerStack, Outcome, Request, Selector,
};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{
    ItemControls, NotificationCenter, NotificationId, NotificationLog, Paragraph, Popover,
    PopoverState, Popup, PopupState, RenderCx, ToastId, ToastKind, ToastScope, ToastStack, Widget,
    WidgetState,
};

const SCREEN: Rect = Rect::new(0, 0, 40, 12);

fn draw(render: impl FnOnce(&mut RenderCx<'_>)) -> HitMap {
    let mut grid = Grid::new(SCREEN.width, SCREEN.height);
    let mut clusters = ClusterTable::new();
    let theme = Theme::builtin(Variant::Dark);
    let mut hits = HitMap::new();
    render(&mut RenderCx::new(&mut grid, &mut clusters, &theme).hit_map(&mut hits));
    hits
}

fn request(
    map: &HitMap,
    selector: Selector<'_>,
    action: Action,
) -> Result<Request, Box<dyn Error>> {
    let mut agent = Agent::new();
    agent.act(map, selector, action)?;
    Ok(agent.take().ok_or("request was not queued")?)
}

fn popup_hits(state: &mut PopupState) -> HitMap {
    let panel = Popup::new(Paragraph::new("Build in progress"))
        .title("Inspector")
        .size(Size::new(18, 3))
        .control(HitId(5), None, 0)
        .position(state);
    panel.sync(SCREEN, state);
    draw(|cx| panel.render(SCREEN, cx))
}

#[test]
fn a_named_popup_moves_and_resets_with_the_same_bounds_as_a_pointer_drag()
-> Result<(), Box<dyn Error>> {
    let mut state = PopupState::new();
    let selector = Selector::new(Role::Popup, "Inspector");
    let hits = popup_hits(&mut state);
    assert_eq!(hits.pick(10, 3), Some(HitId(5)));
    let start = state.area().ok_or("popup was drawn")?;
    let move_request = request(
        &hits,
        selector,
        Action::MoveBy {
            columns: i32::MAX,
            rows: i32::MIN,
        },
    )?;
    assert_eq!(
        move_request
            .apply(&mut state, move_request.context())
            .value(),
        Some(&Outcome::Changed)
    );
    let hits = popup_hits(&mut state);
    assert_eq!(hits.pick(39, 0), Some(HitId(5)));
    assert_eq!(hits.pick(39, 5), None);
    assert_eq!(state.area(), Some(Rect::new(20, 0, 20, 5)));
    let mut pointer = PopupState::new();
    popup_hits(&mut pointer);
    assert!(pointer.press(start.x, start.y));
    pointer.drag(u16::MAX, 0);
    pointer.release();
    popup_hits(&mut pointer);
    assert_eq!(state.area(), pointer.area());

    let reset = request(&hits, selector, Action::Reset)?;
    let _ = reset.apply(&mut state, reset.context());
    popup_hits(&mut state);
    assert_eq!(state.area(), Some(start));
    Ok(())
}

#[test]
fn a_named_popover_dismisses_its_own_layer_and_restores_anchor_focus() -> Result<(), Box<dyn Error>>
{
    let mut state = PopoverState::new();
    let mut layers = LayerStack::new();
    let mut focus = FocusManager::new();
    let opener = HitId(1);
    let control = HitId(2);
    let anchor = Rect::new(1, 1, 8, 1);
    state.open(&mut layers, anchor, Some(opener));
    let layer = state.layer().ok_or("open layer")?;
    let panel = Popover::new(Paragraph::new("Show archived items"), anchor)
        .title("Filters")
        .size(Size::new(20, 1))
        .control(control, layer, layers.z(layer).ok_or("layer depth")?);
    let panel_area = panel.area(SCREEN).ok_or("panel fits")?;
    state.place(&mut layers, Some(panel_area));
    focus.register(opener, anchor);
    focus.register(control, panel_area);
    focus.focus(control);
    let hits = draw(|cx| panel.render(SCREEN, cx));
    let selector = Selector::new(Role::Popover, "Filters").layer(Some(layer));
    let action = request(&hits, selector, Action::Dismiss)?;
    let mut veto = |details: &mut lunatui_runtime::ChangeDetails| details.cancel = true;
    let canceled = state.act(
        &mut layers,
        &mut focus,
        &action.action,
        action.context().guard(&mut veto),
    );
    assert!(canceled.is_canceled());
    assert_eq!(focus.focused(), Some(control));
    assert_eq!(state.layer(), Some(layer));
    let closed = state.act(&mut layers, &mut focus, &action.action, action.context());
    let details = closed.details().ok_or("agent dismissal recorded")?;
    assert_eq!(details.source(), ChangeSource::Agent);
    assert_eq!(details.reason(), ChangeReason::Close(layer));
    assert_eq!(focus.focused(), Some(opener));
    assert!(layers.get(layer).is_none());
    assert!(!state.is_open());

    let no_room = draw(|cx| panel.render(Rect::new(0, 0, 2, 2), cx));
    assert_eq!(Agent::snapshot(&no_room, None).controls(), []);
    Ok(())
}

#[test]
fn toast_actions_target_visible_stable_ids_and_ignore_an_expired_request()
-> Result<(), Box<dyn Error>> {
    let mut stack = ToastStack::new();
    let now = Duration::ZERO;
    let later = Duration::from_secs(1);
    let first = stack.push(
        now,
        Some(later),
        ToastScope::Status,
        ToastKind::Info,
        "Build ready",
    );
    let second = stack.push(
        now,
        None,
        ToastScope::Pane(1),
        ToastKind::Info,
        "Build ready",
    );
    let off_screen = stack.push(now, None, ToastScope::Pane(2), ToastKind::Info, "Hidden");
    let rows = ItemControls::new(HitId(10));
    let render = |stack: &ToastStack, now| {
        draw(|cx| stack.render_named(now, SCREEN, |id| (id == 1).then_some(SCREEN), rows, cx))
    };
    let hits = render(&stack, now);
    let snapshot = Agent::snapshot(&hits, None);
    assert_eq!(snapshot.controls().len(), 2);
    assert_eq!(hits.pick(39, 11), Some(HitId(10)));
    let toast = Selector::new(Role::Toast, "Build ready (0)");
    assert_eq!(
        snapshot
            .find(toast)?
            .ok_or("control is not visible")?
            .actions,
        [ActionKind::Dismiss]
    );
    let expired = request(&hits, toast, Action::Dismiss)?;
    let applied = expired.apply(
        &mut ActWith(|action: &Action| stack.act(later, ToastId(expired.id.0 - 10), action)),
        expired.context(),
    );
    assert_eq!(applied.value(), Some(&Outcome::Ignored));
    assert_eq!(stack.expire(later), [first]);

    let hits = render(&stack, later);
    assert_eq!(hits.pick(39, 11), Some(HitId(11)));
    let dismiss = request(
        &hits,
        Selector::new(Role::Toast, "Build ready (1)"),
        Action::Dismiss,
    )?;
    let applied = dismiss.apply(
        &mut ActWith(|action: &Action| stack.act(later, ToastId(dismiss.id.0 - 10), action)),
        dismiss.context(),
    );
    assert_eq!(applied.value(), Some(&Outcome::Dismissed));
    assert!(stack.get(second).is_none());
    assert!(stack.get(off_screen).is_some());
    assert_eq!(Agent::snapshot(&render(&stack, later), None).controls(), []);
    Ok(())
}

#[test]
fn notification_actions_scroll_mark_read_and_dismiss_without_reusing_row_ids()
-> Result<(), Box<dyn Error>> {
    let mut log = NotificationLog::new(10);
    let old = log.push(ToastKind::Info, "Deploy succeeded", "09:15");
    let middle = log.push(ToastKind::Success, "Index ready", "09:20");
    let new = log.push(ToastKind::Info, "Deploy succeeded", "09:25");
    let mut selected = None;
    let area = Rect::new(0, 0, 40, 3);
    let render = |log: &NotificationLog, selected, state| {
        draw(|cx| {
            NotificationCenter::new(log)
                .controls(HitId(20), ItemControls::new(HitId(30)))
                .selected(selected)
                .state(state)
                .render(area, cx);
        })
    };
    let hits = render(&log, selected, WidgetState::Normal);
    let hidden = Selector::new(Role::Notification, "Deploy succeeded (0)");
    let current = Selector::new(Role::Notification, "Deploy succeeded (2)");
    let mut agent = Agent::new();
    assert!(matches!(
        agent.act(&hits, hidden, Action::Activate),
        Err(ActError::NotFound)
    ));
    assert_eq!(
        Agent::snapshot(&hits, None)
            .find(current)?
            .ok_or("control is not visible")?
            .id,
        HitId(32)
    );
    let scroll = request(
        &hits,
        Selector::new(Role::List, "Notifications"),
        Action::Scroll(2),
    )?;
    let _ = scroll.apply(
        &mut ActWith(|action: &Action| log.act(&mut selected, None, action)),
        scroll.context(),
    );
    let hits = render(&log, selected, WidgetState::Normal);
    let read = request(&hits, hidden, Action::Activate)?;
    let _ = read.apply(
        &mut ActWith(|action: &Action| {
            log.act(&mut selected, Some(NotificationId(read.id.0 - 30)), action)
        }),
        read.context(),
    );
    assert!(log.get(old).ok_or("old entry")?.read());
    assert!(!log.get(new).ok_or("new entry")?.read());
    let disabled = render(&log, selected, WidgetState::Disabled);
    assert!(matches!(
        agent.act(&disabled, hidden, Action::Dismiss),
        Err(ActError::Disabled)
    ));

    let hits = render(&log, selected, WidgetState::Normal);
    let snapshot = Agent::snapshot(&hits, None);
    assert_eq!(
        snapshot
            .find(hidden)?
            .ok_or("control is not visible")?
            .checked,
        Some(true)
    );
    let remove = request(
        &hits,
        Selector::new(Role::Notification, "Index ready (1)"),
        Action::Dismiss,
    )?;
    let _ = remove.apply(
        &mut ActWith(|action: &Action| {
            log.act(
                &mut selected,
                Some(NotificationId(remove.id.0 - 30)),
                action,
            )
        }),
        remove.context(),
    );
    assert!(log.get(middle).is_none());
    assert_eq!(selected, Some(1));
    assert_eq!(
        render(&log, selected, WidgetState::Normal).pick(38, 2),
        Some(HitId(30))
    );
    log.clear();
    let empty = render(&log, None, WidgetState::Normal);
    let snapshot = Agent::snapshot(&empty, None);
    assert_eq!(snapshot.controls().len(), 1);
    assert_eq!(
        snapshot.controls()[0].scroll.map(|view| view.total),
        Some(0)
    );
    Ok(())
}
