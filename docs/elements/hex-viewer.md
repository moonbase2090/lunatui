# HexViewer

A hex dump of a byte slice: an offset column, the bytes in hex and the same bytes as ASCII, with a cursor, a selection and a scrollbar.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::HexViewer`, `lunatui_widgets::HexViewerState` |
| Crate | `lunatui-widgets` |
| Feature | `hex-viewer` (off by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/hex_viewer.rs` |
| Role | none |
| Agent actions | none |
| State | `HexViewerState`, kept by the application between frames |
| Checked at | 0.1.48 |

## When to use

Use `HexViewer` to inspect bytes: a binary file, a packet, a memory dump. Only the visible rows are drawn, so the slice can be as long as you like. For text, use [`code-view.md`](code-view.md). For output from a program with escape sequences, use `PseudoTerminal`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{HexViewer, HexViewerState, Widget};

let data = b"Hello, bytes!\n";
let mut state = HexViewerState::new();
let area = Rect::new(0, 0, 76, 10);

let viewer = HexViewer::new(data).header(true).view(&state);
viewer.sync(area, &mut state);
viewer.render(area, &mut cx);

// In the event step:
state.move_right(false);
```

Call `sync` each frame before moving, so the state knows the data length, the row length and the number of visible rows.

## Construction

`HexViewer`:

| Method | Default | Effect |
|---|---|---|
| `new` | offset 0, 16 bytes per row, group of 8, top row 0, no cursor, no selection, no header, scrollbar on, `Normal` | A viewer of the bytes. |
| `base_offset` | `0` | The address shown for the first byte, to show a window into a larger file. |
| `bytes_per_row` | `16` | Bytes in a row. At least one. |
| `group` | `8` | An extra space every that many bytes. Zero turns grouping off. |
| `view` | | Takes the top row, cursor and selection from a `HexViewerState`. |
| `top_row` | `0` | The first visible row. |
| `cursor` | none | The byte under the cursor. |
| `selection` | none | The selected byte range. |
| `header` | `false` | A header row labeling each column. |
| `scrollbar` | `true` | A vertical scrollbar in the last column when the rows do not fit. |
| `state` | `WidgetState::Normal` | `Focused` colors the cursor with the focus ring; `Disabled` dims every byte and shows no cursor or selection. |
| `style` | none | Draws offsets and bytes in this style instead of theme tokens. The cursor and selection keep theirs. |
| `row_count` | | The number of rows the data takes. |
| `row_width` | | The cells one row takes, from the offset to the last ASCII column, without the scrollbar. |
| `fitting_bytes_per_row` | | The most bytes per row whose rows fit a width, in whole groups when grouping is on; at least one. |
| `sync` | | Records the data length, row length and visible rows in a `HexViewerState`, keeping the cursor on a byte and on screen. |
| `byte_at` | | The byte drawn at a cell in the hex or the ASCII column, for mouse selection. |

## Appearance and states

Offsets and zero bytes are dimmed `TextPrimary`. Printable ASCII, space included, is `TextPrimary`. Control bytes such as tabs and newlines are `Warn`. Bytes from `0x80` up are `Accent`. Selected bytes, and the spaces between them, are on `Surface1`. The cursor is filled with `Accent`, or `FocusRing` when focused, and marks its byte in both columns; its text is whichever of `Surface0` and `TextPrimary` contrasts more with the fill. The cursor wins over the selection. Cells keep the background under the viewer except where the selection or cursor sets one.

## Layout

A row is the offset, the hex bytes, then the ASCII. The offset column is wide enough for the largest offset, up to sixteen digits. A narrow area cuts the row at its edge. When the rows do not fit, a scrollbar takes the last column from the ASCII. A one-row area with a header shows only the header, an area with no rows draws nothing, and empty data draws only the header. `measure` fits the rows and the scrollbar. `byte_at` follows the area, the header, the scroll and the scrollbar, and a resized row.

## Input and state

`HexViewerState` is kept by the application. Moves keep the cursor on screen. A move with `extend` set grows the selection from where the cursor was; without it the selection is cleared.

| Method | Effect |
|---|---|
| `new` | The cursor on the first byte, nothing selected, scrolled to the top. |
| `cursor` | The index of the byte under the cursor. |
| `top_row` | The first visible row. |
| `selection` | The selected bytes, from the anchor to the cursor inclusive, or `None`. |
| `move_to` | Moves the cursor to a byte. |
| `move_left` and `move_right` | One byte left or right. |
| `move_up` and `move_down` | One row up or down; down stops on the last byte and the last row. |
| `page_up` and `page_down` | By the visible rows; one row before the first `sync`. |
| `row_start` and `row_end` | To the start or end of the cursor's row. |
| `to_start` and `to_end` | To the first or last byte. |
| `select_all` | Selects every byte, once the state is synced. |
| `clear_selection` | Clears the selection. |
| `scroll_up` and `scroll_down` | Scrolls rows and leaves the cursor where it is until the next move. |

Before the first `sync`, moves use sixteen-byte rows.

## Named control and agent

`HexViewer` has no accessibility role and no agent action. An agent reads the bytes from the application's data. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Rows | Show the offset, hex bytes and ASCII. | `lunatui-widgets/tests/hex_viewer.rs::rows_show_the_offset_the_hex_bytes_and_the_ascii` |
| Area offset | Moves every column. | `lunatui-widgets/tests/hex_viewer.rs::the_area_offset_moves_every_column` |
| Narrow area | Cuts the row at its edge. | `lunatui-widgets/tests/hex_viewer.rs::a_narrow_area_cuts_the_row_at_its_edge` |
| Byte kinds | Take their theme colors. | `lunatui-widgets/tests/hex_viewer.rs::byte_kinds_take_their_theme_colors` |
| Cursor | Marks its byte in both columns. | `lunatui-widgets/tests/hex_viewer.rs::the_cursor_marks_its_byte_in_both_columns` |
| Selection | Shades its bytes and the spaces between them. | `lunatui-widgets/tests/hex_viewer.rs::a_selection_shades_its_bytes_and_the_spaces_between_them` |
| Selection across a group | Shades the group gap. | `lunatui-widgets/tests/hex_viewer.rs::a_selection_across_a_group_shades_the_group_gap` |
| Selection at a row end | Does not shade past it. | `lunatui-widgets/tests/hex_viewer.rs::a_selection_does_not_shade_past_the_end_of_a_row` |
| Cursor over selection | The cursor wins. | `lunatui-widgets/tests/hex_viewer.rs::the_cursor_wins_over_the_selection` |
| Disabled | Dims every byte and hides the marks. | `lunatui-widgets/tests/hex_viewer.rs::a_disabled_viewer_dims_every_byte_and_hides_the_marks` |
| Explicit style | Replaces the byte colors but not the cursor. | `lunatui-widgets/tests/hex_viewer.rs::an_explicit_style_replaces_the_byte_colors_but_not_the_cursor` |
| Header | Labels each column. | `lunatui-widgets/tests/hex_viewer.rs::the_header_labels_each_column` |
| Header past sixteen columns | Labels keep counting. | `lunatui-widgets/tests/hex_viewer.rs::header_labels_past_sixteen_columns_count_on` |
| No rows | Draws nothing. | `lunatui-widgets/tests/hex_viewer.rs::an_area_with_no_rows_draws_nothing` |
| Header only | One row with a header shows the header. | `lunatui-widgets/tests/hex_viewer.rs::a_one_row_area_with_a_header_shows_only_the_header` |
| Base offset | Numbers the rows and widens the column. | `lunatui-widgets/tests/hex_viewer.rs::the_base_offset_numbers_the_rows_and_widens_the_column` |
| Largest offset | Fits in sixteen digits. | `lunatui-widgets/tests/hex_viewer.rs::the_largest_offset_fits_in_sixteen_digits` |
| Row and group sizes | Can be resized. | `lunatui-widgets/tests/hex_viewer.rs::rows_and_groups_can_be_resized` |
| Row width | Follows the layout, as does the fitting row. | `lunatui-widgets/tests/hex_viewer.rs::the_row_width_and_fitting_row_follow_the_layout` |
| Scrolling | Rows scroll with the top row and a scrollbar. | `lunatui-widgets/tests/hex_viewer.rs::rows_past_the_area_scroll_with_the_top_row_and_a_scrollbar` |
| Scrollbar | Takes the last column from the ASCII. | `lunatui-widgets/tests/hex_viewer.rs::the_scrollbar_takes_the_last_column_from_the_ascii` |
| Rows that fit | No scrollbar. | `lunatui-widgets/tests/hex_viewer.rs::rows_that_fit_draw_no_scrollbar` |
| Empty data | Draws only the header. | `lunatui-widgets/tests/hex_viewer.rs::empty_data_draws_nothing_but_the_header` |
| `byte_at` | Finds bytes in both columns. | `lunatui-widgets/tests/hex_viewer.rs::byte_at_finds_bytes_in_both_columns` |
| `byte_at` offsets | Follows the area, header, scroll and scrollbar. | `lunatui-widgets/tests/hex_viewer.rs::byte_at_follows_the_area_header_scroll_and_scrollbar` |
| `measure` | Fits the rows and the scrollbar. | `lunatui-widgets/tests/hex_viewer.rs::measure_fits_the_rows_and_the_scrollbar` |
| New state | Starts on the first byte. | `lunatui-widgets/tests/hex_viewer.rs::a_new_state_starts_on_the_first_byte` |
| Moves before a sync | Use sixteen-byte rows. | `lunatui-widgets/tests/hex_viewer.rs::moves_before_a_sync_use_sixteen_byte_rows` |
| Moving down | Stops on the last byte and the last row. | `lunatui-widgets/tests/hex_viewer.rs::moving_down_stops_on_the_last_byte_and_the_last_row` |
| Pages | Move by the visible rows. | `lunatui-widgets/tests/hex_viewer.rs::pages_move_by_the_visible_rows` |
| Row start and end | Stay on the row. | `lunatui-widgets/tests/hex_viewer.rs::row_start_and_end_stay_on_the_row` |
| Start and end | Jump to the first and last bytes. | `lunatui-widgets/tests/hex_viewer.rs::start_and_end_jump_to_the_first_and_last_bytes` |
| Extending moves | Select from the anchor to the cursor. | `lunatui-widgets/tests/hex_viewer.rs::extending_moves_select_from_the_anchor_to_the_cursor` |
| `select_all` | Covers every byte once synced. | `lunatui-widgets/tests/hex_viewer.rs::select_all_covers_every_byte_once_synced` |
| Empty data | Nothing to select. | `lunatui-widgets/tests/hex_viewer.rs::empty_data_leaves_nothing_to_select` |
| Scrolling | Leaves the cursor until the next move. | `lunatui-widgets/tests/hex_viewer.rs::scrolling_leaves_the_cursor_until_the_next_move` |
| Resize | Keeps the cursor on screen. | `lunatui-widgets/tests/hex_viewer.rs::a_resize_keeps_the_cursor_on_screen` |
| Cursor text | Takes the more readable of two text tokens. | `lunatui-widgets/tests/hex_viewer.rs::cursor_text_takes_the_more_readable_of_the_two_text_tokens` |
| Background | Bytes keep the background under the viewer. | `lunatui-widgets/tests/hex_viewer.rs::bytes_keep_the_background_under_the_viewer` |
| Agent reads the bytes | No role or action exists for it. | `no test yet` |

## Related

- [`code-view.md`](code-view.md): text with line numbers.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/hex_viewer.rs::rows_show_the_offset_the_hex_bytes_and_the_ascii`
- `lunatui-widgets/tests/hex_viewer.rs::the_cursor_marks_its_byte_in_both_columns`
- `lunatui-widgets/tests/hex_viewer.rs::extending_moves_select_from_the_anchor_to_the_cursor`
