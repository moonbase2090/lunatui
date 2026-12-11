# Field

A bold label above any control widget, with a muted help line or a validation message under it, a required marker, and the accessible name, role and state that register the control for agents.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_field::Field` |
| Crate | `lunatui-field` |
| Feature | always on |
| Source | `lunatui-field/src/lib.rs` (`Field`) |
| Role | the body widget's role, `TextInput` when the body has none, or the role set with `role` |
| Agent actions | `focus`, `set_value` for text input, or the registered role’s actions |
| State | none; the application keeps the values the fields show |
| Checked at | 0.1.50 |

## When to use

Use `Field` for one labelled control with a message: a text input, a toggle or a button. For several fields with a shared label column and tab order, use [`form.md`](form.md). A `Field` is also how a control gets an accessible name when it has no visible label.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_field::Field;
use lunatui_runtime::HitId;
use lunatui_widgets::{TextInput, Widget};

let input = TextInput::new(email.as_str(), email.len());
Field::new("Email")
    .id(HitId(10))
    .help("We never share it")
    .required()
    .body(&input)
    .render(Rect::new(0, 0, 30, 4), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | no control, help or error, one input row, on the page background | A field with this label. Name validation is deferred so `name` can follow. |
| `body` | none | The control drawn between the label and the message. |
| `help` | none | Muted help text under the control, shown while there is no error. |
| `error` | none | A validation message under the control in the destructive color. It replaces the help. An empty string clears the error and shows the help again. |
| `required` | not required | Marks the label with a `*`. |
| `focused` | `false` | Draws the label in the focus color (`focus.color`, else the ring color), with the theme's `underline` or `glow` focus mark on the input rows. |
| `disabled` | `false` | Dims the label, the help and the error. |
| `on` | `Role::Background` | The surface role the field sits on. |
| `name` | the label | The accessible name, for a control with no visible label. An explicit name overrides the label, even when it is blank. |
| `id` | none | The stable application identity used by the frame's `HitMap`. |
| `role` | the body's role | Overrides the body widget's role. A body without a role defaults to text input. |
| `layer` | base layer | The owning overlay layer. |
| `z` | `0` | The exact registration depth for this control. |
| `input_rows` | `1` | The input height used by a `Form` when no body widget is supplied. |
| `secret` | not secret | Keeps the control's value out of an agent's snapshot, as for a password. |
| `destructive` | `false` | Marks the control as one whose action destroys work, so an agent's request to change it waits for the application's confirmation by default. |
| `changed` | none | The change the application applied to this field's value since the last frame, so an agent subscription reports its reason and source. |
| `error_message` | | The current validation error, never included in control metadata. |
| `is_disabled` | | Whether the field or its enclosed control is disabled. |
| `accessible_name` | | The required nonempty accessible name, from the label unless overridden. Panics when it is empty or whitespace. |

## Appearance and states

Graphite draws the label and required mark with proportional text. A one-line text input has a rounded outline and a caret at the measured text position when focused. Help and validation messages use their own row. Custom bodies draw themselves. A declined pixel submission preserves the cell rendering.

Rows run label, control, message. The label is bold in the foreground color, or in the ring color when focused. A required field adds ` *` after the label in the destructive color. The help is muted; an error replaces it in the destructive color. Disabled dims the label and the message but not the control; a disabled body dims itself. `on` sets the surface behind the field.

The theme's look (see [Theme file format](../theme-format.md)) adds marks to the input rows after the body draws, keeping its glyphs. With no look tables, which is the `classic` preset and every older theme file, nothing is added.

| Theme setting | Effect on the input rows |
|---|---|
| `shape.field = "outlined"` | Nothing: the body draws its own frame. |
| `shape.field = "filled"` | The rows sit on `surface.1`. |
| `shape.field = "underline"` | The last row is underlined. |
| `focus.style = "underline"` on a focused field | The last row is underlined and bold. |
| `focus.style = "glow"` on a focused field | The rows are tinted `focus.glow` percent toward the focus color in truecolor; bold in 256 and 16 colors. |
| Other focus styles | Only the label color: a field has no border for them to mark. |

A disabled field gets no focus mark.

## Layout

A field is a label row, the control's rows, and a message row when there is a message. When there is not room for all, the label stays first, then the control, then the message. A message without a control sits under the label. `measure` counts the label, control and message rows. Very long text measures and draws without overflow.

## Input and state

`Field` takes no events and keeps no state: the application passes the control's value and the field's flags each frame. For focus across several fields, use `FormState` from [`form.md`](form.md).

## Named control and agent

Use `focus` and `set_value` for a text body. After the app applies the request, read its public value and focus state from the next snapshot. Secret fields keep the value private.

When rendered with a hit map and an id (from `id`, or from `Form::first_id`), the field registers its body as a control: its accessible name, the body's role (or `role`), disabled state, whether it is checked, whether it has an error (invalid), whether it is destructive, and its value unless it is `secret`. Without a visible label, `name` must supply a nonblank name: a blank name panics when the field is rendered or passed to `Form::new`, in every build profile. Values, help text and validation messages are never written to the accessibility export. A `secret` control's value is also left out of the agent snapshot. What an agent can do is what the body's role takes; see the page for the body widget. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| No look tables | The same cells as before theme files had a look, in truecolor, 256 and 16 colors. | `lunatui-field/tests/theme_look.rs::themes_without_look_tables_draw_as_before` |
| `filled`, `underline` and `outlined` fields, alone and in a `Form` | Filled sits on `surface.1`, underline changes the input row, outlined changes nothing. A form marks its inputs the same way. | `lunatui-field/tests/theme_look.rs::field_styles_mark_the_input_row` |
| Layout | Rows run label control help. | `lunatui-field/tests/field.rs::rows_run_label_control_help` |
| Messages | Error replaces help in the destructive color. | `lunatui-field/tests/field.rs::error_replaces_help_in_the_destructive_color` |
| Label | Required marks the label after its text. | `lunatui-field/tests/field.rs::required_marks_the_label_after_its_text` |
| Label | Focus colors the label with the ring. | `lunatui-field/tests/field.rs::focus_colors_the_label_with_the_ring` |
| Messages | Disabled dims label and message only. | `lunatui-field/tests/field.rs::disabled_dims_label_and_message_only` |
| Messages | Measure counts label control and message rows. | `lunatui-field/tests/field.rs::measure_counts_label_control_and_message_rows` |
| Messages | Small areas keep the label then the control then the message. | `lunatui-field/tests/field.rs::small_areas_keep_the_label_then_the_control_then_the_message` |
| Messages | Message without a control sits under the label. | `lunatui-field/tests/field.rs::message_without_a_control_sits_under_the_label` |
| Surface | On sets the surface behind the field. | `lunatui-field/tests/field.rs::on_sets_the_surface_behind_the_field` |
| Layout | Very long text measures and draws without overflow. | `lunatui-field/tests/field.rs::very_long_text_measures_and_draws_without_overflow` |
| Controls | A mixed form registers names and body roles without exporting values or messages. | `lunatui-field/tests/controls.rs::mixed_form_registers_names_and_body_roles_without_exporting_values_or_messages` |
| Pointer | Real pointer events activate the named button only when its widget is enabled. | `lunatui-field/tests/controls.rs::real_pointer_events_activate_the_named_button_only_when_its_widget_is_enabled` |
| Scrolling | Scrolled control geometry matches the visible cells and omits hidden controls. | `lunatui-field/tests/controls.rs::scrolled_control_geometry_matches_the_visible_cells_and_omits_hidden_controls` |
| Name | A field without a visible label uses its explicit name. | `lunatui-field/tests/controls.rs::a_field_without_a_visible_label_uses_its_explicit_name` |
| Narrow form | Bodies and hits stay inside the form rectangle. | `lunatui-field/tests/controls.rs::narrow_form_bodies_and_hits_stay_inside_the_form_rectangle` |
| Unnamed control in a form | `Form::new` rejects it (panics). | `lunatui-field/tests/controls.rs::a_form_rejects_an_unnamed_control` |
| Unnamed input control | Rendering it is a hard error. | `lunatui-field/tests/controls.rs::rendering_an_unnamed_input_control_is_a_hard_error` |
| Agent | Finds and changes every control of a form by name. | `lunatui-field/tests/agent.rs::an_agent_finds_and_changes_every_control_of_a_form_by_name` |
| Snapshot | Lists name, role, value, state, actions and layer of every control. | `lunatui-field/tests/agent.rs::the_snapshot_lists_name_role_value_state_actions_and_layer_of_every_control` |
| Secret | A secret value reaches neither the snapshot nor the query JSON. | `lunatui-field/tests/agent.rs::a_secret_value_reaches_neither_snapshot_nor_query_json` |
| Export | The accessibility export still carries no values. | `lunatui-field/tests/agent.rs::the_accessibility_export_still_carries_no_values` |
| Destructive | A destructive action waits for the person and a plain one does not. | `lunatui-field/tests/permissions.rs::a_destructive_action_waits_for_the_person_and_a_plain_one_does_not` |
| Destructive snapshot | The snapshot marks the destructive control. | `lunatui-field/tests/permissions.rs::the_snapshot_marks_the_destructive_control` |
| `changed` | A keyboard choice reports its reason, source and previous value. | `lunatui-field/tests/subscribe.rs::a_keyboard_choice_reports_its_reason_source_and_previous_value` |

## Related

- [Theme file format](../theme-format.md)
- [`form.md`](form.md): several fields with a label column and tab order.
- [`text-input.md`](text-input.md), [`checkbox.md`](checkbox.md): common bodies.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-field/tests/theme_look.rs::every_field_style_and_field_focus_style_matches_its_golden`
- `lunatui-field/tests/field.rs::rows_run_label_control_help`
- `lunatui-field/tests/agent.rs::an_agent_finds_and_changes_every_control_of_a_form_by_name`
- `examples/graphite_form_controls.rs::keyboard_and_named_actions_edit_the_same_task`
- `examples/graphite_form_controls.rs::graphite_fields_keep_the_cell_hit_map_and_paint_the_focused_caret`
