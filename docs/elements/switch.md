# Switch

A three-cell track with a knob at the on or off end, followed by a label.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_choice::Switch` |
| Crate | `lunatui-choice` |
| Feature | always on |
| Source | `lunatui-choice/src/lib.rs` (`Switch`) |
| Role | `AccessibilityRole::Checkbox` |
| Agent actions | `focus`, `toggle` |
| State | none for the switch; the application keeps a `bool` and a `ButtonState` |
| Checked at | 0.1.50 |

## When to use

Use the `lunatui-choice` `Switch` for the design-system look with a surface-aware fill. The `lunatui-widgets` switch with a configurable track is [`toggle.md`](toggle.md); the pressed-button toggle is in [`ui-button.md`](ui-button.md). Pick one per application. For a checkbox glyph, use [`checkbox.md`](checkbox.md).

## Quick start

```rust,ignore
use lunatui_choice::{Switch, WidgetState};
use lunatui_core::Rect;
use lunatui_widgets::Widget;

let area = Rect::new(0, 0, 24, 1);
let switch = Switch::new("Dark mode", on).state(WidgetState::Focused);
switch.render(area, &mut cx);

// On a click inside switch.hit_area(area):
on = !on;
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | `Normal` state, on the page background | A switch showing the label, on or off. |
| `state` | `WidgetState::Normal` | The interaction state. |
| `on_surface` | `Role::Background` | The surface the switch sits on. |
| `is_on` | | Whether the switch is on. |
| `hit_area` | | The cells a click should reach: all of them, or none when disabled. |

## Appearance and states

Graphite draws the switch as a rounded track with its thumb at the on or off end. The label stays inside its original row. A declined pixel submission preserves the cell rendering.

The track is `━━●` when on and `●━━` when off, then one cell, then the label. On uses the primary color, bold; off uses the border color. Focused, the track is drawn in the ring color and bold with a bold label; disabled dims the track and draws the label muted and dimmed. The states match the checkbox's.

## Layout

The switch fills the area it is given and clips the label. It measures as three cells for the track, one for the gap and the label's width, one row high, never more than the space available.

## Input and state

The application keeps the `bool` and a `ButtonState` and flips the value on a click, as for [`checkbox.md`](checkbox.md).

## Named control and agent

A named switch publishes `checked` after a keyboard or API toggle.

`Switch` reports the role `Checkbox`, its label as the name and its disabled state. It reports whether it is on as the checked value, so an agent's snapshot shows its state. The role takes `focus` and `toggle`: an agent `toggle`s it and the application flips its `bool`, which `Act` for `bool` does. A disabled switch makes `act` return `ActError::Disabled`. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Knob | At the end for on and at the start for off. | `lunatui-choice/tests/choice.rs::switch_knob_sits_at_the_end_for_on_and_the_start_for_off` |
| States | Match the checkbox's. | `lunatui-choice/tests/choice.rs::switch_states_match_the_checkbox` |
| `measure` | Glyph, gap and label. | `lunatui-choice/tests/choice.rs::measure_is_glyph_gap_and_label` |
| Surface | `on_surface` sets the surface behind the switch. | `lunatui-choice/tests/choice.rs::on_sets_the_surface_behind_a_choice` |
| Label wider than the area | Clipped; tiny areas do not panic. | `lunatui-choice/tests/choice.rs::label_is_clipped_and_tiny_areas_do_not_panic` |
| Snapshot | Says whether the switch is on or off. | `lunatui-field/tests/agent_switch.rs::the_snapshot_says_whether_a_switch_is_on` |
| Agent toggles a switch | The application flips its `bool`, and the next snapshot shows the new state. | `lunatui-field/tests/agent_switch.rs::an_agent_toggles_a_switch_and_the_next_snapshot_shows_it` |

## Related

- [`toggle.md`](toggle.md): the `lunatui-widgets` switch.
- [`checkbox.md`](checkbox.md).
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-choice/tests/choice.rs::switch_knob_sits_at_the_end_for_on_and_the_start_for_off`
- `lunatui-choice/tests/choice.rs::switch_states_match_the_checkbox`
- `lunatui-field/tests/agent_switch.rs::the_snapshot_says_whether_a_switch_is_on`
- `lunatui-field/tests/agent_switch.rs::an_agent_toggles_a_switch_and_the_next_snapshot_shows_it`
