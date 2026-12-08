// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![cfg(feature = "app")]
#![doc = include_str!("../README.md")]

use std::error::Error;

use lunatui_core::Rect;
use lunatui_runtime::{
    AccessibilityRole as Role, Act, ActError, Action, ActionKind, Agent, ControlMetadata,
    ControlQuery, ControlRange, ControlValue, HitId, HitMap, Outcome, ScrollPosition, Selector,
};

fn reading(value: Option<&ControlValue>) -> Option<i64> {
    value?.range.map(|range| range.now)
}

fn first_row(value: Option<&ControlValue>) -> Option<usize> {
    value?.scroll.map(|scroll| scroll.offset)
}

fn frame(scroll: ScrollPosition, percent: i64) -> HitMap {
    let mut hits = HitMap::new();
    hits.push_control(
        HitId(1),
        Rect::new(0, 0, 40, 5),
        0,
        ControlMetadata::new("Build log", Role::Log).scroll(scroll),
    );
    hits.push_control(
        HitId(2),
        Rect::new(0, 6, 20, 1),
        0,
        ControlMetadata::new("Disk", Role::Meter).range(ControlRange::new(0, 100, percent)),
    );
    hits.push_control(
        HitId(3),
        Rect::new(0, 8, 12, 3),
        0,
        ControlMetadata::new("Uptime", Role::Text).value("12:04"),
    );
    hits
}

#[test]
fn a_scrollable_control_lists_scroll_and_a_read_only_one_lists_nothing() {
    let snapshot = Agent::snapshot(&frame(ScrollPosition::new(0, 5, 40), 70), None);
    let actions: Vec<_> = snapshot
        .controls()
        .iter()
        .map(|control| (control.role, control.actions.clone()))
        .collect();
    assert_eq!(
        actions,
        vec![
            (Role::Log, vec![ActionKind::Focus, ActionKind::Scroll]),
            (Role::Meter, Vec::new()),
            (Role::Text, Vec::new()),
        ]
    );
    let mut hits = HitMap::new();
    hits.push_control(
        HitId(1),
        Rect::new(0, 0, 30, 6),
        0,
        ControlMetadata::new("Results", Role::Table).scroll(ScrollPosition::new(0, 5, 9)),
    );
    let table = Agent::snapshot(&hits, None);
    assert_eq!(
        table.controls()[0].actions,
        vec![ActionKind::Focus, ActionKind::Scroll]
    );
}

#[test]
fn the_snapshot_carries_the_reading_the_scroll_position_and_the_text() -> Result<(), Box<dyn Error>>
{
    let snapshot = Agent::snapshot(&frame(ScrollPosition::new(12, 5, 40), 70), None);
    let mut json = Vec::new();
    snapshot.write_json(&mut json)?;
    let json = String::from_utf8(json)?;
    assert!(
        json.contains("\"range\":{\"min\":0,\"max\":100,\"now\":70}"),
        "{json}"
    );
    assert!(
        json.contains("\"scroll\":{\"offset\":12,\"visible\":5,\"total\":40}"),
        "{json}"
    );
    assert!(
        json.contains("\"role\":\"text\",\"value\":\"12:04\""),
        "{json}"
    );
    assert!(
        json.contains("\"role\":\"text\"") && json.contains("\"range\":null,\"scroll\":null}"),
        "{json}"
    );
    Ok(())
}

#[test]
fn an_agent_scrolls_a_log_and_the_state_it_drives_ends_up_where_a_person_would_leave_it()
-> Result<(), Box<dyn Error>> {
    let hits = frame(ScrollPosition::new(0, 5, 40), 70);
    let mut agent = Agent::default();
    let selector = Selector::new(Role::Log, "Build log");
    agent.act(&hits, selector, Action::Scroll(12))?;
    let request = agent.take().ok_or("a queued request")?;
    assert_eq!(request.id, HitId(1));
    assert_eq!(request.action, Action::Scroll(12));
    let mut view = ScrollPosition::new(0, 5, 40);
    assert!(request.apply(&mut view, request.context()).is_taken());
    assert_eq!((view.offset, view.visible, view.total), (12, 5, 40));
    assert_eq!(view.act(&Action::Scroll(-4)), Outcome::Changed);
    assert_eq!(view.offset, 8);
    assert_eq!(view.act(&Action::Scroll(1000)), Outcome::Changed);
    assert_eq!(view.offset, 35, "stops where the last row fills the view");
    assert_eq!(view.act(&Action::Scroll(1)), Outcome::Handled);
    assert_eq!(view.act(&Action::Scroll(-1000)), Outcome::Changed);
    assert_eq!(view.offset, 0);
    assert_eq!(view.act(&Action::Scroll(-1)), Outcome::Handled);
    assert_eq!(view.act(&Action::Toggle), Outcome::Ignored);
    Ok(())
}

#[test]
fn scroll_is_refused_by_a_control_that_does_not_scroll_and_by_a_disabled_one() {
    let mut hits = frame(ScrollPosition::new(0, 5, 40), 70);
    hits.push_control(
        HitId(4),
        Rect::new(0, 12, 40, 5),
        0,
        ControlMetadata::new("Archive", Role::Log)
            .scroll(ScrollPosition::new(0, 5, 40))
            .disabled(true),
    );
    let mut agent = Agent::default();
    assert!(matches!(
        agent.act(&hits, Selector::new(Role::Meter, "Disk"), Action::Scroll(1)),
        Err(ActError::Unsupported(ActionKind::Scroll))
    ));
    assert!(matches!(
        agent.act(
            &hits,
            Selector::new(Role::Text, "Uptime"),
            Action::Scroll(1)
        ),
        Err(ActError::Unsupported(ActionKind::Scroll))
    ));
    assert!(matches!(
        agent.act(
            &hits,
            Selector::new(Role::Log, "Archive"),
            Action::Scroll(1)
        ),
        Err(ActError::Disabled)
    ));
}

#[test]
fn a_subscription_reports_a_new_reading_and_a_moved_view() {
    let mut meters = Agent::subscribe(ControlQuery::kind(Role::Meter));
    assert_eq!(
        meters.observe(&frame(ScrollPosition::new(0, 5, 40), 70), None),
        Vec::new()
    );
    let changes = meters.observe(&frame(ScrollPosition::new(0, 5, 40), 85), None);
    assert_eq!(changes.len(), 1);
    assert_eq!(reading(changes[0].previous.as_ref()), Some(70));
    assert_eq!(reading(changes[0].current.as_ref()), Some(85));

    let mut logs = Agent::subscribe(ControlQuery::kind(Role::Log));
    assert_eq!(
        logs.observe(&frame(ScrollPosition::new(0, 5, 40), 70), None),
        Vec::new()
    );
    let changes = logs.observe(&frame(ScrollPosition::new(9, 5, 40), 70), None);
    assert_eq!(changes.len(), 1);
    assert_eq!(first_row(changes[0].current.as_ref()), Some(9));
    assert_eq!(
        logs.observe(&frame(ScrollPosition::new(9, 5, 40), 70), None),
        Vec::new()
    );
}

#[test]
fn bounds_hold_whatever_the_application_reports() {
    let range = ControlRange::new(10, 5, 99);
    assert_eq!((range.min, range.max, range.now), (10, 10, 10));
    let range = ControlRange::new(0, 100, -3);
    assert_eq!(range.now, 0);
    let view = ScrollPosition::new(50, 5, 8);
    assert_eq!(view.offset, 3);
    let view = ScrollPosition::new(2, 10, 4);
    assert_eq!(
        view.offset, 0,
        "content shorter than the view never scrolls"
    );
}

#[test]
fn the_accessibility_export_leaves_out_the_reading_the_scroll_position_and_the_text()
-> Result<(), Box<dyn Error>> {
    let hits = frame(ScrollPosition::new(12, 5, 40), 70);
    let mut json = Vec::new();
    hits.write_accessibility_json(&mut json, None)?;
    let json = String::from_utf8(json)?;
    for hidden in ["12:04", "\"now\"", "\"offset\"", "\"total\""] {
        assert!(!json.contains(hidden), "{hidden} leaked: {json}");
    }
    assert!(json.contains("\"role\":\"log\""), "{json}");
    assert!(json.contains("\"role\":\"meter\""), "{json}");
    assert!(json.contains("\"role\":\"text\""), "{json}");
    Ok(())
}

#[test]
fn a_tab_can_be_asked_to_move_and_a_change_guard_sees_a_reorder() -> Result<(), Box<dyn Error>> {
    use lunatui_runtime::ChangeReason;
    let mut hits = HitMap::new();
    hits.push_control(
        HitId(1),
        Rect::new(0, 0, 6, 1),
        0,
        ControlMetadata::new("Inbox", Role::Tab),
    );
    let snapshot = Agent::snapshot(&hits, None);
    assert_eq!(
        snapshot.controls()[0].actions,
        vec![ActionKind::Focus, ActionKind::Select, ActionKind::Move]
    );
    let mut agent = Agent::default();
    agent.act(&hits, Selector::new(Role::Tab, "Inbox"), Action::Move(-1))?;
    let request = agent.take().ok_or("a queued request")?;
    assert_eq!(request.action, Action::Move(-1));
    assert_eq!(request.action.reason(), ChangeReason::Reorder);
    assert!(matches!(
        agent.act(
            &frame(ScrollPosition::new(0, 5, 40), 70),
            Selector::new(Role::Log, "Build log"),
            Action::Move(1)
        ),
        Err(ActError::Unsupported(ActionKind::Move))
    ));
    Ok(())
}

#[test]
fn a_chart_takes_no_action_and_a_heatmap_takes_focus_and_a_cell() {
    let mut hits = HitMap::new();
    hits.push_control(
        HitId(1),
        Rect::new(0, 0, 20, 4),
        0,
        ControlMetadata::new("Requests", Role::Chart)
            .value("values: 3, 5, -, 9")
            .range(ControlRange::new(3, 9, 9)),
    );
    hits.push_control(
        HitId(2),
        Rect::new(0, 5, 20, 4),
        0,
        ControlMetadata::new("Load", Role::Heatmap).value("selected: 1,2"),
    );
    let snapshot = Agent::snapshot(&hits, None);
    let actions: Vec<_> = snapshot
        .controls()
        .iter()
        .map(|control| (control.role, control.actions.clone()))
        .collect();
    assert_eq!(
        actions,
        vec![
            (Role::Chart, Vec::new()),
            (Role::Heatmap, vec![ActionKind::Focus, ActionKind::SetValue]),
        ]
    );
    let mut agent = Agent::default();
    assert!(matches!(
        agent.act(
            &hits,
            Selector::new(Role::Chart, "Requests"),
            Action::SetValue("1".to_owned())
        ),
        Err(ActError::Unsupported(ActionKind::SetValue))
    ));
    assert!(
        agent
            .act(
                &hits,
                Selector::new(Role::Heatmap, "Load"),
                Action::SetValue("0,1".to_owned())
            )
            .is_ok()
    );
    assert_eq!(
        agent.take().map(|request| (request.id, request.action)),
        Some((HitId(2), Action::SetValue("0,1".to_owned())))
    );
}
