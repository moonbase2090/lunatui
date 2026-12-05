# Toggle

An on/off switch with an optional label: `━━━●` when on, `●───` when off.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Toggle` |
| Crate | `lunatui-widgets` |
| Feature | `toggle` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/toggle.rs` |
| Role | `AccessibilityRole::Checkbox`, with its on state as the checked value |
| Agent actions | `focus`, `toggle` |
| State | none; the application keeps a `bool` and a `ButtonState` |
| Checked at | 0.1.49 |

## When to use

Use this `Toggle` for an on or off setting with a configurable track and theme-token colors. The design-system versions are [`switch.md`](switch.md) and the pressed-button `Toggle` in [`ui-button.md`](ui-button.md); pick one per application. For a checkbox glyph, use [`checkbox.md`](checkbox.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Toggle, Widget, WidgetState};

let area = Rect::new(0, 0, 24, 1);
let toggle = Toggle::new(dark).label("Dark mode").state(WidgetState::Focused);
toggle.render(area, &mut cx);

// On a click inside toggle.hit_area(area):
dark = !dark;
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | no label, track of four cells, `Normal` state | A switch that is on or off. |
| `label` | none | Text drawn after the switch, one cell away. |
| `track_width` | `4` cells | The width of the track, at least two. |
| `state` | `WidgetState::Normal` | The interaction state the switch paints itself for. |
| `style` | none | Draws the whole switch and its label in the given `Style` instead of theme tokens. |
| `toggled` | | The same switch turned the other way. |
| `is_on` | | Whether the switch is on. |
| `hit_area` | | The cells the switch and its label cover when rendered at the top left of an area, for hit testing; empty when the area is. |

## Appearance and states

Graphite draws a rounded track, a moving thumb and proportional label. On and off use the same hit rectangle. A declined pixel submission preserves the cell rendering.

The track is `━` in the accent color when on and `─` in dimmed text color when off. The knob `●` is the ok color when on and the text color when off. Focused, the knob is drawn in the focus ring color and bold and the label is bold. Disabled dims everything. An explicit `style` is used for the whole switch and its label as given. It replaces the theme colors and also the dim and bold attributes, so the focused and disabled looks do not apply.

## Layout

The switch is drawn at the top left of the area on one row: the track, one blank cell, then the label, clipped to the area. A narrow area cuts the track. `measure` returns the switch and label on one row, and an empty area draws nothing and measures zero.

## Input and state

`Toggle` keeps no state: the application owns the `bool`, flips it on a click (with a `ButtonState` over `hit_area`, as in [`button.md`](button.md)) and passes it to `new`, or builds the next frame's switch with `toggled`.

## Named control and agent

A named toggle exposes its Boolean as `checked` in the snapshot. The application can route Space and the queued `toggle` action to the same Boolean.

`Toggle` reports the role `Checkbox`, its label as the name, its on state as the checked value and its disabled state. The role takes `focus` and `toggle`. An agent `toggle`s it by name; the application takes the request with `Agent::take` and flips its `bool`, which `Act` for `bool` does. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Off | The knob is on the left: `●───`. | `lunatui-widgets/tests/toggle.rs::an_off_switch_has_its_knob_on_the_left` |
| On | The knob is on the right: `━━━●`. | `lunatui-widgets/tests/toggle.rs::an_on_switch_has_its_knob_on_the_right` |
| Label | Follows one cell after the track. | `lunatui-widgets/tests/toggle.rs::the_label_follows_one_cell_after_the_track` |
| `track_width` | Configurable, with a minimum of two. | `lunatui-widgets/tests/toggle.rs::the_track_width_is_configurable_with_a_minimum_of_two` |
| `toggled` and `is_on` | `toggled` flips the switch and `is_on` reports it. | `lunatui-widgets/tests/toggle.rs::toggled_flips_the_switch_and_is_on_reports_it` |
| Area too small | The switch and label are clipped to the area. | `lunatui-widgets/tests/toggle.rs::the_switch_and_label_are_clipped_to_the_area` |
| Narrow area | Cuts the track. | `lunatui-widgets/tests/toggle.rs::a_narrow_area_cuts_the_track` |
| Tall area | Only the first row is used. | `lunatui-widgets/tests/toggle.rs::only_the_first_row_of_a_tall_area_is_used` |
| Empty area | Draws nothing and measures zero. | `lunatui-widgets/tests/toggle.rs::empty_areas_draw_nothing_and_measure_zero` |
| `measure` | The switch and label on one row. | `lunatui-widgets/tests/toggle.rs::measure_is_the_switch_and_label_on_one_row` |
| `hit_area` | Covers the switch and its label. | `lunatui-widgets/tests/toggle.rs::the_hit_area_covers_the_switch_and_its_label` |
| Colors | Follow the state and the theme. | `lunatui-widgets/tests/toggle.rs::colors_follow_the_state_and_the_theme` |
| Disabled | Dimmed everywhere. | `lunatui-widgets/tests/toggle.rs::a_disabled_switch_is_dimmed_everywhere` |
| Explicit `style` | Replaces the theme colors and the state's dim and bold attributes. | `lunatui-widgets/tests/toggle.rs::an_explicit_style_replaces_the_theme_colors` |
| Agent toggles it | The application flips its `bool` and the control reports `checked`. | `examples/graphite_form_controls.rs::keyboard_and_named_actions_edit_the_same_task` |

## Related

- [`switch.md`](switch.md): the design-system switch.
- [`checkbox.md`](checkbox.md).
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/toggle.rs::an_on_switch_has_its_knob_on_the_right`
- `lunatui-widgets/tests/toggle.rs::the_hit_area_covers_the_switch_and_its_label`
- `examples/graphite_form_controls.rs::keyboard_and_named_actions_edit_the_same_task`
- `lunatui-widgets/tests/graphite_widgets.rs::graphite_switch_moves_the_thumb_and_preserves_declined_cells`
