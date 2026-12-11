# Checkbox

A `[x]` box followed by a label, with a mixed state for a parent whose children are only partly checked.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_choice::Checkbox`, `lunatui_choice::CheckState` |
| Crate | `lunatui-choice` |
| Feature | always on |
| Source | `lunatui-choice/src/lib.rs` (`Checkbox`, `CheckState`) |
| Role | `AccessibilityRole::Checkbox` |
| Agent actions | `focus`, `toggle` |
| State | none for the box; the application keeps a `CheckState`, and a `ButtonState` for presses |
| Checked at | 0.1.50 |

## When to use

Use `Checkbox` for an independent yes or no, or for a parent over several children (the mixed state). For an on or off setting that reads as a switch, use [`switch.md`](switch.md) or [`toggle.md`](toggle.md). For one choice among several, use [`radio-group.md`](radio-group.md).

## Quick start

```rust,ignore
use lunatui_choice::{CheckState, Checkbox, WidgetState};
use lunatui_core::Rect;
use lunatui_widgets::Widget;

let area = Rect::new(0, 0, 24, 1);
let checkbox = Checkbox::new("Notify me")
    .checked(checked)
    .state(WidgetState::Focused);
checkbox.render(area, &mut cx);

// On a click inside checkbox.hit_area(area):
checked = checked.toggled();
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | unchecked, `Normal` state, on the page background | An unchecked box with this label. |
| `checked` | `CheckState::Unchecked` | Sets whether the box is checked, unchecked or mixed. |
| `state` | `WidgetState::Normal` | The interaction state. |
| `on` | `Role::Background` | The surface the box sits on. |
| `hit_area` | | The cells a click should reach: all of them, or none when disabled. |
| `toggled` | | On `CheckState`: the state a click leads to. A mixed or unchecked box becomes checked, and a checked one becomes unchecked. |

## Appearance and states

The box is `[ ]`, `[x]` or `[-]` (mixed) before the label, with one cell between. Checked and mixed boxes use the primary color, bold; an unchecked box uses the border color. Focused, the box is drawn in the ring color and bold with a bold label. Disabled dims the box and draws the label muted and dimmed. Every color comes from `lunatui-ui-tokens`.

## Layout

The checkbox fills the area it is given and clips the label to fit. It measures as three cells for the box, one for the gap and the label's width, one row high, never more than the space available. An area with no width or height draws nothing.

## Input and state

The application keeps a `CheckState` and a `ButtonState` from `lunatui-choice` (the same `ButtonState` described in [`button.md`](button.md)). A click reuses the button rules: `pointer_down` and `pointer_up` over `hit_area`, or `press` and `release` from Enter or Space. When one reports a click, set the state to `checked.toggled()`.

## Named control and agent

`Checkbox` reports the role `Checkbox`, its label as the name, its disabled state, and `checked` as true or false; a mixed box reports no checked value. The role takes `focus` and `toggle`. An agent finds the control by role and exact name and `toggle`s it. The request carries the control's id and source `Agent`; the application takes it with `Agent::take` and flips its own state. For a plain `bool`, `Act` does the flip. For a `CheckState`, the application applies `toggled()`. A disabled box makes `act` return `ActError::Disabled`. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Glyph | Follows the check state. | `lunatui-choice/tests/choice.rs::checkbox_glyph_follows_the_check_state` |
| Click | Checks an unchecked or mixed box and unchecks a checked one. | `lunatui-choice/tests/choice.rs::a_click_checks_unchecked_and_mixed_and_unchecks_checked` |
| Colors | A checked box is primary and an unchecked one the border color. | `lunatui-choice/tests/choice.rs::checked_box_is_primary_and_unchecked_is_the_border_color` |
| Focused | Ring color and a bold label. | `lunatui-choice/tests/choice.rs::focus_draws_the_ring_and_a_bold_label` |
| Disabled | Dims the box and label and takes no clicks. | `lunatui-choice/tests/choice.rs::disabled_dims_the_box_and_the_label_and_takes_no_clicks` |
| `measure` | Glyph, gap and label. | `lunatui-choice/tests/choice.rs::measure_is_glyph_gap_and_label` |
| Label wider than the area | Clipped; tiny areas do not panic. | `lunatui-choice/tests/choice.rs::label_is_clipped_and_tiny_areas_do_not_panic` |
| Surface | `on` sets the surface behind the choice. | `lunatui-choice/tests/choice.rs::on_sets_the_surface_behind_a_choice` |
| Very long label | Still draws, clipped. | `lunatui-choice/tests/choice.rs::a_very_long_label_still_draws_clipped` |
| Label wider than `u16` | Measures to the available width. | `lunatui-choice/tests/choice.rs::a_label_wider_than_u16_measures_to_the_available_width` |

## Related

- [`switch.md`](switch.md), [`toggle.md`](toggle.md): on and off controls.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-choice/tests/choice.rs::checkbox_glyph_follows_the_check_state`
- `lunatui-field/tests/agent.rs::an_agent_finds_and_changes_every_control_of_a_form_by_name`
