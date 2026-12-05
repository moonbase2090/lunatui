# Radio

A group of options of which one is selected, drawn `◉ Selected` and `○ Other`, on a surface of your choosing.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_choice::Radio` |
| Crate | `lunatui-choice` |
| Feature | always on |
| Source | `lunatui-choice/src/lib.rs` (`Radio`) |
| Role | none for the group; each option is a `RadioButton` control registered by `controls` |
| Agent actions | `focus`, `select` per option |
| State | none; the application keeps the selected and focused index, or a `RadioState` |
| Checked at | 0.1.49 |

## When to use

Use `lunatui-choice::Radio` for one choice among a few visible options in the design-system look. The core group with agent support, keyboard state and no surface is [`radio-group.md`](radio-group.md). For a long list, use [`select.md`](select.md).

## Quick start

```rust,ignore
use lunatui_choice::Radio;
use lunatui_core::Rect;
use lunatui_widgets::Widget;

let radio = Radio::new(["Low", "Medium", "High"])
    .selected(Some(1))
    .focused(Some(1))
    .disabled_options([2]);
radio.render(Rect::new(0, 0, 20, 3), &mut cx);

// Arrow keys:
focused = radio.step(focused, true);
// Hit testing:
let cells = radio.option_areas(Rect::new(0, 0, 20, 3));
```

## Construction

`controls(ItemControls::new(first_id))` registers each visible option at its own hit rectangle.

| Method | Default | Effect |
|---|---|---|
| `new` | nothing selected, vertical, no gap, `Normal` state, on the page background | A group with these option labels. |
| `selected` | none | The selected option, if any. |
| `focused` | none | The option with the focus ring, if any. |
| `disabled_options` | none | Options that dim and cannot be stepped onto. |
| `flow` | `RadioFlow::Vertical` | Lays the options out in a column or a row. |
| `gap` | `0` | Blank rows or cells between options. |
| `state` | `WidgetState::Normal` | The state of the whole group; a disabled group dims every option. |
| `on` | `Role::Background` | The surface the group sits on. |
| `step` | | The next option after one, wrapping around and skipping options in `disabled_options`; it does not see a group-level `Disabled` state. |
| `option_areas` | | The cells each option covers in an area, for hit testing. |

## Appearance and states

Graphite uses the same ring, selected dot and proportional label as RadioGroup. The selected, focused and disabled options retain their individual styles. A declined pixel submission preserves the cell rendering.

Each option is `◉` (selected) or `○` followed by its label. A selected option uses the primary color, bold; the focused option is drawn in the ring color and bold; a disabled option, or every option in a disabled group, is dimmed. The group fills its area with the chosen surface first.

## Layout

One option per row (`Vertical`) or side by side (`Horizontal`) with the gap between. `option_areas` gives each option's cells; options that do not fit are left out. The group measures as the bounding box of its options.

## Input and state

`Radio` takes no events. The application keeps the selected and focused index and moves them with `step`, which wraps and skips disabled options. For keyboard handling, use `RadioState` from [`radio-group.md`](radio-group.md) with a group built from the same options.

## Named control and agent

Pass `ItemControls::new(first_id)` to `Radio::controls`. Apply the queued `focus` to the focused index, or pass `select` and the option index to `Radio::act`. The snapshot exposes selection and disabled state for each visible option.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Selected option | Marked and options step over disabled ones. | `lunatui-choice/tests/choice.rs::radio_marks_the_selected_option_and_steps_over_disabled_ones` |
| Sideways flow | Lays options in a row and reports their areas. | `lunatui-choice/tests/choice.rs::radio_flows_sideways_and_reports_option_areas` |
| Surface | The group fills its area with the chosen surface. | `lunatui-choice/tests/choice.rs::radio_fills_its_area_with_the_chosen_surface` |
| Glyph colors | Keep the surface and take token colors. | `lunatui-choice/tests/choice.rs::radio_glyphs_keep_the_surface_and_take_token_colors` |
| Disabled group | Dims every option. | `lunatui-choice/tests/choice.rs::a_disabled_group_dims_every_option` |
| Agent selects a `Radio` option | Applied through `Radio::act`. | `lunatui-field/tests/agent_switch.rs::keyboard_and_named_selection_skip_a_disabled_radio_option` |

## Related

- [`radio-group.md`](radio-group.md): the core group, keyboard state and agent `act`.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-choice/tests/choice.rs::radio_marks_the_selected_option_and_steps_over_disabled_ones`
- `lunatui-choice/tests/choice.rs::radio_flows_sideways_and_reports_option_areas`
- `lunatui-field/tests/agent_switch.rs::keyboard_and_named_selection_skip_a_disabled_radio_option`
