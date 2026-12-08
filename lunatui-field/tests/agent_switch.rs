// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use lunatui_choice::Switch;
use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_runtime::{
    AccessibilityRole as Role, Act, Action, Agent, HitId, HitMap, Selector, Snapshot,
};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{NamedControl, RenderCx, Widget};

type Test = Result<(), Box<dyn std::error::Error>>;

fn draw(on: bool) -> HitMap {
    let theme = Theme::builtin(Variant::Dark);
    let switch = Switch::new("Dark mode", on);
    let mut grid = Grid::new(30, 1);
    let mut clusters = ClusterTable::new();
    let mut hits = HitMap::new();
    let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme).hit_map(&mut hits);
    NamedControl::new(HitId(1), Role::Checkbox, &switch).render(Rect::new(0, 0, 30, 1), &mut cx);
    hits
}

fn checked(snapshot: &Snapshot) -> Result<Option<bool>, Box<dyn std::error::Error>> {
    let control = snapshot
        .find(Selector::new(Role::Checkbox, "Dark mode"))?
        .ok_or("the switch is not a control")?;
    Ok(control.checked)
}

#[test]
fn the_snapshot_says_whether_a_switch_is_on() -> Test {
    assert_eq!(checked(&Agent::snapshot(&draw(true), None))?, Some(true));
    assert_eq!(checked(&Agent::snapshot(&draw(false), None))?, Some(false));
    Ok(())
}

#[test]
fn an_agent_toggles_a_switch_and_the_next_snapshot_shows_it() -> Test {
    let mut on = false;
    let mut agent = Agent::new();
    agent.act(
        &draw(on),
        Selector::new(Role::Checkbox, "Dark mode"),
        Action::Toggle,
    )?;
    let request = agent.take().ok_or("no request was queued")?;
    assert!(on.act(&request.action).is_taken());
    let mut pointer = false;
    let target = draw(pointer)
        .pick(2, 0)
        .ok_or("the switch did not receive the click")?;
    if target == HitId(1) {
        pointer = !pointer;
    }
    let clicked = checked(&Agent::snapshot(&draw(pointer), None))?;
    assert_eq!(clicked, Some(true));
    assert_eq!(checked(&Agent::snapshot(&draw(on), None))?, clicked);
    Ok(())
}

#[test]
fn keyboard_and_named_selection_skip_a_disabled_radio_option() -> Test {
    use lunatui_choice::Radio;
    use lunatui_runtime::{ActError, ControlState};
    use lunatui_widgets::ItemControls;
    let choices = Radio::new(["Low", "Normal", "High"])
        .disabled_options([1])
        .controls(ItemControls::new(HitId(5)));
    let from_keys = choices.step(Some(0), true);
    let mut selected = Some(0);
    let draw = |selected| {
        let theme = Theme::builtin(Variant::Dark);
        let mut grid = Grid::new(20, 3);
        let mut clusters = ClusterTable::new();
        let mut hits = HitMap::new();
        choices.clone().selected(selected).render(
            Rect::new(0, 0, 20, 3),
            &mut RenderCx::new(&mut grid, &mut clusters, &theme).hit_map(&mut hits),
        );
        hits
    };
    let mut agent = Agent::new();
    let target = Selector::new(Role::RadioButton, "High");
    assert!(matches!(
        agent.act(
            &draw(selected),
            Selector::new(Role::RadioButton, "Normal"),
            Action::Select
        ),
        Err(ActError::Disabled)
    ));
    agent.act(&draw(selected), target, Action::Select)?;
    let request = agent.take().ok_or("no selection request")?;
    choices.act(
        &mut selected,
        usize::try_from(request.id.0 - 5)?,
        &request.action,
    );
    assert_eq!(selected, Some(2));
    assert_eq!(from_keys, selected);
    assert!(
        Agent::snapshot(&draw(selected), None)
            .find(target)?
            .is_some_and(|c| c.states.contains(&ControlState::Selected))
    );
    Ok(())
}
