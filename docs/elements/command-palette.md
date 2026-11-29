# CommandPalette

A centred command palette: a query field over the commands that match it, drawn in a popup with a faded screen behind.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::CommandPalette`, `lunatui_widgets::PaletteEntry` |
| Crate | `lunatui-widgets` |
| Feature | `command-palette` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/command_palette.rs` |
| Role | none |
| Agent actions | none |
| State | none; the application keeps the query, its caret and the selected position |
| Checked at | 0.1.48 |

## When to use

Use `CommandPalette` to let a person find and run a command by typing a few of its letters. For a filtered choice inside a form, use [`combo-box.md`](combo-box.md). For a list of the keys available now, use [`key-hint-bar.md`](key-hint-bar.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{CommandPalette, PaletteEntry, SearchBox, Widget};

let entries = [
    PaletteEntry::new("Open file").shortcut("Ctrl+O"),
    PaletteEntry::new("Save file").detail("write to disk").shortcut("Ctrl+S"),
];
let palette = CommandPalette::new(query.as_str(), caret, &entries).selected(Some(0));
palette.render(Rect::new(0, 0, 80, 24), &mut cx);

// Up and Down through the matches:
let found = palette.matches();
selected = SearchBox::step(selected, found.len(), true);
// On Enter, run the entry found[position].index.
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | placeholder `Type a command`, nothing selected, eight rows, 62 columns wide, rounded border, backdrop 0.55 | A palette over the entries showing the query with its caret at a byte index. |
| `placeholder` | `Type a command` | Dimmed text shown while the query is empty. |
| `selected` | none | The highlighted position among `matches`. |
| `max_rows` | `8` | The most entry rows shown at once, at least one. |
| `width` | 62 | The panel width in columns, including the border. |
| `title` | none | A title on the top border. |
| `border_type` | `BorderType::Rounded` | The border line style. |
| `backdrop` | `0.55` | How far the screen behind fades, from `0.0` to `1.0`. |
| `PaletteEntry::new` | no detail, no shortcut | An entry with a title, matched against the query. |
| `detail` | none | Muted text after the title, not matched against the query. |
| `shortcut` | none | The key hint drawn at the right edge, such as `Ctrl+S`. |
| `title` | | On a `PaletteEntry`: the entry's title. |

## Appearance and states

The panel is a popup with a `›` prompt row on top and one row per matching entry below. The prompt is accent colored and bold; the query is `text.primary` on `surface.1`, or the placeholder dimmed while empty; a dimmed count (`N commands`) is on the right of the prompt row when there is room. The selected row is filled with the accent. Matched characters are highlighted in the accent color, bold. Details are muted, and the shortcut sits at the right edge with a blank cell before the border. With no match the list says `No matching commands`.

## Layout

The panel is centred in the area and fits a small area; oversized hints and tiny panels do not escape the panel. A zero-sized area draws nothing. Rows scroll to keep the selected one in view, and the query scrolls to keep its caret visible. A detail starts two columns after the title and clips before the shortcut. `area` gives the cells the panel covers inside an area.

## Input and state

`CommandPalette` takes no events. The application keeps the query, the caret and the selected position among the matches and handles keys. Entries match when the query's characters appear in order, with gaps allowed and whitespace ignored. ASCII case is ignored unless the query contains an uppercase letter. Results keep entry order, and matching graphemes are highlighted whole, so a combining sequence or emoji is never split. Details and shortcuts are not searched.

| Method | Effect |
|---|---|
| `matches` | A `SearchMatch` record for each entry that matches the query, in entry order: the entry's index and the byte ranges to highlight. Run `matches()[selected].index` on Enter. |
| `area` | The cells the panel covers inside an area. |
| `layer` | The palette's layer for the application's layer stack: a modal layer over the panel. Esc closes it and a press outside it is dropped. When an opener is supplied, focus goes back to it on close; with `None`, no focus is returned. |
| `entry_at` | The position among `matches` of the row drawn at a point inside an area. |
| `SearchBox::step` | Moves the selection through the matches, wrapping around. |

## Named control and agent

`CommandPalette` has no accessibility role and no agent action today, so an agent cannot open it, type in it or run a command through `Agent::act`. An agent can reach the same commands through [`key-hint-bar.md`](key-hint-bar.md), which registers each drawn hint as a button. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Query field | An empty query lists every entry with shortcuts. | `lunatui-widgets/tests/command_palette.rs::an_empty_query_lists_every_entry_with_shortcuts` |
| Matching | The query filters and counts matches. | `lunatui-widgets/tests/command_palette.rs::the_query_filters_and_counts_matches` |
| Matching | No match says so. | `lunatui-widgets/tests/command_palette.rs::no_match_says_so` |
| Appearance | The selected row is filled with the accent. | `lunatui-widgets/tests/command_palette.rs::the_selected_row_is_filled_with_the_accent` |
| Matching | Matched text is highlighted. | `lunatui-widgets/tests/command_palette.rs::matched_text_is_highlighted` |
| Scrolling | Rows scroll to keep the selection visible. | `lunatui-widgets/tests/command_palette.rs::rows_scroll_to_keep_the_selection_visible` |
| Pointer | Clicks map to positions among the matches. | `lunatui-widgets/tests/command_palette.rs::clicks_map_to_positions_among_the_matches` |
| Keyboard | Stepping wraps through the matches. | `lunatui-widgets/tests/command_palette.rs::stepping_wraps_through_the_matches` |
| Layout | The panel is centred and fits a small area. | `lunatui-widgets/tests/command_palette.rs::the_panel_is_centred_and_fits_a_small_area` |
| Layout | A zero sized area draws nothing. | `lunatui-widgets/tests/command_palette.rs::a_zero_sized_area_draws_nothing` |
| Matching | Fuzzy matching finds ordered characters and their byte ranges. | `lunatui-widgets/tests/command_palette.rs::fuzzy_matching_finds_ordered_characters_and_their_byte_ranges` |
| Matching | Matching ignores ascii case unless query contains uppercase. | `lunatui-widgets/tests/command_palette.rs::matching_ignores_ascii_case_unless_query_contains_uppercase` |
| Layout | Details and shortcuts are not command search text. | `lunatui-widgets/tests/command_palette.rs::details_and_shortcuts_are_not_command_search_text` |
| Matching | Unicode matches highlight whole graphemes. | `lunatui-widgets/tests/command_palette.rs::unicode_matches_highlight_whole_graphemes` |
| Query field | The query scrolls to keep its caret visible. | `lunatui-widgets/tests/command_palette.rs::the_query_scrolls_to_keep_its_caret_visible` |
| Query field | Caret inside an emoji or combining sequence keeps the whole grapheme. | `lunatui-widgets/tests/command_palette.rs::caret_inside_an_emoji_or_combining_sequence_keeps_the_whole_grapheme` |
| Pointer | Click geometry respects nonzero origins and panel borders. | `lunatui-widgets/tests/command_palette.rs::click_geometry_respects_nonzero_origins_and_panel_borders` |
| Appearance | Out of range selection returns to the top without highlighting. | `lunatui-widgets/tests/command_palette.rs::out_of_range_selection_returns_to_the_top_without_highlighting` |
| Layout | Oversized hints and tiny panels do not escape the panel. | `lunatui-widgets/tests/command_palette.rs::oversized_hints_and_tiny_panels_do_not_escape_the_panel` |
| Layout | Title border placeholder and width are configurable. | `lunatui-widgets/tests/command_palette.rs::title_border_placeholder_and_width_are_configurable` |
| Matching | Whitespace is ignored even when the title has no spaces. | `lunatui-widgets/tests/command_palette.rs::whitespace_is_ignored_even_when_the_title_has_no_spaces` |
| Layout | Details have two columns after the title and clip before shortcuts. | `lunatui-widgets/tests/command_palette.rs::details_have_two_columns_after_the_title_and_clip_before_shortcuts` |
| Layout | The shortcut has a blank cell before the right border. | `lunatui-widgets/tests/command_palette.rs::the_shortcut_has_a_blank_cell_before_the_right_border` |
| Pointer | Rightmost list cell is clickable but the right border is not. | `lunatui-widgets/tests/command_palette.rs::rightmost_list_cell_is_clickable_but_the_right_border_is_not` |
| Matching | Query and match count have a blank column between them. | `lunatui-widgets/tests/command_palette.rs::query_and_match_count_have_a_blank_column_between_them` |
| Agent drives the palette | No role or action exists for it. | `no test yet` |
| Prompt, query, placeholder and count styles | The prompt is accent and bold; the query is `text.primary` on `surface.1`; the placeholder and count are dimmed. | `no test yet` |
| Default backdrop | A fade of 0.55 behind the panel. | `no test yet` |
| `layer` | Esc closes the modal layer, a press outside is dropped, and focus returns to the opener when one is given. The generic layer stack tests cover layers; none builds this palette's layer. | `no test yet` |

## Related

- [`key-hint-bar.md`](key-hint-bar.md): the keys available now, with agent buttons.
- [`search-box.md`](search-box.md): `SearchMatch` and `SearchBox::step`.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/command_palette.rs::fuzzy_matching_finds_ordered_characters_and_their_byte_ranges`
- `lunatui-widgets/tests/command_palette.rs::clicks_map_to_positions_among_the_matches`
