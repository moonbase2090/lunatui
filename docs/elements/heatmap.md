# Heatmap

A matrix of readings drawn as colored blocks in five theme bands, with row and column labels and a selected cell the application owns.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Heatmap`, `lunatui_widgets::HeatmapRow`, `lunatui_widgets::HeatmapCell` |
| Crate | `lunatui-widgets` |
| Feature | `heatmap` (off by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/heatmap.rs` |
| Role | `Heatmap` inside a `NamedControl` for its cells; `Chart` when the application registers its render-mode state |
| Agent actions | `focus`, `set_value` on the `Heatmap` control; `set_chart_render_mode` on the `Chart` one |
| State | none; the application owns the readings, the scale and the selected cell, and moves it with `step`, `select` and `act` |
| Checked at | 0.1.49 |

## When to use

Use `Heatmap` for a grid of intensities: errors per service per hour, load per host per day. It shows where a value is high or low, not the value. For a single series, use [`sparkline.md`](sparkline.md). For exact numbers, use [`table.md`](table.md). The data guide is [`docs/heatmap.md`](../heatmap.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Heatmap, HeatmapCell, HeatmapRow, Widget};

let readings = [Some(0), None, Some(100)];
let rows = [HeatmapRow::new("api", &readings)];
let map = Heatmap::new(&rows).range(0..=100);
map.render(Rect::new(0, 0, 10, 1), &mut cx);

// Pointer: which cell is under this point?
let hit = map.cell_at(Rect::new(0, 0, 10, 1), column, row);
```

`Some(0)` is a measured zero and `None` is a missing reading.

## Construction

| Method | Default | Effect |
|---|---|---|
| `HeatmapRow::new` | | A label and a slice of `Option<u64>` readings. An empty label needs no label gutter. |
| `new` | cells two columns by one row, automatic scale, no labels, nothing selected, `Normal` | A heatmap over the rows. The longest row sets the column count. |
| `column_labels` | none | Reserves a header row of labels. Labels are cut to their cells and extra labels are ignored. |
| `cell_size` | `2 x 1` | Fixed cell dimensions. A zero becomes one. |
| `range` | the lowest and highest present reading | An inclusive scale. Reversed bounds are sorted and readings are clamped to the bounds. |
| `selected` | none | A logical position the application owns. A position outside the matrix is ignored. |
| `state` | `WidgetState::Normal` | `Focused` or `Disabled` presentation, without changing the selection. |
| `shape` | | Returns the row count and the longest row's column count. |
| `cell_at` | | Maps a point to the cell under it, or `None`. |
| `cell_area` | | Returns the visible rectangle of a cell, or `None`. |

`HeatmapCell` has two public fields, `row` and `column`, both zero based.

## Appearance and states

A present reading is a cell with a background from five bands: `Surface1`, `Accent`, `Ok`, `Warn`, `Fail`, one per fifth of the scale from low to high. When every present reading is equal, or the range has one value, the first band is used. The scale is taken from present readings only. A missing cell is a `·` on the `Surface0` background.

The selected cell keeps its value color and gains a `◆`; when the map is focused the `◆` is bold in the `FocusRing` token. A disabled map draws dimmed foreground swatches `░` in the band colors instead of backgrounds, and draws no selection. The row and column labels are `TextPrimary` on `Surface0`.

## Layout

The row labels take a gutter as wide as the longest label plus one column, and the column labels take one row above the matrix. Each cell is `cell_size` terminal cells. A cell that does not fit clips; it does not shrink. Wide labels are measured in terminal columns. `measure` returns the labels, the cells and the header, clamped to the available size, and `0 x 0` for an empty matrix. Every cell of the area is written, with the matrix drawn over a `Surface0` fill, so nothing of an earlier frame remains. `cell_at` and `cell_area` use the same geometry as `render`, including partial cells at the edge; the label gutter and the header return `None`.

## Input and state

`Heatmap` keeps no state. The application keeps the readings and the selected `HeatmapCell` and passes the selection each frame. It moves the selection through the map: `step(&mut selected, &key)` for a key, `select(&mut selected, cell)` with `cell_at` for a click, and `act` for an agent. The arrows move one cell and stop at the edges, Home and End go to the first and last column, Page Up and Page Down to the first and last row, and with nothing selected any of them selects the first cell. A key with a modifier is ignored. `step` needs the `input` feature.

## Named control and agent

Wrap the map in `NamedControl::new(id, AccessibilityRole::Heatmap, &map).name(...)` and an agent reads and picks cells. The control's value is one line per fact: `selected:` names the selected cell as `row,column`, zero-based, or `none`; `reading:` gives its reading, `-` when missing; `scale:` the readings the bands span; `columns:` the column labels; and one `row 0 Mon:` line per row lists its readings, `-` for a missing one. A disabled map, or a selection outside the matrix, reads `selected: none`, as it draws none. With a selected reading, the control's `range` is the scale with `now` that reading.

Send `set_value` with `row,column` and apply the request with `map.act(&mut selected, &action)`. It goes through `select`, as `step` for a key and `cell_at` for a click do, so the same cell is selected and the same frame drawn. A cell outside the matrix, or text that is not two whole numbers, is `Outcome::Ignored`; the cell already selected is `Outcome::Handled`; a disabled map refuses the request. See [named controls](../named-controls.md).

`Heatmap::chart_render_mode` overrides the session mode. `Heatmap::render_chart` draws the widget and returns the requested, effective, and supported modes. The current heatmap draws its cell grid when any mode is requested. To let an agent read and switch the mode, [register a chart control](../named-controls.md#query-and-change-chart-render-modes) under its own ID, beside the `Heatmap` control.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Fixed range | Each band appears at its place. | `lunatui-widgets/tests/heatmap.rs::fixed_range_draws_each_semantic_band` |
| Missing cells and short rows | Drawn as missing, not as zero. | `lunatui-widgets/tests/heatmap.rs::missing_cells_and_ragged_tails_are_distinct_from_zero` |
| Automatic scale | Ignores missing readings. | `lunatui-widgets/tests/heatmap.rs::automatic_scale_ignores_missing_values` |
| Reversed bounds | Sorted; readings clamp to both ends. | `lunatui-widgets/tests/heatmap.rs::reversed_bounds_clamp_both_extremes` |
| Full `u64` values | The scale arithmetic does not overflow. | `lunatui-widgets/tests/heatmap.rs::scale_arithmetic_handles_the_full_u64_domain` |
| Every fifth of the range | Changes the band. | `lunatui-widgets/tests/heatmap.rs::every_twenty_percent_boundary_changes_the_band` |
| Constant or all-missing matrix | Has defined output. | `lunatui-widgets/tests/heatmap.rs::constant_and_all_missing_matrices_have_defined_output` |
| Labels, partial cells and hit testing | Share one geometry. | `lunatui-widgets/tests/heatmap.rs::offset_labels_partial_cells_and_hit_testing_share_geometry` |
| Wide labels | Measured in terminal columns. | `lunatui-widgets/tests/heatmap.rs::wide_labels_are_measured_in_terminal_columns` |
| Selection | Keeps the value background and uses the focus tokens. | `lunatui-widgets/tests/heatmap.rs::selection_keeps_the_value_background_and_uses_focus_tokens` |
| Disabled | Foreground swatches; selection suppressed. | `lunatui-widgets/tests/heatmap.rs::disabled_maps_use_foreground_swatches_and_suppress_selection` |
| Empty or zero-size areas | Neighbouring cells are not touched. | `lunatui-widgets/tests/heatmap.rs::empty_zero_sized_and_hidden_cells_do_not_touch_neighbors` |
| Prepared ANSI 16 palettes | Light and dark palettes reach the cells. | `lunatui-widgets/tests/heatmap.rs::light_and_dark_prepared_ansi16_palettes_reach_the_cells` |
| Agent picks a cell | Keys, a click and `set_value` select the same cell and draw the same frame. | `lunatui-widgets/tests/agent_heatmap.rs::keys_a_click_and_an_agent_select_the_same_cell_and_draw_the_same_frame` |
| Agent reads the map | The value gives the selected cell, its reading, the scale and every row. | `lunatui-widgets/tests/agent_heatmap.rs::an_agent_reads_the_selected_cell_its_reading_the_scale_and_every_row` |
| A missing cell of a short row | Selected the same way by all three and read as missing. | `lunatui-widgets/tests/agent_heatmap.rs::a_missing_cell_of_a_short_row_is_selected_the_same_way_and_reads_as_missing` |
| Cells keys cannot reach | An agent cannot select them either; the frame does not change. | `lunatui-widgets/tests/agent_heatmap.rs::what_keys_cannot_reach_an_agent_cannot_select_either` |
| Home, End, Page Up, Page Down | Land on the cells an agent names. | `lunatui-widgets/tests/agent_heatmap.rs::home_end_page_up_and_page_down_match_the_cells_an_agent_names` |
| Disabled map and the agent | The agent is refused, keys and clicks are ignored, and it reads `selected: none`. | `lunatui-widgets/tests/agent_heatmap.rs::a_disabled_map_refuses_the_agent_and_the_keys_and_reads_as_unselected` |

## Related

- [`docs/heatmap.md`](../heatmap.md): the data and geometry guide.
- [`sparkline.md`](sparkline.md): one series.
- [`table.md`](table.md): exact values.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/heatmap.rs::fixed_range_draws_each_semantic_band`
- `lunatui-widgets/tests/heatmap.rs::offset_labels_partial_cells_and_hit_testing_share_geometry`
