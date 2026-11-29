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
    assert!(on);
    assert_eq!(checked(&Agent::snapshot(&draw(on), None))?, Some(true));
    Ok(())
}
