# Form

Labelled fields in a shared label column with a tab order, required markers, hints and validation messages, plus the `FormState` that moves focus between them.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_field::Form`, `lunatui_field::FieldArea`, `lunatui_field::FormState` |
| Crate | `lunatui-field` |
| Feature | always on |
| Source | `lunatui-field/src/form.rs`, `lunatui-field/src/state.rs` |
| Role | none for the form; each field registers its body's role |
| Agent actions | `focus`, `set_value` for text fields, or the registered body’s actions |
| State | `FormState` |
| Checked at | 0.1.51 |

## When to use

Use `Form` for several labelled fields that line up and share a tab order: sign-up, settings, login. For one field, use [`field.md`](field.md). A `Form` draws each field's body into its input rectangle, or you can draw your own inputs into the rectangles from `layout`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_field::{Field, Form, FormState};
use lunatui_runtime::{Handle, HitId};
use lunatui_widgets::{TextInput, Widget};

let name = TextInput::new(name_text.as_str(), name_text.len());
let email = TextInput::new(email_text.as_str(), email_text.len());
let form = Form::new([
    Field::new("Name").body(&name).required(),
    Field::new("Email").body(&email).help("We never share it"),
])
.first_id(HitId(100))
.focus(state.focused());
state.sync(&form);

// In the event step: Tab and Shift+Tab move between fields.
state.handle(&event);

form.render(Rect::new(0, 0, 40, 8), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | no first id, no focus, gap of one row | A form with these fields. Panics if a field's selected accessible name is empty or whitespace. |
| `first_id` | none | The base identity for fields that do not supply their own id. Each field's index is added to it, independent of clipping and disabled state. |
| `focus` | none | The field that has input focus. |
| `gap` | the theme's `density.gap`, else `1` row | Blank rows between fields. Setting it makes the form ignore the theme. |
| `label_width` | the longest label and its marker | The width of the label column. |
| `len` | | The number of fields. |
| `is_empty` | | Whether the form has no fields. |

## Appearance and states

Graphite keeps the shared label column, tab order and input rectangles. It paints proportional labels, required marks and messages. A text body uses the focused field’s outline and caret. A declined pixel submission preserves the cell rendering.

A label is drawn in the foreground color. The focused field's label is the accent color and bold; a disabled field's label is dimmed and never highlighted. A required field adds ` *` after its label in the destructive color. The message under an input is the hint, dimmed, or `✖` and the error in the destructive color, which replaces the hint. A field's body draws itself.

## Layout

Each field takes its input rows plus one message row, with the gap between fields. The label column fits the longest label and its marker, or `label_width`, but leaves at least one cell for the input. The input starts two cells after the label column. Fields that do not fit the height are left out. `measure` returns the width and the rows the fields use, and a form with no room draws nothing. `layout` returns where each field's parts sit with the form's own gap or one row; `layout_for` returns what `render` draws, with the theme's `[density]` gap (`compact` 0, `comfortable` 1, `spacious` 2, or `gap`) when the form sets none. `measure` has no theme, so it counts the form's own gap or one row. Each input area takes the theme's `shape.field` mark, and the focused one its `underline` or `glow` focus mark, as on a [`Field`](field.md).

## Input and state

`FormState` keeps which field has focus. Call `sync` with the form after building it, so focus skips disabled fields and follows the focused field when fields are added, removed or reordered. A field is known by its id when it has one, and otherwise by its accessible name; fields with the same name keep their order. If the focused field goes away or is disabled, focus moves to the nearest enabled field before it, then after it, then the first enabled field. Tab moves to the next enabled field and Shift+Tab to the one before, both wrapping; Alt+Tab, arrows and other keys are left to the focused control.

| Method | Effect |
|---|---|
| `FormState::new` | No field focused. |
| `sync` | Records the form's fields and which can take focus. |
| `focused` | The focused field. |
| `focus` | Focuses a field when it can take focus. Returns whether it did. |
| `step` | Moves focus to the next enabled field, or the one before, wrapping around. For other keys the application picks, such as Up and Down. |
| `focus_first_error` | Focuses the first field with a validation message, such as after `check_required`. |
| `Form::step` | The same move as a pure function over a form. |
| `check_required` | Sets "Required" on every required field whose value is empty or only blanks, keeping any error already set. The slice has one entry per field, in order. |
| `is_valid` | Whether no field has a validation message. |
| `first_error` | The first field with a validation message, for moving focus to it. |
| `layout` | Where each field's parts sit when the form fills an area: a `FieldArea` per field with its row, label, input and message rectangles. |

## Named control and agent

Each field retains its own ID in either mode. An app applies `focus` to its form state and `set_value` to its text model. The next snapshot exposes focus, validation and the values the fields publish.

Each field registers its body as a control as [`field.md`](field.md) describes, with the id from `Field::id` or `first_id` plus the field's index. A form needs an id for each field when rendered with a hit map. An agent finds a field's control by role and name and acts as the body's role allows; the form has no actions of its own. Pressing a field to focus it is the application's step: the pointer tests do it with `layout`. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| No look tables | The same cells as before theme files had a look, in truecolor, 256 and 16 colors. | `lunatui-field/tests/theme_look.rs::themes_without_look_tables_draw_as_before` |
| Theme density, and an explicit `gap` | Labels sit 2, 3 or 4 rows apart for compact, comfortable and spacious; an explicit gap wins. | `lunatui-field/tests/theme_look.rs::every_density_changes_the_form_gap` |
| Layout | Each field gets a label an input and a message row. | `lunatui-field/tests/form.rs::each_field_gets_a_label_an_input_and_a_message_row` |
| Layout | The area offset shifts every part. | `lunatui-field/tests/form.rs::the_area_offset_shifts_every_part` |
| Layout | The gap and taller inputs change the rows. | `lunatui-field/tests/form.rs::the_gap_and_taller_inputs_change_the_rows` |
| Layout | The label column fits the longest label or the chosen width. | `lunatui-field/tests/form.rs::the_label_column_fits_the_longest_label_or_the_chosen_width` |
| Layout | Narrow areas keep one input cell and clip the label column. | `lunatui-field/tests/form.rs::narrow_areas_keep_one_input_cell_and_clip_the_label_column` |
| Layout | Fields that do not fit the height are left out. | `lunatui-field/tests/form.rs::fields_that_do_not_fit_the_height_are_left_out` |
| Validation | Labels markers hints and errors are drawn where the layout says. | `lunatui-field/tests/form.rs::labels_markers_hints_and_errors_are_drawn_where_the_layout_says` |
| Validation | An error replaces the hint and long messages are clipped. | `lunatui-field/tests/form.rs::an_error_replaces_the_hint_and_long_messages_are_clipped` |
| Layout | The marker is clipped with the label column. | `lunatui-field/tests/form.rs::the_marker_is_clipped_with_the_label_column` |
| Layout | Label marker and message colors follow the theme. | `lunatui-field/tests/form.rs::label_marker_and_message_colors_follow_the_theme` |
| Focus | Only the focused field is highlighted. | `lunatui-field/tests/form.rs::only_the_focused_field_is_highlighted` |
| Layout | Disabled fields are dimmed and never highlighted. | `lunatui-field/tests/form.rs::disabled_fields_are_dimmed_and_never_highlighted` |
| Validation | Check required keeps an existing error and ignores extra or missing values. | `lunatui-field/tests/form.rs::check_required_keeps_an_existing_error_and_ignores_extra_or_missing_values` |
| Layout | Fields report their message and the form its size. | `lunatui-field/tests/form.rs::fields_report_their_message_and_the_form_its_size` |
| Layout | Measure is the width and the rows the fields use. | `lunatui-field/tests/form.rs::measure_is_the_width_and_the_rows_the_fields_use` |
| Layout | Nothing is drawn outside the area or for empty areas. | `lunatui-field/tests/form.rs::nothing_is_drawn_outside_the_area_or_for_empty_areas` |
| Focus | Tab walks the fields in order and wraps. | `lunatui-field/tests/form.rs::tab_walks_the_fields_in_order_and_wraps` |
| Focus | Shift tab walks backward and starts at the last field. | `lunatui-field/tests/form.rs::shift_tab_walks_backward_and_starts_at_the_last_field` |
| Focus | A focused field that goes away or is disabled hands focus back. | `lunatui-field/tests/form.rs::a_focused_field_that_goes_away_or_is_disabled_hands_focus_back` |
| Focus | Removing a focused middle field hands focus to the one before it. | `lunatui-field/tests/form.rs::removing_a_focused_middle_field_hands_focus_to_the_one_before_it` |
| Focus | Focus follows its field when fields are inserted or reordered. | `lunatui-field/tests/form.rs::focus_follows_its_field_when_fields_are_inserted_or_reordered` |
| Focus | A field with an id keeps focus when its label changes. | `lunatui-field/tests/form.rs::a_field_with_an_id_keeps_focus_when_its_label_changes` |
| Layout | Fields with the same name keep their order. | `lunatui-field/tests/form.rs::fields_with_the_same_name_keep_their_order` |
| Focus | Tab skips disabled fields. | `lunatui-field/tests/form.rs::tab_skips_disabled_fields` |
| Focus | Alt tab is left to the app. | `lunatui-field/tests/form.rs::alt_tab_is_left_to_the_app` |
| Focus | Tab does nothing when no field can take focus. | `lunatui-field/tests/form.rs::tab_does_nothing_when_no_field_can_take_focus` |
| Focus | Typing edits only the focused field. | `lunatui-field/tests/form.rs::typing_edits_only_the_focused_field` |
| Validation | Enter with required fields empty flags each and jumps to the first. | `lunatui-field/tests/form.rs::enter_with_required_fields_empty_flags_each_and_jumps_to_the_first` |
| Validation | A required field holding only spaces is still empty. | `lunatui-field/tests/form.rs::a_required_field_holding_only_spaces_is_still_empty` |
| Validation | Filling the required fields and pressing enter clears every error. | `lunatui-field/tests/form.rs::filling_the_required_fields_and_pressing_enter_clears_every_error` |
| Focus | A click on a field focuses it wherever its rows are clicked. | `lunatui-field/tests/form.rs::a_click_on_a_field_focuses_it_wherever_its_rows_are_clicked` |
| Pointer | A click on the gap between fields does nothing. | `lunatui-field/tests/form.rs::a_click_on_the_gap_between_fields_does_nothing` |
| Focus | A click on a disabled field does not focus it. | `lunatui-field/tests/form.rs::a_click_on_a_disabled_field_does_not_focus_it` |
| Pointer | A form with no room ignores clicks. | `lunatui-field/tests/form.rs::a_form_with_no_room_ignores_clicks` |
| Controls | A form rejects an unnamed control. | `lunatui-field/tests/controls.rs::a_form_rejects_an_unnamed_control` |
| Agent | Finds and changes every control of a form by name. | `lunatui-field/tests/agent.rs::an_agent_finds_and_changes_every_control_of_a_form_by_name` |

## Related

- [Theme file format](../theme-format.md)
- [`field.md`](field.md): one labelled control.
- [Named controls and agent actions](../named-controls.md): `Agent::plan` drives several fields in order.
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-field/tests/theme_look.rs::every_density_changes_the_form_gap`
- `lunatui-field/tests/form.rs::each_field_gets_a_label_an_input_and_a_message_row`
- `lunatui-field/tests/form.rs::tab_walks_the_fields_in_order_and_wraps`
- `examples/graphite_form_controls.rs::keyboard_and_named_actions_edit_the_same_task`
- `examples/graphite_form_controls.rs::graphite_fields_keep_the_cell_hit_map_and_paint_the_focused_caret`
