# SearchBox

A one-row search field: a prompt, the query (or a placeholder while it is empty), a match count and a clear button, with a matcher that filters a list and reports the ranges to highlight.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::SearchBox`, `lunatui_widgets::SearchMatch` |
| Crate | `lunatui-widgets` |
| Feature | `search-box` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/search_box.rs` |
| Role | none of its own; wrap it in a `NamedControl` with `AccessibilityRole::TextInput` |
| Agent actions | `focus`, `set_value` |
| State | none; the application keeps the query `String` and the caret |
| Checked at | 0.1.48 |

## When to use

Use `SearchBox` to filter a list as the person types, or to step through matches in a document. It draws the field and filters; it does not read keys. For a plain field, use `TextInput`. For a filtered drop-down choice, use `ComboBox`, which builds on this matcher.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{SearchBox, Widget, WidgetState};

let found = SearchBox::filter(&names, &query);
let active = SearchBox::step(None, found.len(), true);
SearchBox::new(query.as_str(), caret)
    .placeholder("Search")
    .matches(active, found.len())
    .state(WidgetState::Focused)
    .render(Rect::new(0, 0, 30, 1), &mut cx);
```

`names` is the application's `Vec<String>`, `query` its text and `caret` a byte index into it.

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | empty placeholder, no count, `Normal` state | A field showing the query with the caret at a byte index, moved back to a character boundary and to the end when past it. |
| `placeholder` | none | Dim text shown while the query is empty. |
| `matches` | no count | The number of matches and which one is active (a zero-based index). |
| `state` | `WidgetState::Normal` | Focused draws the prompt in the accent color and shows the caret; disabled dims everything. |
| `style` | none | Draws the query in the style's foreground instead of the theme text color. |

## Appearance and states

The row is `surface.1`. The prompt `/` is `accent`: dimmed unless focused, bold when focused. The query is `text.primary`. The count shows "No matches" in `fail`, a one-based position (`2 of 5`) when an active match is named, `1 match` or `N matches` otherwise, dimmed. The clear button ` × ` appears once the query is not empty and the row is wide enough. When focused with a caret inside the field, the caret is an inverted cell. Disabled dims every part.

## Layout

The widget is one row high and measures as the available width. The prompt takes the first columns and the query starts at the fourth. The count is right-aligned before the clear button and is dropped when it would crowd the query. The clear button needs twelve columns. `clear_area` and `query_area` give the cells to hit test and to draw the query in.

## Input and state

The application owns the query and the caret and handles keys. These functions are the rules it applies:

| Method | Effect |
|---|---|
| `filter` | A `SearchMatch` record for each item that matches, in order: the item's index in the slice and the byte ranges to highlight. The query is split on whitespace and an item matches when it contains every term. A term ignores ASCII case unless it has an uppercase letter. An empty query matches every item. |
| `step` | The match after (or before) the current one out of the total, wrapping around. From `None`, forward gives the first and backward the last; `None` when there are no matches. |
| `put_highlighted` | Draws text with the byte ranges in the hit style, cut to a width. The ranges are those of a `SearchMatch`. |
| `clear_area` | The cells of the clear button, empty while the query is empty or the row is narrower than twelve columns. |
| `query_area` | The cells the query is drawn in, between the prompt and the count. |
| `SearchMatch::new` | A match built by a caller that runs its own matcher, to pass to `ComboBox`. |

## Named control and agent

`SearchBox` has no role of its own. Wrap it in a `NamedControl` with the role `TextInput` and a name. An agent may `focus` it or `set_value` it with new query text. The application takes the request with `Agent::take`, replaces its query `String` with `Act`, and puts the caret at a valid byte index. `SearchBox` has no `act` of its own. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Row layout | A prompt, the query and a clear button. | `lunatui-widgets/tests/search_box.rs::the_row_shows_a_prompt_the_query_and_a_clear_button` |
| Empty query with a placeholder | The placeholder shows, dimmed, only while the query is empty. | `lunatui-widgets/tests/search_box.rs::a_placeholder_shows_only_while_the_query_is_empty` |
| Count | Right-aligned, before the clear button. | `lunatui-widgets/tests/search_box.rs::the_count_is_right_aligned_before_the_clear_button` |
| Count with an empty query | Shown without a clear button. | `lunatui-widgets/tests/search_box.rs::the_count_shows_without_a_clear_button_while_the_query_is_empty` |
| Count would crowd the query | The count is dropped. | `lunatui-widgets/tests/search_box.rs::the_count_is_dropped_when_it_would_crowd_the_query` |
| Under twelve columns | The clear button is dropped. | `lunatui-widgets/tests/search_box.rs::narrow_rows_drop_the_clear_button` |
| `clear_area` and `query_area` | They split the row. | `lunatui-widgets/tests/search_box.rs::the_areas_split_the_row` |
| Long query | Clipped to the field. | `lunatui-widgets/tests/search_box.rs::long_queries_are_clipped_to_the_field` |
| State colors | Follow the state: focused bolds the prompt, disabled dims everything, no matches is `fail`. | `lunatui-widgets/tests/search_box.rs::colors_follow_the_state` |
| Positive count | Dimmed, not failing. | `lunatui-widgets/tests/search_box.rs::a_positive_count_is_dimmed_not_failing` |
| Explicit `style` | Colors the query. | `lunatui-widgets/tests/search_box.rs::an_explicit_style_colors_the_query` |
| Focused caret | An inverted cell. | `lunatui-widgets/tests/search_box.rs::the_caret_is_an_inverted_cell_when_focused` |
| Caret at the end or in an empty field | Sits on a blank cell. | `lunatui-widgets/tests/search_box.rs::the_caret_at_the_end_or_in_an_empty_field_sits_on_a_blank_cell` |
| Caret inside a character | Moved back to a character boundary. | `lunatui-widgets/tests/search_box.rs::the_caret_moves_back_to_a_character_boundary` |
| Caret past the end of the field | Not drawn. | `lunatui-widgets/tests/search_box.rs::the_caret_is_not_drawn_past_the_end_of_the_field` |
| `filter` terms | Match in any order and report ranges. | `lunatui-widgets/tests/search_box.rs::filter_matches_terms_in_any_order_and_reports_ranges` |
| `filter` case | Smart case: a term with an uppercase letter matches exactly. | `lunatui-widgets/tests/search_box.rs::filter_uses_smart_case` |
| `filter` with an empty query | Returns every item. | `lunatui-widgets/tests/search_box.rs::filter_returns_every_item_for_an_empty_query` |
| `filter` repeated terms | Finds every occurrence and merges overlaps. | `lunatui-widgets/tests/search_box.rs::filter_finds_every_occurrence_and_merges_overlaps` |
| `filter` non-ASCII text | Ranges are byte ranges. | `lunatui-widgets/tests/search_box.rs::filter_handles_non_ascii_text` |
| `filter` on owned strings | Works on `String` items. | `lunatui-widgets/tests/search_box.rs::filter_works_on_owned_strings` |
| `step` | Wraps through the matches, and gives `None` for none. | `lunatui-widgets/tests/search_box.rs::step_wraps_through_the_matches` |
| `put_highlighted` | Draws the ranges in the hit style. | `lunatui-widgets/tests/search_box.rs::highlighted_text_draws_the_ranges_in_the_hit_style` |
| `put_highlighted` bad ranges | Cut to the width; bad ranges are skipped. | `lunatui-widgets/tests/search_box.rs::highlighted_text_is_cut_to_the_width_and_skips_bad_ranges` |
| Empty area | Nothing is drawn. | `lunatui-widgets/tests/search_box.rs::nothing_is_drawn_for_empty_areas_or_outside_the_area` |
| One-column row | Still draws the prompt. | `lunatui-widgets/tests/search_box.rs::a_one_column_row_still_draws_the_prompt` |
| `measure` | The available width on one row. | `lunatui-widgets/tests/search_box.rs::measure_is_the_width_on_one_row` |
| Query field with no room for the count | Gives up the count. | `lunatui-widgets/tests/search_box.rs::the_query_field_gives_up_the_count_when_it_would_leave_no_room` |
| Agent sets the query | The query is a `String`; `Act` replaces it and the application moves the caret. | `no test yet` |

## Related

- [`text-input.md`](text-input.md): a plain one-line field.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/search_box.rs::filter_matches_terms_in_any_order_and_reports_ranges`
- `lunatui-widgets/tests/search_box.rs::step_wraps_through_the_matches`
