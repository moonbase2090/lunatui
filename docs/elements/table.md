# Table and TableState

A table over a row source with constraint-sized columns, a header, styles at every level, and a `TableState` that keeps the cursor, the selected range, the sort and the column widths. This is the engine under `DataTable`.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Table`, `lunatui_widgets::TableState`, `lunatui_widgets::SortDirection`, `lunatui_widgets::CellStyle` |
| Crate | `lunatui-widgets` |
| Feature | always on |
| Source | `lunatui-widgets/src/table.rs`, `lunatui-widgets/src/table_state.rs` |
| Role | none unless `controls` is set; then `AccessibilityRole::Table` for the viewport, `AccessibilityRole::ListItem` per drawn row and `AccessibilityRole::ColumnHeader` per header |
| Agent actions | viewport: `focus`, `scroll` and `toggle`; rows: `focus`, `select`, `activate` and `toggle`; headers: `focus`, `activate` and `set_value`. Applied with `TableState::act_viewport`, `act` and `act_header` |
| State | `TableState` |
| Checked at | 0.1.50 |

## When to use

`Table` is the building block. For an application table in the design-system look (frame, muted bold header, striped rows, accent cursor row, scrollbar and an empty message), use [`data-table.md`](data-table.md), which is the canonical table for applications and is built on this widget. Use `Table` directly when you want to style every part yourself, as ratatui's `Table` allows, or lay the table out without a frame. For one column of rows, use [`list.md`](list.md).

## Quick start

```rust,ignore
use lunatui_core::{Rect, Style};
use lunatui_layout::Constraint;
use lunatui_text::source::VecSource;
use lunatui_widgets::{SortDirection, Table, TableState, Widget};

let source = VecSource::from_rows(vec![
    vec!["api".to_owned(), "120".to_owned()],
    vec!["db".to_owned(), "45".to_owned()],
]);
let mut state = TableState::new();
let area = Rect::new(0, 0, 30, 6);

// Draw with both the view and the state, then keep the state in range.
let table = Table::new(state.view(&source), vec![Constraint::Length(12); 2])
    .header([("Service", Style::new()), ("p95", Style::new())])
    .state(&state);
let rows = table.data_rows(area);
table.render(area, &mut cx);
state.fit(2, rows);

// Sort by the second column, largest first:
state.sort(&source, 1, SortDirection::Descending);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `Table::new` | no header, offset 0, nothing focused, no gap | A table with columns resolved by the layout engine. |
| `style` | `Style::new()` | The default cell style. |
| `highlight_style` | `Style::new()` | The style for the focused row. It replaces the row's other styles; cell styles are still layered on top. |
| `offset` | `0` | The first visible row index. |
| `selected` | none | The focused row. |
| `header` | none | A header row above the data, one title and style per column. |
| `column_styles` | none | Per-column styles layered over the table style. |
| `alignments` | left | Per-column text alignment inside each column. |
| `cell_styles` | none | Per-cell styles (a closure, a nested `Vec`, or a `CellStyle`) layered over the row and column styles. |
| `highlight_symbol` | none | A marker drawn at the left edge of the focused row. Every row reserves its width, so the columns stay aligned. |
| `odd_row_style` | none | A style layered over every odd row across its full width, except the focused row. |
| `row_gap` | `0` | Blank rows left between data rows. |
| `selection` | none | Rows drawn in the selection style, besides the focused row. |
| `selection_style` | `Style::new()` | The style layered over the selected rows other than the focused one. |
| `sort_indicator` | none | Marks a column's header with `▲` or `▼` for its sort direction. |
| `state` | | Applies a `TableState`'s offset, cursor, selection, sort marker and column widths. |
| `controls` | none | Takes `TableControls::new(viewport_id, name, row_ids, header_ids)` and registers the viewport, each header and each drawn row as named controls when the frame has a hit map. A header is a `ColumnHeader` with its width as the value and the sort direction as its checked state. A row is a `ListItem` named by its first cell, with the cursor row marked selected and each row's range membership as its checked state. The viewport is a `Table` with its scroll position, the cursor row as its range, the selected span in its value and whether every row is selected as its checked state. It draws nothing. |
| `sync` | | Records the row count and the data rows that fit in an area in a state. A table reading `TableState::view` borrows the state, so measure first and fit after. |
| `data_rows` | | How many data rows fit in an area below the header, counting row gaps. |
| `column_areas` | | The cells each column is drawn in inside an area, header row included. |
| `column_at` | | The column under a point inside an area. |
| `divider_at` | | The column whose right edge is under a point on the header row, where dragging resizes it. |

## Appearance and states

Graphite fits proportional text within each column, preserves column alignment and draws the sort marker on the active header. The canonical `DataTable` uses the same row renderer inside its frame.

Every row of the area is cleared across its full width, including rows below the last data row, so a second render leaves nothing behind. The focused row's highlight style covers the whole row, gaps included. Column styles are layered over the table style, and cell styles over the row and column styles. The focused row's highlight replaces the row's other styles, with cell styles still layered on top. A `TableState` adds a range selection drawn in the selection style, a sort marker (`▲` or `▼`) after the sorted column's title, and column widths. The marker follows the column's alignment and fits short and centred columns. Cells are read through the source's cell accessor when it has one, and the solved columns are kept between renders of the same area, so a table over such a source draws without allocating.

## Layout

Columns are solved by the layout engine from the constraints, with a gutter between them, and the solved columns follow the area. A table with no columns draws nothing. The header takes the first row when there is one. Data rows below it are drawn from the offset, one per row plus the row gap. Rows past the data are plain, and rows below the area are untouched. `data_rows` counts the header and the gaps.

## Input and state

`TableState` is kept by the application between frames. Rows are counted in the order shown. `sort` orders them by one column's text, comparing numbers by value (a number with a unit such as `10MB` sorts by its value) and other text without regard to case, keeps equal rows in source order and keeps the cursor on the same source row. `view` shows a source in that order and `source_row` maps back. `down` and `up` move the cursor; with `extend` set they select the rows between the anchor and the cursor. Column widths set in the state replace the table's constraints, and the drag methods resize a column from its header divider.

| Method | Effect |
|---|---|
| `TableState::new` | Unsorted, scrolled to the top, without a cursor. |
| `view` | Shows a source in this state's order. |
| `source_row` | The source row shown at a row. |
| `cursor` | The row with the cursor. |
| `offset` | The first row shown. |
| `selection` | The selected rows: from the anchor to the cursor, or the cursor alone. |
| `is_selected` | Whether a row is selected. |
| `selected_source_rows` | The source rows of the selection, in the order shown. |
| `set_cursor` | Puts the cursor on a row, or removes it, and drops any range. |
| `down` | Moves the cursor down by some rows, starting at the first row when there is none. |
| `up` | Moves the cursor up by some rows, starting at the first row when there is none. |
| `page_down` | Moves down by one screen of rows. |
| `page_up` | Moves up by one screen of rows. |
| `select_all` | Selects every row, with the cursor on the last. |
| `act_viewport` | Applies an agent's `scroll` or `toggle` to the viewport: `scroll` moves the view and stops at either end, moving a cursor the view would hide to the nearest row in view; `toggle` selects every row, or drops the range down to the cursor when every row is already selected. Anything else is ignored. |
| `all_selected` | Whether every row is selected. |
| `clear_selection` | Keeps the cursor and drops the rest of the selection. |
| `sorted` | The sorted column and direction. |
| `sort` | Orders the rows by the text in a column; the range selection is dropped. |
| `toggle_sort` | Sorts by a column ascending, or reverses it when it is already the sorted column. |
| `clear_sort` | Returns to source order, keeping the cursor on the same source row. |
| `column_width` | The width set for a column, if any. |
| `set_column_width` | Sets a column to a width (at least one), or back to the table's constraint. |
| `start_resize` | Starts resizing a column from a press at a column of cells. |
| `drag_resize` | Resizes the column being dragged so its right edge follows the pointer. |
| `end_resize` | Ends a resize. |
| `resizing` | The column being resized. |
| `fit` | Records the row count and how many rows show at once, keeping the cursor, selection and offset in range. A sort made for a different row count is dropped. |
| `SortDirection::reversed` | The other direction. |
| `act` | Applies an agent's action to the row shown at a row: `select` and `activate` put the cursor on it and drop any range. |
| `act_header` | Applies an agent's action to a column's header: `activate` sorts by it, or reverses it when it is already sorted. |

## Named control and agent

Pass `TableControls::new(viewport_id, name, row_ids, header_ids)` to `controls`. Each visible row is a `ListItem` named by its first cell, with an id from its display index, so a sorted table selects the right source row; the cursor row is marked selected and each row's checked state says whether it is in the range. A header is a `ColumnHeader` named by its title, with an id from its column index; its value is the column's width in cells, its checked state is the sort direction (`true` ascending, `false` descending, none when unsorted) and it is marked selected while the table is sorted by it. The viewport is a `Table` with its scroll position, its cursor row as the range (`min` zero, `max` the last row, `now` the cursor), the sorted column and direction and the span of a range of two or more rows as its value, and whether every row is selected as its checked state.

Dispatch row requests to `TableState::act`, header requests to `act_header` and viewport requests to `act_viewport`. Positive scroll values move down. An existing cursor stays inside the new viewport.

What a person does to a table, and what an agent can do about it:

| Human gesture | Agent action | Result | Test |
|---|---|---|---|
| Click a row, or move the cursor with the arrow, Page Up and Page Down keys | `select` the row by name | `act` puts the cursor on that row and drops any range. | `lunatui-widgets/tests/agent_act_table.rs::an_agent_puts_the_cursor_on_a_row_by_its_name` |
| Click a header | `activate` the header by name | `act_header` sorts by that column, or reverses it when it is already sorted. | `lunatui-widgets/tests/agent_act_table.rs::a_header_activate_sorts_the_rows_then_reverses_them` |
| Pick a row in a sorted table | `select` the row by name | Rows are named in the order shown, so the right source row is chosen. | `lunatui-widgets/tests/agent_act_table.rs::rows_are_named_in_the_order_shown_so_a_sorted_table_selects_the_right_source_row` |
| Extend the selection with Shift | `toggle` the row by name | The range runs from its anchor, or from the cursor, to the row, as Shift with a click does, with the same state and picture as Shift and the arrow keys. | `lunatui-widgets/tests/agent_table.rs::an_agent_builds_a_range_as_shift_does` |
| Select every row | `toggle` the table by name | Selects every row, or drops the range to the cursor when every row is already selected, with the state `select_all` and `clear_selection` leave. | `lunatui-widgets/tests/agent_table.rs::an_agent_selects_every_row_and_clears_the_range_as_the_keys_do` |
| Drag a header divider to resize a column | `set_value` the header by name with a width in cells | The column takes that width, as dragging its divider sets it. Text that is not a whole number of at least one cell is ignored. | `lunatui-widgets/tests/agent_table.rs::an_agent_sets_a_column_width_as_dragging_the_divider_does` |
| Scroll the table | `scroll` the viewport by a signed number of rows | The view moves down when positive and up when negative and stops at either end; rows that come into view are controls. A cursor the move would hide goes to the nearest row in view, as the arrow keys would take it. | `examples/graphite_data_views.rs::sorted_rows_and_headers_agree_on_selection_and_scroll`; `lunatui-widgets/tests/agent_table.rs::an_agent_scrolls_to_rows_that_were_out_of_view`; `lunatui-widgets/tests/agent_table.rs::scrolling_shows_the_rows_the_keys_would_and_stops_at_both_ends`; `lunatui-widgets/tests/agent_table.rs::a_cursor_the_scroll_would_hide_moves_to_the_nearest_row_in_view_as_the_keys_do` |
| See the cursor row, the range, the sorted column and the widths | Read the controls in a snapshot | The table's range is the cursor row and its value the selected span, each row's checked state is its range membership, a header's checked state is the sort direction and its value is its width. | `lunatui-widgets/tests/agent_table.rs::the_snapshot_reads_the_cursor_row_the_range_and_whether_every_row_is_selected`; `lunatui-widgets/tests/agent_table.rs::the_snapshot_reads_the_cursor_the_range_the_sort_and_the_widths` |

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Drawing | Table renders visible rows only. | `lunatui-widgets/tests/table.rs::table_renders_visible_rows_only` |
| Styles | Header row sits above the data with its own styles. | `lunatui-widgets/tests/table.rs::header_row_sits_above_the_data_with_its_own_styles` |
| Layout | Right aligned columns end at the column edge. | `lunatui-widgets/tests/table.rs::right_aligned_columns_end_at_the_column_edge` |
| Layout | Column and cell styles layer in order. | `lunatui-widgets/tests/table.rs::column_and_cell_styles_layer_in_order` |
| Styles | Highlight symbol marks only the selected row and the band fills the row. | `lunatui-widgets/tests/table.rs::highlight_symbol_marks_only_the_selected_row_and_the_band_fills_the_row` |
| Column widths | Odd rows get a full width band except the selected one. | `lunatui-widgets/tests/table.rs::odd_rows_get_a_full_width_band_except_the_selected_one` |
| Layout | Row gap leaves blank rows between data rows. | `lunatui-widgets/tests/table.rs::row_gap_leaves_blank_rows_between_data_rows` |
| Styles | A second render clears the old symbol band and gap rows. | `lunatui-widgets/tests/table.rs::a_second_render_clears_the_old_symbol_band_and_gap_rows` |
| Drawing | A shorter second render clears the rows it no longer uses. | `lunatui-widgets/tests/table.rs::a_shorter_second_render_clears_the_rows_it_no_longer_uses` |
| Sorting | Sorting orders numbers by value and text without case. | `lunatui-widgets/tests/table_upgrades.rs::sorting_orders_numbers_by_value_and_text_without_case` |
| Source | Equal keys keep source order in both directions. | `lunatui-widgets/tests/table_upgrades.rs::equal_keys_keep_source_order_in_both_directions` |
| Sorting | Sorting keeps the cursor on its source row. | `lunatui-widgets/tests/table_upgrades.rs::sorting_keeps_the_cursor_on_its_source_row` |
| Sorting | The sort marker follows alignment and narrow columns. | `lunatui-widgets/tests/table_upgrades.rs::the_sort_marker_follows_alignment_and_narrow_columns` |
| Cursor | A range selection is drawn apart from the cursor row. | `lunatui-widgets/tests/table_upgrades.rs::a_range_selection_is_drawn_apart_from_the_cursor_row` |
| Cursor | The cursor moves pages and selects all. | `lunatui-widgets/tests/table_upgrades.rs::the_cursor_moves_pages_and_selects_all` |
| Sorting | Sync drops a stale sort and clamps the cursor. | `lunatui-widgets/tests/table_upgrades.rs::sync_drops_a_stale_sort_and_clamps_the_cursor` |
| Column widths | Column widths from the state replace constraints. | `lunatui-widgets/tests/table_upgrades.rs::column_widths_from_the_state_replace_constraints` |
| Column widths | Dragging a header divider resizes its column. | `lunatui-widgets/tests/table_upgrades.rs::dragging_a_header_divider_resizes_its_column` |
| Styles | A closure styles single cells. | `lunatui-widgets/tests/table_upgrades.rs::a_closure_styles_single_cells` |
| Styles | Blank cells carry the row attributes. | `lunatui-widgets/tests/table_upgrades.rs::blank_cells_carry_the_row_attributes` |
| Sorting | A source without borrowed cells still renders and sorts. | `lunatui-widgets/tests/table_upgrades.rs::a_source_without_borrowed_cells_still_renders_and_sorts` |
| State | View rows read through the order. | `lunatui-widgets/tests/table_upgrades.rs::view_rows_read_through_the_order` |
| Layout | Data rows count the header and gaps. | `lunatui-widgets/tests/table_upgrades.rs::data_rows_count_the_header_and_gaps` |
| Layout | Column at uses the area rows and each columns own cells. | `lunatui-widgets/tests/table_upgrades.rs::column_at_uses_the_area_rows_and_each_columns_own_cells` |
| Layout | The solved columns follow the area and the gutter. | `lunatui-widgets/tests/table_upgrades.rs::the_solved_columns_follow_the_area_and_the_gutter` |
| Sorting | The sort marker fits short and centred columns. | `lunatui-widgets/tests/table_upgrades.rs::the_sort_marker_fits_short_and_centred_columns` |
| Layout | Rows past the data are plain and rows below the area untouched. | `lunatui-widgets/tests/table_upgrades.rs::rows_past_the_data_are_plain_and_rows_below_the_area_untouched` |
| Layout | A table without columns draws nothing. | `lunatui-widgets/tests/table_upgrades.rs::a_table_without_columns_draws_nothing` |
| Sorting | Toggling another column starts ascending. | `lunatui-widgets/tests/table_upgrades.rs::toggling_another_column_starts_ascending` |
| State | Fit clamps the anchor into fewer rows. | `lunatui-widgets/tests/table_upgrades.rs::fit_clamps_the_anchor_into_fewer_rows` |
| Sorting | Numbers with units sort by value. | `lunatui-widgets/tests/table_upgrades.rs::numbers_with_units_sort_by_value` |
| Agent selects a row | An agent puts the cursor on a row by its name. | `lunatui-widgets/tests/agent_act_table.rs::an_agent_puts_the_cursor_on_a_row_by_its_name` |
| Agent selects the cursor row | Changes nothing. | `lunatui-widgets/tests/agent_act_table.rs::selecting_the_row_that_holds_the_cursor_changes_nothing` |
| Agent activates a header | Sorts the rows, then reverses them. | `lunatui-widgets/tests/agent_act_table.rs::a_header_activate_sorts_the_rows_then_reverses_them` |
| Sorted table | Rows are named in the order shown, so selecting by name picks the right source row. | `lunatui-widgets/tests/agent_act_table.rs::rows_are_named_in_the_order_shown_so_a_sorted_table_selects_the_right_source_row` |
| Wrong action for the control | A row takes no `scroll`, a header takes no `toggle` and the table takes no `select`; a table without `controls` registers nothing. | `lunatui-widgets/tests/agent_table.rs::wrong_actions_are_refused_and_an_unreported_table_registers_nothing` |
| Reporting controls | Draws nothing. | `lunatui-widgets/tests/agent_table.rs::reporting_changes_nothing_drawn` |
| Missing row or column, other actions | Ignored. | `lunatui-widgets/tests/agent_act_table.rs::a_missing_row_or_column_and_other_actions_are_ignored` |

## Related

- [`data-table.md`](data-table.md): the canonical application table, built on this widget.
- [`list.md`](list.md): one column of rows.
- [Named controls and agent actions](../named-controls.md): the `Table` row.
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/table.rs::table_renders_visible_rows_only`
- `lunatui-widgets/tests/table_upgrades.rs::sorting_keeps_the_cursor_on_its_source_row`
- `lunatui-widgets/tests/agent_act_table.rs::an_agent_puts_the_cursor_on_a_row_by_its_name`
- `examples/graphite_data_views.rs::sorted_rows_and_headers_agree_on_selection_and_scroll`
- `examples/graphite_data_views.rs::data_views_preserve_cells_on_decline_and_rasterize_each_region`
