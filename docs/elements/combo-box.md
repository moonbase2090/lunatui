# ComboBox

A one-row text field with a drop-down list of the options that match what was typed. The application owns the text, the caret, whether the list is open and which row is active.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::ComboBox` |
| Crate | `lunatui-widgets` |
| Feature | `combo-box` (part of `all-widgets`, not a default feature; it enables `search-box`) |
| Source | `lunatui-widgets/src/combo_box.rs` |
| Role | none of its own; wrap it in a `NamedControl` with `AccessibilityRole::ComboBox` |
| Agent actions | `focus`, `activate`, `set_value` |
| State | none; the application keeps the text, the caret, the open flag and the active row |
| Checked at | 0.1.50 |

## When to use

Use `ComboBox` to choose from a long list by typing to narrow it. For a short fixed list, use `Select`. For a plain filter box with no list, use `SearchBox`. For free text, use `TextInput`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{ComboBox, SearchBox, Widget, WidgetState};

let options = ["Alder", "Birch", "Cedar"];
let found = SearchBox::filter(&options, &text);
ComboBox::new(text.as_str(), caret, &options)
    .placeholder("Tree")
    .with_matches(&found)
    .open(true)
    .active(Some(0))
    .state(WidgetState::Focused)
    .render(Rect::new(0, 0, 24, 8), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | no placeholder, closed, no active row, six rows, `Normal` state | A field showing the text with the caret at a byte index (moved back to a character boundary, and to the end when past it), offering the options. |
| `placeholder` | none | Dim text shown while the field is empty. |
| `open` | `false` | Whether the list of matching options is drawn below the field. |
| `active` | none | The highlighted row, as a position in `matches`. |
| `max_rows` | `6` | The most rows the list may take, at least one. |
| `state` | `WidgetState::Normal` | Focused draws the caret and the arrow in the accent color; disabled dims the field and the list rows, but not the active row. |
| `with_matches` | filter on every draw | Uses the result of `SearchBox::filter` for this text and these options instead of filtering on every draw and hit test. The application keeps it in step with the text. |
| `matches` | | A `SearchMatch` record for each option that matches the text, in order: the option's index and the byte ranges to highlight. Map each record's index back to the options. |

## Appearance and states

The field is `surface.1` with the text in `text.primary`, or the placeholder dimmed while empty, and a chevron (` ▾ ` closed, ` ▴ ` open) in `accent` on the right. The chevron is dimmed unless focused and bold when focused. Focused, an inverted cell shows the caret. The list shows each matching option with the matched part highlighted, the active row in the accent color, and `No matches` when nothing fits. Disabled dims the field and the list rows. The active row keeps its accent fill and is not dimmed.

## Layout

The field is one row. The list takes at most `max_rows` rows and no more than the area's height minus one, scrolled to keep the active row in view. `measure` counts the field and the list. Under eight columns the arrow is dropped. Filtering allocates when the box filters itself: run `SearchBox::filter` when the text changes and pass the result to `with_matches`, and drawing then allocates nothing.

## Input and state

`ComboBox` takes no events. The application edits its text, filters, and moves the active row with `SearchBox::step` over the matches. `field_area`, `list_area` and `option_at` give the cells for hit testing; `option_at` returns a position in `matches`, which the application maps back to an option. `list_area` is empty while the list is closed.

| Method | Effect |
|---|---|
| `field_area` | The row of the text field in an area. |
| `list_area` | The cells of the drop-down list in an area, empty while it is closed. |
| `option_at` | The position in `matches` of the list row at a point, if any. |

## Named control and agent

`ComboBox` has no role of its own. Wrap it in a `NamedControl` with the role `ComboBox` and a name. That role takes `focus`, `activate` and `set_value`. An agent may `set_value` with the text to type; the application takes the request with `Agent::take`, replaces its text `String` with `Act`, moves the caret and refilters. `ComboBox` has no `act` of its own, so choosing among the matches is the application's step. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Closed box | Draws only the field and a down arrow. | `lunatui-widgets/tests/combo_box.rs::a_closed_box_draws_only_the_field_and_a_down_arrow` |
| Open box | Lists the options that match the text. | `lunatui-widgets/tests/combo_box.rs::an_open_box_lists_the_options_that_match` |
| Matched text | Highlighted in the list. | `lunatui-widgets/tests/combo_box.rs::matched_text_is_highlighted_in_the_list` |
| Active row | Filled with the accent color, whatever the state. | `lunatui-widgets/tests/combo_box.rs::the_active_row_is_filled_with_the_accent_color` |
| Active position past the matches | Highlights nothing. | `lunatui-widgets/tests/combo_box.rs::an_active_position_past_the_matches_highlights_nothing` |
| Long list | Scrolls to keep the active row in view. | `lunatui-widgets/tests/combo_box.rs::the_list_scrolls_to_keep_the_active_row_in_view` |
| Area shorter than the list | The list is cut to the area height. | `lunatui-widgets/tests/combo_box.rs::the_list_is_cut_to_the_area_height` |
| Nothing matches | The list says `No matches`. | `lunatui-widgets/tests/combo_box.rs::an_empty_result_says_no_matches` |
| Matching rules | The same as `SearchBox::filter`. | `lunatui-widgets/tests/combo_box.rs::matching_follows_the_search_box_rules` |
| Placeholder | Shows only while the field is empty. | `lunatui-widgets/tests/combo_box.rs::a_placeholder_shows_only_while_the_field_is_empty` |
| Focused arrow | Bold and accented. | `lunatui-widgets/tests/combo_box.rs::the_arrow_is_bold_and_accented_when_focused` |
| Focused caret | Inverts the cell under it. | `lunatui-widgets/tests/combo_box.rs::the_focused_caret_inverts_the_cell_under_it` |
| Caret inside a character | Moved back to a character boundary. | `lunatui-widgets/tests/combo_box.rs::the_caret_moves_back_to_a_character_boundary` |
| Caret beyond the field | Not drawn. | `lunatui-widgets/tests/combo_box.rs::a_caret_beyond_the_field_is_not_drawn` |
| Long text | Clipped before the arrow. | `lunatui-widgets/tests/combo_box.rs::long_text_is_clipped_before_the_arrow` |
| Under eight columns | The arrow is dropped. | `lunatui-widgets/tests/combo_box.rs::narrow_rows_drop_the_arrow` |
| Disabled | Dims the field and the list rows; the test covers a list with no active row. | `lunatui-widgets/tests/combo_box.rs::disabled_dims_the_field_and_the_list` |
| Disabled with an active row | The active row keeps its accent fill and is not dimmed. | `no test yet` |
| `field_area` and `list_area` | They split the box. | `lunatui-widgets/tests/combo_box.rs::the_areas_split_the_box` |
| `option_at` | Maps cells to matches. | `lunatui-widgets/tests/combo_box.rs::option_at_maps_cells_to_matches` |
| `option_at` on a scrolled list | Accounts for scrolling. | `lunatui-widgets/tests/combo_box.rs::option_at_accounts_for_scrolling` |
| `measure` | Counts the field and the list. | `lunatui-widgets/tests/combo_box.rs::measure_counts_the_field_and_the_list` |
| Empty area | Draws nothing. | `lunatui-widgets/tests/combo_box.rs::an_empty_area_draws_nothing` |
| `option_at` on the no-matches row | Finds nothing. | `lunatui-widgets/tests/combo_box.rs::option_at_finds_nothing_in_the_no_matches_row` |
| Active row equal to the match count | Scrolls like no active row. | `lunatui-widgets/tests/combo_box.rs::an_active_row_equal_to_the_match_count_scrolls_like_none` |
| Box one row tall | Draws nothing below it. | `lunatui-widgets/tests/combo_box.rs::a_box_one_row_tall_draws_nothing_below_it` |
| Caret at the last cell | Stops at the last cell of the field. | `lunatui-widgets/tests/combo_box.rs::the_caret_stops_at_the_last_cell_of_the_field` |
| Focused field with no room | Draws no caret. | `lunatui-widgets/tests/combo_box.rs::a_focused_field_without_room_draws_no_caret` |
| `with_matches` | Supplied matches replace filtering. | `lunatui-widgets/tests/combo_box.rs::supplied_matches_replace_filtering` |
| Supplied ranges that do not fit | Are ignored. | `lunatui-widgets/tests/combo_box.rs::supplied_ranges_that_do_not_fit_are_ignored` |
| Agent sets the text | The application replaces its text `String` and moves the caret. | `no test yet` |

## Related

- [`search-box.md`](search-box.md): the matcher and the prompt field.
- [`select.md`](select.md): a fixed list with no typing.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/combo_box.rs::an_open_box_lists_the_options_that_match`
- `lunatui-widgets/tests/combo_box.rs::supplied_matches_replace_filtering`
