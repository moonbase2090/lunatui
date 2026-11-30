# Gauge

A one-row horizontal bar filled to a ratio from 0 to 1, in whole cells, in eighths of a cell, or with an antialiased pixel edge.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Gauge` |
| Crate | `lunatui-widgets` |
| Feature | always on; `pixel-gauge` (on by default) adds the pixel edge |
| Source | `lunatui-widgets/src/gauge.rs` |
| Role | none |
| Agent actions | none |
| State | none; the application passes the ratio each frame |
| Checked at | 0.1.48 |

## When to use

Use `Gauge` to show how full something is when the bar itself is the point: disk use, a quota, a load. It paints in the style you give it and does not read the theme. For a bar with a label, percentage and states from the theme, use [`progress-bar.md`](progress-bar.md). For a thin line that fits in a table cell, use [`line-gauge.md`](line-gauge.md). For a series over time, use [`sparkline.md`](sparkline.md).

## Quick start

```rust,ignore
use lunatui_core::{Rect, Style};
use lunatui_widgets::{Gauge, Widget};

Gauge::new(0.45)
    .sub_cell(true)
    .gauge_style(Style::new().fg(fill))
    .track_style(Style::new().bg(track))
    .render(Rect::new(0, 0, 8, 1), &mut cx);
```

`fill` and `track` are colors the application picks, for example from the theme.

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | no block, `Style::new()`, no track, whole cells, pixels on | A gauge at the ratio, clamped to 0 through 1. |
| `block` | none | Draws a `Block` and keeps the bar in its inner area. |
| `gauge_style` | `Style::new()` | The style of the filled cells. |
| `track_style` | none | The style of the cells the fill has not reached. Without it those cells are reset to blank default-style cells. |
| `sub_cell` | `false` | Draws the end of the fill as a left eighth block, `▏` to `▉`. Any fraction past the last whole cell shows at least `▏`. |
| `pixels` | `true` | Uses an antialiased pixel fill when the frame supports it. `false` keeps the cell renderer. Builds without `pixel-gauge` use cells. |

## Appearance and states

The filled cells are `█` in `gauge_style`. The unfilled cells are spaces in `track_style`. The gauge has no focus, hover or disabled look: the application chooses the styles. A dim attribute in `gauge_style` halves the foreground of the pixel fill.

The pixel fill is used only when the frame has an image sink with measured cell metrics and the cells it would replace are the cells the gauge just drew with plain attributes. When any check fails, the cell drawing stays as it is. When it is used, the cells under the image are blanked so the two do not overlap, and the fraction of the last cell follows the exact ratio, not the eighths.

## Layout

The bar is one row, drawn on the middle row of the area (or of the block's inner area). Other rows are not touched. A whole cell is filled when its right edge is at or below the ratio, so 0.45 of eight cells fills three. `measure` returns the available width and a height of at most three rows, and `0 x 0` for an empty area. A ratio of zero, a NaN ratio, or an area with no inner width draws no fill.

## Input and state

`Gauge` takes no events and keeps no state. Build it each frame from the current ratio. The ratio is clamped when the gauge is built.

## Named control and agent

`Gauge` has no accessibility role and no agent action. An agent reads the value from the application's own data. Put the gauge in a `NamedControl` or beside a text label when its meaning should be named. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| `sub_cell` | The end of the fill is drawn in eighths. | `lunatui-widgets/tests/gauge.rs::sub_cell_draws_the_fractional_end_in_eighths` |
| Without `sub_cell` | Whole cells only. | `lunatui-widgets/tests/gauge.rs::without_sub_cell_the_gauge_keeps_whole_cells` |
| Shorter render over a longer one, no track | The old fill is cleared. | `lunatui-widgets/tests/gauge.rs::a_shorter_render_without_a_track_clears_the_old_fill` |
| `track_style` | Styles the unfilled cells. | `lunatui-widgets/tests/gauge.rs::track_style_fills_the_unfilled_cells` |
| Pixel edge | Antialiased, without `sub_cell`. | `lunatui-widgets/tests/pixel_gauge.rs::continuous_native_edge_is_antialiased_without_sub_cell` |
| Pixel edge and the partial cell | The partial cell's background stays distinct from the track. | `lunatui-widgets/tests/pixel_gauge.rs::partial_cell_background_stays_distinct_from_the_track` |
| Dim fill | Halves the foreground, keeps the backgrounds. | `lunatui-widgets/tests/pixel_gauge.rs::dim_halves_foreground_and_keeps_backgrounds` |
| Unsupported fill attributes | The pixel fill declines. | `lunatui-widgets/tests/pixel_gauge.rs::unsupported_fill_attributes_decline_even_without_a_legacy_fill_cell` |
| A declined pixel fill | Cells, clusters and dirty spans stay exactly as the cell renderer left them. | `lunatui-widgets/tests/pixel_gauge.rs::every_early_and_late_decline_keeps_exact_cells_clusters_and_dirty_spans` |
| A block | The image stays inside the bar row. | `lunatui-widgets/tests/pixel_gauge.rs::optional_block_and_other_inner_rows_stay_outside_the_image` |
| Zero, NaN, empty inner area | No image is submitted; a full ratio fills. | `lunatui-widgets/tests/pixel_gauge.rs::zero_nan_and_empty_inner_areas_submit_nothing_and_full_ratio_fills` |
| `pixels(false)` or no sink | The eighths renderer, with no metric queries. | `lunatui-widgets/tests/pixel_gauge.rs::pixels_false_and_no_sink_keep_legacy_eighths_without_queries` |
| Shrinking ratio | Previous cell ink is cleared without touching other rows. | `lunatui-widgets/tests/pixel_gauge.rs::shrinking_and_zero_frames_clear_previous_cell_ink_without_touching_other_rows` |
| `measure` | Available width, at most three rows. | `no test yet` |
| Agent reads the value | No role or action exists for it. | `no test yet` |

## Related

- [`line-gauge.md`](line-gauge.md): a one-row line.
- [`progress-bar.md`](progress-bar.md): a themed bar with a label.
- [`sparkline.md`](sparkline.md): a series of bars.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/gauge.rs::sub_cell_draws_the_fractional_end_in_eighths`
- `lunatui-widgets/tests/pixel_gauge.rs::continuous_native_edge_is_antialiased_without_sub_cell`
