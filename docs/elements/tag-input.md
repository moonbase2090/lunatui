# TagInput

Tags drawn as chips that wrap across rows, each with a `×`, followed by a text field for the next one.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::TagInput`, `lunatui_widgets::TagState` |
| Crate | `lunatui-widgets` |
| Feature | `tag-input` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/tag_input.rs` |
| Role | none of its own; wrap it in a `NamedControl` with `AccessibilityRole::TagInput` |
| Agent actions | `focus`, `set_value`, `activate` |
| State | `TagState` for an application that lets an agent drive the field; otherwise the application keeps the tags, the text, the caret and the selected chip |
| Checked at | 0.1.50 |

## When to use

Use `TagInput` for a list of short labels the person builds by typing: recipients, labels, keywords. For one value, use `TextInput`. For a choice from known options, use `ComboBox` or `Select`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{TagInput, TagState, Widget, WidgetState};

let tags = vec![String::from("urgent"), String::from("later")];
TagInput::new(&tags, text.as_str(), caret)
    .placeholder("Add a label")
    .selected(None)
    .state(WidgetState::Focused)
    .render(Rect::new(0, 0, 30, 3), &mut cx);

// On Enter:
TagInput::<String>::commit(&mut tags, &mut text);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | no placeholder, nothing selected, `Normal` state | Chips for the tags and a field showing the text with the caret at a byte index (moved back to a character boundary, and to the end when past it). |
| `placeholder` | none | Dim text shown while there are no tags and the field is empty. |
| `selected` | none | The chip highlighted for removal. With none, the caret shows in the field instead. |
| `state` | `WidgetState::Normal` | Focused draws the caret or the selected chip in the accent color; disabled dims everything. |
| `TagState::new` | no typed text | A field holding the tags. |
| `tags` | | The committed tags, in order. |
| `text` | | The text typed so far and not yet committed. |

## Appearance and states

Each chip is the label between padding with a `×`, on `surface.1`; the selected chip is `surface.1` text on an `accent` fill. The cross is dimmed. The field is `surface.0`, with the typed text, or the placeholder dimmed while there are no tags and no text. Focused, with no chip selected, an inverted cell shows the caret. Disabled dims the chips and the field.

## Layout

Chips flow left to right and wrap to the next row; the field follows the last chip on its row, or starts its own row when fewer than eight columns remain. A chip wider than the area is clipped; its cross is kept while the clipped cell is at least four columns wide and dropped below that. When the chips need more rows than the area has, the last rows are shown so the field stays in view. `rows` reports the rows needed for a width, and `measure` reports it for the area.

## Input and state

The application owns the tags, the text, the caret and which chip is selected, and handles keys. These functions are the rules it applies:

| Method | Effect |
|---|---|
| `commit` | Turns the typed text into a tag: trims it, and adds it unless it is empty or already a tag. Clears the text either way and returns whether a tag was added. |
| `step` | Moves the selection one step: back goes toward the first chip (from the field, to the last chip), otherwise toward the field (from the last chip, to the field, shown as `None`). It stops at the first chip. |
| `rows` | The rows the chips and the field need in a width. |
| `field_area` | The cells of the text field in an area, or an empty rectangle when it is scrolled out. |
| `tag_at` | The chip at a point, if any. |
| `remove_at` | The chip whose `×` is at a point, if any. |

## Named control and agent

`TagInput` has no role of its own. Wrap it in a `NamedControl` with the role `TagInput`. The role takes `focus`, `set_value` and `activate`. An application that lets an agent drive the field keeps a `TagState` and applies requests with `Act`: `set_value` replaces the typed text, and `activate` commits it as a tag, the way Enter does. A duplicate or empty text is dropped. `activate` with an empty text buffer is `Outcome::Handled`; whitespace-only text is not empty before it is trimmed, so it is cleared and the outcome is `Outcome::Changed`. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Chips and field | Share a row while they fit. | `lunatui-widgets/tests/tag_input.rs::chips_and_the_field_share_a_row_while_they_fit` |
| Chips wrap | To the next row, and the field follows the last chip. | `lunatui-widgets/tests/tag_input.rs::chips_wrap_to_the_next_row_and_the_field_follows_the_last_chip` |
| Field with too little room | Starts its own row. | `lunatui-widgets/tests/tag_input.rs::a_field_with_too_little_room_starts_its_own_row` |
| Chip wider than the area | Clipped. | `lunatui-widgets/tests/tag_input.rs::a_chip_wider_than_the_area_is_clipped` |
| Placeholder | Shows only without tags and text. | `lunatui-widgets/tests/tag_input.rs::a_placeholder_shows_only_without_tags_and_text` |
| Long text | Clipped to the field. | `lunatui-widgets/tests/tag_input.rs::long_text_is_clipped_to_the_field` |
| Focused field | Draws the caret inverted. | `lunatui-widgets/tests/tag_input.rs::the_focused_field_draws_the_caret_inverted` |
| Caret inside a character | Stays on a character boundary. | `lunatui-widgets/tests/tag_input.rs::the_caret_stays_on_a_character_boundary` |
| Caret past the end of the field | Not drawn. | `lunatui-widgets/tests/tag_input.rs::the_caret_is_not_drawn_past_the_end_of_the_field` |
| Selected chip | Highlighted, and hides the caret. | `lunatui-widgets/tests/tag_input.rs::a_selected_chip_is_highlighted_and_hides_the_caret` |
| Chip colors | Raised surface with a dim cross. | `lunatui-widgets/tests/tag_input.rs::chips_use_the_raised_surface_and_a_dim_cross` |
| Disabled | Dims chips and the field. | `lunatui-widgets/tests/tag_input.rs::a_disabled_input_dims_chips_and_the_field` |
| `rows` and `measure` | Report what the chips need. | `lunatui-widgets/tests/tag_input.rs::rows_and_measure_report_what_the_chips_need` |
| `tag_at` and `remove_at` | Find chips and their crosses. | `lunatui-widgets/tests/tag_input.rs::tag_at_and_remove_at_find_chips_and_their_crosses` |
| Clipped chip | Keeps its cross while its cell is at least four columns wide; below that it has no cross. The test covers a six-column area. | `lunatui-widgets/tests/tag_input.rs::a_clipped_chip_keeps_its_cross` |
| `field_area` | Is the rest of the last chip row. | `lunatui-widgets/tests/tag_input.rs::field_area_is_the_rest_of_the_last_chip_row` |
| More rows than the area | Shows the last rows; hit testing follows. | `lunatui-widgets/tests/tag_input.rs::too_many_rows_show_the_last_ones_and_hit_testing_follows` |
| Empty area | Draws nothing. | `lunatui-widgets/tests/tag_input.rs::an_empty_area_draws_nothing` |
| `step` | Moves between the field and the chips. | `lunatui-widgets/tests/tag_input.rs::step_moves_between_the_field_and_the_chips` |
| `commit` | Adds a trimmed new tag and clears the text. | `lunatui-widgets/tests/tag_input.rs::commit_adds_a_trimmed_new_tag_and_clears_the_text` |
| Chips ending at the edge | The field may end exactly at the edge. | `lunatui-widgets/tests/tag_input.rs::chips_and_the_field_may_end_exactly_at_the_edge` |
| Caret at the start of a field in the first column | Drawn. | `lunatui-widgets/tests/tag_input.rs::the_caret_at_the_start_of_a_field_in_the_first_column_is_drawn` |
| Caret in a wider grid | Stops at the field edge. | `lunatui-widgets/tests/tag_input.rs::the_caret_stops_at_the_field_edge_inside_a_wider_grid` |
| Agent types and commits a tag | `SetValue` replaces the typed text, `Activate` commits it, a duplicate is dropped, and a second `Activate` is `Outcome::Handled`. | `lunatui-widgets/tests/agent_act_widgets.rs::an_agent_types_a_tag_and_commits_it_and_a_duplicate_is_dropped` |
| Role takes focus, set_value and activate | The snapshot lists the three actions. | `lunatui-widgets/tests/agent_act_widgets.rs::the_new_roles_offer_the_actions_their_widgets_take` |

## Related

- [`text-input.md`](text-input.md): a single value.
- [`combo-box.md`](combo-box.md): choose from known options.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/tag_input.rs::commit_adds_a_trimmed_new_tag_and_clears_the_text`
- `lunatui-widgets/tests/agent_act_widgets.rs::an_agent_types_a_tag_and_commits_it_and_a_duplicate_is_dropped`
