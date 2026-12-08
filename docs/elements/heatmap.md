# Heatmap

A matrix of readings drawn as colored blocks in five theme bands, with row and column labels and a selected cell the application owns.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Heatmap`, `lunatui_widgets::HeatmapRow`, `lunatui_widgets::HeatmapCell` |
| Crate | `lunatui-widgets` |
| Feature | `heatmap` (off by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/heatmap.rs` |
| Role | `Chart` when registered by the application |
| Agent actions | `SetChartRenderMode` when registered by the application |
| State | none; the application owns the readings, the scale and the selected cell |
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

`Heatmap` takes no events. The application keeps the readings and the selected `HeatmapCell`, moves the selection on its own keys, and uses `cell_at` to turn a click into a cell. It passes the current selection each frame.

## Named control and agent

`Heatmap::chart_render_mode` overrides the session mode. `Heatmap::render_chart` draws the widget and returns the requested, effective, and supported modes. The current heatmap draws its cell grid when any mode is requested. An application can expose cell selection separately with named controls. To expose the setting to agents, [register a chart control](../named-controls.md#query-and-change-chart-render-modes).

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
| Agent picks a cell | No role or action exists for it. | `no test yet` |

## Related

- [`docs/heatmap.md`](../heatmap.md): the data and geometry guide.
- [`sparkline.md`](sparkline.md): one series.
- [`table.md`](table.md): exact values.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/heatmap.rs::fixed_range_draws_each_semantic_band`
- `lunatui-widgets/tests/heatmap.rs::offset_labels_partial_cells_and_hit_testing_share_geometry`
