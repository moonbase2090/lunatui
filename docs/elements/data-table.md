# DataTable

The canonical table for applications: a bordered data table over a row source in the design-system look, with a muted bold header, striped rows, an accent cursor row, a scrollbar and an empty message. It wraps `Table` and takes the same `TableState`.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_data_table::DataTable`, `lunatui_data_table::Column` |
| Crate | `lunatui-data-table` |
| Feature | always on |
| Source | `lunatui-data-table/src/lib.rs` |
| Role | `Table` for the viewport, `ListItem` for visible rows and `ColumnHeader` for headers |
| Agent actions | `scroll` and `toggle` on the viewport, `select`, `activate` and `toggle` on rows, `activate` and `set_value` on headers |
| State | `TableState` (re-exported from `lunatui-widgets`) |
| Checked at | 0.1.50 |

## When to use

Use `DataTable` for a table in an application: it supplies the frame, the header look, striping, the cursor row, the scrollbar and the empty message from the design-system tokens, and it shares all of its behavior (sorting, selection, column resizing, agent actions) with [`table.md`](table.md). Use `Table` directly only when you need to style every part yourself or draw without a frame.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_data_table::{Column, Constraint, DataTable, TableState, VecSource};
use lunatui_widgets::Widget;

let source = VecSource::from_rows(vec![
    vec!["api".to_owned(), "120".to_owned()],
    vec!["db".to_owned(), "45".to_owned()],
]);
let mut state = TableState::new();
let area = Rect::new(0, 0, 40, 8);

let table = DataTable::new(
    state.view(&source),
    vec![
        Column::new("Service", Constraint::Length(16)),
        Column::new("p95", Constraint::Length(8)),
    ],
)
.state(&state);
let rows = table.data_rows(area);
table.render(area, &mut cx);
state.fit(2, rows);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `DataTable::new` | framed, striped, scrollbar on, `No data` empty text, on the page background | A table over a source with one column description per source column. |
| `Column::new` | left aligned | A column with a header title and a layout width. |
| `align` | `Alignment::Left` | How cell text sits inside the column. |
| `state` | none | Shows a `TableState`'s sorted view, cursor, selection, sort marker and column widths. Takes over from `offset` and `selected`. |
| `offset` | `0` | The first visible row, when no state is set. |
| `selected` | none | The row drawn as the cursor row, when no state is set. |
| `on` | `Role::Background` | The surface the table sits on, so its cells keep that background. |
| `bordered` | `true` | Whether the rounded frame is drawn. |
| `striped` | `true` | Whether odd rows sit on the alternate surface. |
| `scrollbar` | `true` | Whether a scrollbar is drawn on the right edge when the rows overflow; never when every row fits. |
| `empty_text` | `No data` | A muted line shown under the header when the source is empty; an empty string shows nothing. |
| `data_rows` | | How many data rows fit in an area, under the header and inside the frame. |
| `sync` | | Records the row count and the data rows that fit in an area in a state, keeping its cursor, selection and offset in range. |

## Appearance and states

Graphite fits proportional text within each column, preserves column alignment and draws the sort marker on the active header. The canonical `DataTable` uses the same row renderer inside its frame.

The frame is rounded and padded. The header is muted and bold, odd rows sit on the alternate surface (the card surface, or the background on a card), and the cursor row is filled with the primary tone. Rows selected by range are filled with the accent color. A scrollbar with a primary thumb sits on the right edge when the rows overflow. When the source is empty, the empty text is muted under the header.

## Layout

`measure` counts the frame, the header and the rows within the available size, never more. Only the rows that fit are read from the source. Tiny areas draw nothing outside themselves. The scrollbar takes a column of the inner area when the rows overflow.

## Input and state

`DataTable` takes no events. The application keeps a `TableState` and moves it with `down`, `up`, `sort` and the other methods on [`table.md`](table.md). Draw with `state.view(&source)` as the source and `.state(&state)`, then call `sync` or `TableState::fit` once the table is dropped so moves keep the cursor on screen.

## Named control and agent

Pass `TableControls::new(viewport_id, name, row_ids, header_ids)` to `controls`. Each visible row takes its name from the first column and its ID from the display index. Headers keep their column index when sorted. The viewport snapshot includes the scroll position and, when sorted, the column name and direction. Read the selected state on each row.

Dispatch row requests to `TableState::act`, header requests to `act_header` and viewport scrolling to `act_viewport`. Positive scroll values move down. An existing cursor stays inside the new viewport.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Frame, header and rows | Draws a frame, a header and the rows. | `lunatui-data-table/tests/data_table.rs::draws_frame_header_and_rows` |
| Reads only what shows | Only the rows at the offset are read from the source. | `lunatui-data-table/tests/data_table.rs::reads_only_the_visible_rows_at_the_offset` |
| Scrollbar | Shows only when the rows overflow. | `lunatui-data-table/tests/data_table.rs::scrollbar_shows_only_when_rows_overflow` |
| `TableState` sort | Reorders the rows shown. | `lunatui-data-table/tests/data_table.rs::state_sort_reorders_the_rows_shown` |
| Empty source | Shows the empty text under the header. | `lunatui-data-table/tests/data_table.rs::empty_source_shows_the_empty_text_under_the_header` |
| `sync` | Reports the fitting rows and clamps the cursor. | `lunatui-data-table/tests/data_table.rs::sync_reports_fitting_rows_and_clamps_the_cursor` |
| Tiny areas | Draw nothing outside themselves. | `lunatui-data-table/tests/data_table.rs::tiny_areas_draw_nothing_outside_themselves` |
| `measure` | Counts the frame, the header and the rows within the available size. | `lunatui-data-table/tests/data_table.rs::measure_counts_frame_header_and_rows_within_avail` |
| Agent selects a row of a `DataTable` | Its named row and the keyboard cursor select the same service. | `examples/graphite_data_views.rs::sorted_rows_and_headers_agree_on_selection_and_scroll` |

## Related

- [`table.md`](table.md): the engine, `TableState` and the agent actions.
- [`list.md`](list.md): one column of rows.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-data-table/tests/data_table.rs::draws_frame_header_and_rows`
- `lunatui-data-table/tests/data_table.rs::state_sort_reorders_the_rows_shown`
- `examples/graphite_data_views.rs::sorted_rows_and_headers_agree_on_selection_and_scroll`
- `examples/graphite_data_views.rs::data_views_preserve_cells_on_decline_and_rasterize_each_region`
