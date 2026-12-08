# BarChart

Bars scaled to the largest value, vertical or horizontal, single or in labeled groups, with optional value text on each bar.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::BarChart`, `lunatui_widgets::Bar`, `lunatui_widgets::BarGroup`, `lunatui_widgets::BarDirection` |
| Crate | `lunatui-widgets` |
| Feature | `barchart` (on by default, because the default feature `pixel-barchart` enables it; part of `all-widgets`); `pixel-barchart` adds antialiased bar ends |
| Source | `lunatui-widgets/src/bar_chart.rs` |
| Role | `Chart`: inside a `NamedControl` for its data, or registered by the application with its render-mode state |
| Agent actions | `set_chart_render_mode` when registered with its render-mode state; none otherwise |
| State | none; the application owns the values |
| Checked at | 0.1.49 |

## When to use

Use `BarChart` to compare a few labeled quantities: requests per route, errors per service, a score by team. Bars are `u64` and start at zero. For points with a numeric x axis, or for lines, use [`chart.md`](chart.md). For shares of a whole, use [`pie-chart.md`](pie-chart.md). For a trend with no labels, use `Sparkline`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Bar, BarChart, Widget};

let bars = [Bar::new(0), Bar::new(8)];
BarChart::from_bars(&bars).render(Rect::new(0, 0, 5, 2), &mut cx);
```

## Construction

`BarChart`:

| Method | Default | Effect |
|---|---|---|
| `from_bars` | vertical, width 1, bar gap 1, group gap 2, themed, pixels on | A chart of bars in one unlabeled group. |
| `from_groups` | as above | A chart of groups of bars. |
| `direction` | `BarDirection::Vertical` | `Vertical` bars rise from the bottom; `Horizontal` bars grow right from the left edge. |
| `bar_width` | `1` | The thickness of a bar: columns when vertical, rows when horizontal. Zero is one. |
| `bar_gap` | `1` | Cells between bars in a group. |
| `group_gap` | `2` | Cells between groups. |
| `max` | the largest value | The value that fills the bar. Zero draws nothing. |
| `show_values` | `false` | Prints each bar's number. A `text_value` is shown even when this is off. |
| `state` | `WidgetState::Normal` | The theme look for bars and text with no explicit style. |
| `background` | none | A style that fills the cells the chart does not draw. |
| `style` | none | Replaces the bar style given by the state. |
| `label_style` | none | Replaces the label style. |
| `value_style` | none | Replaces the style of value text on a bar that is too short to hold it. |
| `pixels` | `true` | Uses antialiased fills when the frame supports them. `false` selects the cell renderer. |

`Bar`:

| Method | Effect |
|---|---|
| `new` | A bar of a value, without a label. |
| `label` | Text under the bar (vertical) or to its left (horizontal). |
| `text_value` | Text drawn on the bar in place of its number. |
| `style` | A style for this bar only. |

`BarGroup`: `new` takes a slice of bars, and `label` puts text centered under the group (vertical) or on a line above it (horizontal). `BarDirection` is `non_exhaustive`; keep a wildcard arm.

## Appearance and states

Bars use the `Accent` token, `FocusRing` when focused, and dimmed `TextPrimary` when disabled. An explicit `style` wins over the state. Partial lengths are drawn in eighth blocks in cell mode (`▁` to `█` going up, `▏` to `█` going right) and with antialiased fills when a measured image presenter takes them. Text and labels stay in cells.

Value text sits above a vertical bar that leaves room, and inside a bar that fills the chart. Horizontal value text sits inside a long bar and after a short one. Text longer than its space is cut with `…`. A bar's own `style` and the chart `style` color its fill; `value_style` colors text drawn on a bar too short to hold it.

## Layout

Each bar's length is its value over `max`, or over the largest value in the chart. Vertical labels take the bottom row, centered and cut to the bar; group labels sit under bar labels. A horizontal chart puts labels in a column at the left, at most half the width, centered on the middle row of a thick bar, and a group label on a heading line above its group. Bars past the edge are clipped. A chart with no plot rows draws nothing, and its text values are skipped. `measure` takes all the available space. The area is drawn in full, so nothing of an earlier frame remains.

## Input and state

`BarChart` takes no events and keeps no state. The application owns the values and builds the chart each frame.

## Named control and agent

Wrap the chart in `NamedControl::new(id, AccessibilityRole::Chart, &chart).name(...)` and an agent reads it. The control's value is one line per fact: `scale:` gives `0..max`, the fixed `max` or the largest value, then `bars:` for a chart built from bars, or one `group 0 Q1:` line per group, lists each bar as `label = value`, or the value alone for a bar with no label. See [named controls](../named-controls.md).

`BarChart::chart_render_mode` overrides the session mode. `BarChart::render_chart` draws the widget and returns the requested, effective, and supported modes. To let an agent read and switch the mode, [register a chart control](../named-controls.md#query-and-change-chart-render-modes); to give one control both the data and the mode, add the widget's `control_value` and `control_range` to that registration.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Vertical bars | Rise from the bottom. | `lunatui-widgets/tests/bar_chart.rs::vertical_bars_rise_from_the_bottom` |
| Partial heights | Eighth blocks. | `lunatui-widgets/tests/bar_chart.rs::partial_heights_use_eighth_blocks` |
| `max` | Scales the bars. | `lunatui-widgets/tests/bar_chart.rs::max_scales_the_bars` |
| Zero `max` or zero values | Draw nothing. | `lunatui-widgets/tests/bar_chart.rs::zero_max_and_zero_values_draw_nothing` |
| `bar_width` and gaps | Set the layout. | `lunatui-widgets/tests/bar_chart.rs::bar_width_and_gap_set_the_layout` |
| `bar_width(0)` | Is one. | `lunatui-widgets/tests/bar_chart.rs::bar_width_zero_is_one` |
| Bars past the edge | Clipped. | `lunatui-widgets/tests/bar_chart.rs::bars_past_the_edge_are_clipped` |
| Tiny areas | No panic. | `lunatui-widgets/tests/bar_chart.rs::degenerate_areas_do_not_panic` |
| Labels | Take the bottom row. | `lunatui-widgets/tests/bar_chart.rs::bar_labels_take_the_bottom_row` |
| Long labels | Centered and cut to the bar. | `lunatui-widgets/tests/bar_chart.rs::bar_labels_center_and_clip_to_the_bar` |
| Group labels | Under the bar labels. | `lunatui-widgets/tests/bar_chart.rs::group_labels_sit_under_bar_labels` |
| Groups | Separated by the group gap. | `lunatui-widgets/tests/bar_chart.rs::groups_are_separated_by_the_group_gap` |
| `text_value` | Drawn on the bar. | `lunatui-widgets/tests/bar_chart.rs::text_value_is_drawn_on_the_bar` |
| `show_values` | Prints the number; `text_value` wins. | `lunatui-widgets/tests/bar_chart.rs::show_values_prints_the_number_and_text_value_wins` |
| Value on a short bar | Uses the value style. | `lunatui-widgets/tests/bar_chart.rs::value_on_a_short_bar_uses_the_value_style` |
| Horizontal bars | Grow to the right. | `lunatui-widgets/tests/bar_chart.rs::horizontal_bars_grow_to_the_right` |
| Horizontal without labels | Start at the edge. | `lunatui-widgets/tests/bar_chart.rs::horizontal_bars_without_labels_start_at_the_edge` |
| Horizontal thickness | `bar_width` is the row thickness. | `lunatui-widgets/tests/bar_chart.rs::horizontal_bar_width_is_the_row_thickness` |
| Horizontal groups | Get a heading line. | `lunatui-widgets/tests/bar_chart.rs::horizontal_groups_get_a_heading_line` |
| Horizontal value | Inside a long bar, after a short one. | `lunatui-widgets/tests/bar_chart.rs::horizontal_value_goes_inside_a_long_bar_and_after_a_short_one` |
| Horizontal label column | At most half the width. | `lunatui-widgets/tests/bar_chart.rs::horizontal_label_column_is_at_most_half_the_width` |
| State | Picks theme tokens for bars. | `lunatui-widgets/tests/bar_chart.rs::state_picks_theme_tokens_for_bars` |
| Explicit styles | Win over state. | `lunatui-widgets/tests/bar_chart.rs::explicit_styles_win_over_state` |
| `label_style` | Applies to labels. | `lunatui-widgets/tests/bar_chart.rs::label_style_is_applied_to_labels` |
| Glyphs against a reference chart | Match ratatui. | `lunatui-widgets/tests/bar_chart.rs::bar_glyphs_match_the_reference_chart` |
| Background | Kept behind the bars. | `lunatui-widgets/tests/bar_chart.rs::bars_keep_the_background_behind_them` |
| Background style | Fills cells the chart does not draw. | `lunatui-widgets/tests/bar_chart.rs::the_background_style_fills_cells_the_chart_does_not_draw` |
| Value above a bar | When the bar leaves room. | `lunatui-widgets/tests/bar_chart.rs::value_sits_above_a_bar_that_leaves_room` |
| Long value text | Cut with an ellipsis. | `lunatui-widgets/tests/bar_chart.rs::long_text_is_cut_with_an_ellipsis` |
| Text values with no plot rows | Skipped. | `lunatui-widgets/tests/bar_chart.rs::text_value_in_a_chart_with_no_plot_rows_is_skipped` |
| Offsets | Draws the same anywhere. | `lunatui-widgets/tests/bar_chart.rs::charts_draw_the_same_at_any_offset` |
| Second render | Nothing remains of the first. | `lunatui-widgets/tests/bar_chart.rs::a_second_render_leaves_nothing_of_the_first` |
| Pixel fills | Use raw values beyond eighth-cell precision. | `lunatui-widgets/tests/pixel_bar_chart.rs::default_vertical_fills_use_raw_values_beyond_eighth_cell_precision` |
| Horizontal pixel fills | Fractional right edges. | `lunatui-widgets/tests/pixel_bar_chart.rs::horizontal_fills_grow_right_with_fractional_pixel_edges` |
| Declined pixel path | Reproduces the complete cell chart. | `lunatui-widgets/tests/pixel_bar_chart.rs::all_early_and_late_declines_reproduce_complete_cells_and_dirty_bounds` |
| Explicit cells | No metrics are queried. | `lunatui-widgets/tests/pixel_bar_chart.rs::explicit_cells_and_incapable_sinks_do_not_query_native_metrics` |
| `measure` | Takes all available space. | `no test yet` |
| Agent reads the values | The value gives the scale and every bar, by group. | `lunatui-widgets/tests/agent_read_charts.rs::an_agent_reads_bars_groups_and_the_scale_of_a_bar_chart` |

## Related

- [`chart.md`](chart.md): points and lines on axes.
- [`pie-chart.md`](pie-chart.md): shares of a whole.
- `Sparkline`: a trend.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/bar_chart.rs::vertical_bars_rise_from_the_bottom`
- `lunatui-widgets/tests/bar_chart.rs::state_picks_theme_tokens_for_bars`
- `lunatui-widgets/tests/pixel_bar_chart.rs::default_vertical_fills_use_raw_values_beyond_eighth_cell_precision`
