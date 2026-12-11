# Chart

A scatter, line and bar chart over one or more datasets of `(x, y)` points, with two axes, evenly spaced labels and a legend.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Chart`, `lunatui_widgets::Dataset`, `lunatui_widgets::Axis`, `lunatui_widgets::GraphType`, `lunatui_widgets::LegendPosition`, `lunatui_widgets::Marker` |
| Crate | `lunatui-widgets` |
| Feature | `chart` (on by default through `pixel-chart`, and part of `all-widgets`). `pixel-chart` enables native vector and antialiased raster plots. |
| Source | `lunatui-widgets/src/chart.rs` |
| Role | `Chart` inside a `NamedControl`, which carries its data and its render-mode state |
| Agent actions | `set_chart_render_mode` |
| State | none; the application owns the points and bounds |
| Checked at | 0.1.50 |

## When to use

Use `Chart` when the reader needs axes: a trend with a scale, two series compared, scattered points. For a trend with no scale, use `Sparkline`. For labeled bars, use [`bar-chart.md`](bar-chart.md). For shares of a whole, use [`pie-chart.md`](pie-chart.md). For free drawing, use [`canvas.md`](canvas.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Axis, Chart, Dataset, GraphType, Marker, Widget};

let data = [(0.0, 0.0), (1.0, 1.0)];
let sets = [Dataset::new(&data).marker(Marker::Block).graph_type(GraphType::Line)];
Chart::new(&sets)
    .x_axis(Axis::new().bounds([0.0, 1.0]))
    .y_axis(Axis::new().bounds([0.0, 1.0]))
    .render(Rect::new(0, 0, 12, 5), &mut cx);
```

## Construction

`Chart`:

| Method | Default | Effect |
|---|---|---|
| `new` | default axes, legend top right, pixels on, `Normal` | A chart of the datasets, drawn in order so later ones sit on top. |
| `x_axis` | `Axis::new()` | The horizontal axis. |
| `y_axis` | `Axis::new()` | The vertical axis. |
| `legend_position` | `Some(LegendPosition::TopRight)` | Where the legend sits; `None` hides it. |
| `hidden_legend_constraints` | half of the plot in each direction | The largest width and height the legend may take, measured against the plot. A larger legend is not drawn. |
| `background` | cells reset to the default style | The style the area is reset to before anything is drawn. |
| `pixels` | `true` | Uses native vectors or antialiased pixels when the frame supports them. `false` selects the cell renderer. |
| `state` | `WidgetState::Normal` | The theme look for axes and series that have no explicit style. |

`Dataset`:

| Method | Default | Effect |
|---|---|---|
| `new` | scatter, `Marker::Braille`, no name, themed color | A series over a slice of points. |
| `name` | none | The legend name. A dataset without a name is left out of the legend. |
| `marker` | `Marker::Braille` | The cell glyphs: `Dot`, `Block`, `HalfBlock`, `Quadrant`, `Sextant` or `Braille`. Pixel plots ignore it. |
| `graph_type` | `GraphType::Scatter` | `Scatter` draws points, `Line` joins them, `Bar` draws bars from the axis, `Step` holds each value level until the next point and then rises or drops to it, and `StepArea` fills a step chart down to the axis (each value as wide as the gap to the next point, the last as one column). |
| `style` | none | A style that replaces the themed color for this series. |

`Axis`:

| Method | Default | Effect |
|---|---|---|
| `new` | bounds `0.0` to `1.0`, no title, no labels | An axis. |
| `title` | none | Drawn above the y axis or under the x axis. |
| `bounds` | `[0.0, 1.0]` | The data range the axis shows. Reversed bounds flip the axis. |
| `labels` | none | Labels spaced evenly along the axis. |
| `style` | dimmed text | Replaces the style of the axis line only. |
| `label_style` | dimmed text | Replaces the style of the labels and the title. |

`LegendPosition` is one of `Top`, `TopRight`, `TopLeft`, `Left`, `Right`, `Bottom`, `BottomRight` or `BottomLeft`. `GraphType`, `LegendPosition` and `Marker` are `non_exhaustive`; keep a wildcard arm.

## Appearance and states

Series colors cycle through the `Accent`, `FocusRing`, `Warn`, `Fail`, `Ok` and `TextPrimary` tokens in dataset order, then repeat. A dataset `style` replaces its color. Axes are dimmed text; when focused the axis is in the `FocusRing` token; when disabled the axes and series are dimmed. An axis `style` replaces the axis line style, and a `label_style` replaces the label and title style. The legend lists named datasets with a `■` swatch in the series color.

With `pixels` enabled, Auto tries Lumen vectors first on terminals that advertise vector drawings. Axes, labels, and legend swatches remain text in vector mode. When the presenter declines a vector drawing, Auto tries the available raster or cell renderer.

With a measured raster presenter, plots and legend swatches use antialiased pixels, while axes and labels stay text. The cell renderer handles missing metrics, rejected images, excessive work, unresolved foregrounds, per-series backgrounds, and series attributes other than dim. A dim series is drawn at half intensity.

## Layout

The y axis labels take a gutter on the left, right aligned. The x axis labels take a row under the axis; the first and last labels sit at the ends and the rest are centered between, and a label that would collide with the previous one is skipped. A wide first x label widens the gutter. Points outside the bounds are dropped, and lines are clipped to the plot. A non-finite point is skipped and its neighbors are joined. A later dataset replaces the cell it shares with an earlier one. A legend wider or taller than the limit is not drawn. `measure` takes all the available space. The area is reset before drawing, and a chart draws the same at any offset.

## Input and state

`Chart` takes no events and keeps no state. The application keeps the points and the bounds, and changes them for zooming, panning or live data.

## Named control and agent

Wrap the chart in `NamedControl::new(id, AccessibilityRole::Chart, &chart).name(...)` and an agent reads it. The control's value is one line per fact: `x:` and `y:` give each axis's bounds and title, then one line per dataset, `line 0 cpu:` with its kind, index and name, lists its points as `(x, y)`, with `-` for a number that is not finite. The bounds are fractional, so the control has no `range`. See [named controls](../named-controls.md).

`Chart::chart_render_mode` overrides the session mode. `Chart::render_chart` draws the widget and returns the requested, effective, and supported modes. To let an agent read and switch the mode, [register a chart control](../named-controls.md#query-and-change-chart-render-modes); to give one control both the data and the mode, add the widget's `control_value` and `control_range` to that registration.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| No datasets | Draws the axes only. | `lunatui-widgets/tests/chart.rs::an_empty_chart_is_the_axes` |
| Glyphs against a reference chart | Match ratatui. | `lunatui-widgets/tests/chart_ratatui.rs::plotted_glyphs_match_the_reference_chart` |
| Overlap | Later datasets cover earlier ones. | `lunatui-widgets/tests/chart_ratatui.rs::later_datasets_cover_earlier_ones_like_the_reference_chart` |
| Block markers | One cell per scatter point. | `lunatui-widgets/tests/chart.rs::block_scatter_points_land_on_cells` |
| Dot markers | A bullet. | `lunatui-widgets/tests/chart.rs::dot_markers_draw_a_bullet` |
| Half blocks | Split a cell in two. | `lunatui-widgets/tests/chart.rs::half_blocks_split_a_cell_in_two` |
| Braille | One dot per point. | `lunatui-widgets/tests/chart.rs::braille_marks_one_dot_per_point` |
| Quadrant and sextant | Draw their glyphs. | `lunatui-widgets/tests/chart.rs::quadrant_and_sextant_markers_draw_their_glyphs` |
| Lines | Join points cell by cell. | `lunatui-widgets/tests/chart.rs::lines_join_points_cell_by_cell` |
| One-point line | Draws the point. | `lunatui-widgets/tests/chart.rs::a_single_point_line_is_a_point` |
| Bars | Rise from the axis in eighths and follow the lower bound. | `lunatui-widgets/tests/chart.rs::bars_rise_from_the_axis_in_eighths` |
| Step area | Each value holds until the next point; the last is one column. | `lunatui-widgets/tests/chart.rs::a_step_area_holds_each_value_until_the_next_point_and_ends_in_one_column` |
| Step outline | Level, then a rise or drop at the next point. | `lunatui-widgets/tests/chart.rs::a_step_outline_runs_level_then_rises_at_the_next_point` |
| One-point step, steps past the bounds | A point; clipped to the plot. | `lunatui-widgets/tests/chart.rs::a_single_point_step_is_a_point_and_steps_outside_the_bounds_are_clipped` |
| Pixel step area | Fills each gap to the next point, the last as one cell. | `lunatui-widgets/tests/pixel_chart.rs::a_pixel_step_area_fills_each_gap_to_the_next_point_and_the_last_point_one_cell` |
| Bar heights | Follow the lower bound. | `lunatui-widgets/tests/chart.rs::bar_heights_follow_the_lower_bound` |
| Points outside the bounds | Dropped. | `lunatui-widgets/tests/chart.rs::points_outside_the_bounds_are_dropped` |
| Bars outside the bounds | Dropped. | `lunatui-widgets/tests/chart.rs::bars_outside_the_bounds_are_dropped` |
| Lines past the plot | Clipped. | `lunatui-widgets/tests/chart.rs::lines_are_clipped_to_the_plot` |
| Empty bounds | Plot nothing. | `lunatui-widgets/tests/chart.rs::empty_bounds_plot_nothing` |
| Reversed bounds | Flip the axis. | `lunatui-widgets/tests/chart.rs::reversed_bounds_flip_the_axis` |
| Bounds | Rescale the data. | `lunatui-widgets/tests/chart.rs::bounds_rescale_the_data` |
| Non-finite points | Skipped; neighbors join. | `lunatui-widgets/tests/chart.rs::non_finite_points_are_skipped_and_neighbors_join` |
| Y labels | Right aligned in the gutter. | `lunatui-widgets/tests/chart.rs::y_labels_are_right_aligned_in_the_gutter` |
| One y label | On the bottom row. | `lunatui-widgets/tests/chart.rs::a_single_y_label_sits_on_the_bottom_row` |
| X labels | Hug the ends and center between. | `lunatui-widgets/tests/chart.rs::x_labels_hug_the_ends_and_center_between` |
| Colliding x labels | Skipped. | `lunatui-widgets/tests/chart.rs::x_labels_that_would_collide_are_skipped` |
| Wide first x label | Widens the gutter. | `lunatui-widgets/tests/chart.rs::a_wide_first_x_label_widens_the_gutter` |
| Titles | Above the y axis, under the x axis. | `lunatui-widgets/tests/chart.rs::titles_sit_above_the_y_axis_and_under_the_x_axis` |
| Legend | Lists named datasets, top right by default. | `lunatui-widgets/tests/chart.rs::the_legend_lists_named_datasets_top_right` |
| Legend position | Goes where it is told. | `lunatui-widgets/tests/chart.rs::the_legend_goes_where_it_is_told` |
| Hidden or empty legend | Not drawn. | `lunatui-widgets/tests/chart.rs::the_legend_can_be_hidden_or_empty` |
| Legend over the size limit | Not drawn. | `lunatui-widgets/tests/chart.rs::a_legend_over_the_size_limit_is_not_drawn` |
| Legend rows | One per named dataset. | `lunatui-widgets/tests/chart.rs::each_named_dataset_gets_a_legend_row` |
| Series colors | Cycle through theme tokens. | `lunatui-widgets/tests/chart.rs::series_colors_cycle_through_theme_tokens` |
| Dataset style | Replaces the theme color. | `lunatui-widgets/tests/chart.rs::a_dataset_style_replaces_the_theme_color` |
| Legend swatches | Use the series color. | `lunatui-widgets/tests/chart.rs::legend_swatches_use_the_series_color` |
| Axes by state | Follow the widget state. | `lunatui-widgets/tests/chart.rs::axes_follow_the_widget_state` |
| Disabled | Dims the series. | `lunatui-widgets/tests/chart.rs::disabled_dims_the_series` |
| Axis style | Replaces the line style only. | `lunatui-widgets/tests/chart.rs::an_axis_style_replaces_the_line_style_only` |
| Label style | Replaces label and title style. | `lunatui-widgets/tests/chart.rs::a_label_style_replaces_the_label_and_title_style` |
| Background | Fills the area. | `lunatui-widgets/tests/chart.rs::the_background_fills_the_area` |
| Second render | Nothing remains of the first. | `lunatui-widgets/tests/chart.rs::a_second_render_leaves_nothing_of_the_first` |
| Offsets | Draws the same anywhere. | `lunatui-widgets/tests/chart.rs::charts_draw_the_same_at_any_offset` |
| Tiny areas | No panic. | `lunatui-widgets/tests/chart.rs::degenerate_areas_do_not_panic` |
| Pixel plots | Antialiased lines; axes stay in cells. | `lunatui-widgets/tests/pixel_chart.rs::existing_chart_calls_use_native_antialiased_lines_and_keep_axes_in_cells` |
| Reversed backgrounds | Use the cell renderer. | `lunatui-widgets/tests/pixel_chart.rs::reversed_backgrounds_keep_the_cell_renderer_instead_of_using_the_unswapped_color` |
| Declined pixel path | Reproduces the cell chart and legend. | `lunatui-widgets/tests/pixel_chart.rs::every_declined_pixel_path_reproduces_the_complete_cell_chart_and_legend` |
| Excessive data | Falls back before submitting an image. | `lunatui-widgets/tests/pixel_chart.rs::excessive_data_work_falls_back_before_submitting_an_image` |
| `measure` | Takes all available space. | `no test yet` |
| Agent reads the data | The value gives both axes and every dataset's points. | `lunatui-widgets/tests/agent_read_charts.rs::an_agent_reads_each_dataset_of_a_chart_and_both_axes` |

## Related

- [`bar-chart.md`](bar-chart.md): labeled bars.
- [`pie-chart.md`](pie-chart.md): shares of a whole.
- [`canvas.md`](canvas.md): free drawing.
- `Sparkline`: a trend with no scale.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/chart.rs::series_colors_cycle_through_theme_tokens`
- `lunatui-widgets/tests/chart.rs::x_labels_hug_the_ends_and_center_between`
- `lunatui-widgets/tests/pixel_chart.rs::existing_chart_calls_use_native_antialiased_lines_and_keep_axes_in_cells`
- `lunatui-widgets/tests/chart.rs::a_step_area_holds_each_value_until_the_next_point_and_ends_in_one_column`
- `lunatui-widgets/tests/chart.rs::a_step_outline_runs_level_then_rises_at_the_next_point`
- `lunatui-widgets/tests/chart.rs::a_single_point_step_is_a_point_and_steps_outside_the_bounds_are_clipped`
- `lunatui-widgets/tests/pixel_chart.rs::a_pixel_step_area_fills_each_gap_to_the_next_point_and_the_last_point_one_cell`
