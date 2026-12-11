# Sparkline

A column chart of sampled values, one bar per cell of width, in block steps or with an antialiased pixel fill.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Sparkline`, `lunatui_widgets::braille_trend`, `lunatui_widgets::SparklineBar`, `lunatui_widgets::SparklineValue`, `lunatui_widgets::BarSet`, `lunatui_widgets::Baseline`, `lunatui_widgets::RenderDirection`, `lunatui_widgets::NINE_LEVELS`, `lunatui_widgets::THREE_LEVELS` |
| Crate | `lunatui-widgets` |
| Feature | `sparkline` (on by default, because the default feature `pixel-sparkline` enables it; part of `all-widgets`); `pixel-sparkline` and `pixel-cx` add the pixel and Graphite drawing |
| Source | `lunatui-widgets/src/sparkline.rs` |
| Role | `Chart` inside a `NamedControl`, which carries its data and its render-mode state |
| Agent actions | `set_chart_render_mode` |
| State | none; the application owns the samples |
| Checked at | 0.1.50 |

## When to use

Use `Sparkline` for a short trend that sits in a row or a small panel: requests per second, latency, queue depth. It shows shape, not values. For axes, labels and several series, use `Chart`. For one number against a limit, use [`gauge.md`](gauge.md) or [`line-gauge.md`](line-gauge.md).

## Quick start

```rust,ignore
use lunatui_core::{Rect, Style};
use lunatui_widgets::{Sparkline, Widget};

let data = [0_u64, 2, 4, 8];
Sparkline::new(&data)
    .style(Style::new())
    .render(Rect::new(0, 0, 4, 1), &mut cx);
```

The data is `&[u64]`, `&[Option<u64>]` or `&[SparklineBar]`. Anything that implements `SparklineValue` works.

## Construction

`Sparkline`:

| Method | Default | Effect |
|---|---|---|
| `new` | scale to the tallest sample, `NINE_LEVELS`, left to right, `Baseline::Zero`, pixels on | A sparkline over the samples. |
| `block` | none | Draws a `Block` and puts the bars in its inner area. |
| `style` | none | Paints every present bar with this style as given and turns the theme colouring off. |
| `absent_value_style` | `Style::new()` | The style layered on a missing sample. |
| `absent_value_symbol` | a space | The glyph drawn in every row of a missing sample. |
| `max` | the tallest present sample | The upper end of the scale. |
| `bar_set` | `NINE_LEVELS` | The glyphs for the nine bar heights. `THREE_LEVELS` has empty, half and full. |
| `row_styles` | none | A style per row from the top, layered over the bar style; the last repeats. |
| `direction` | `RenderDirection::LeftToRight` | Which side receives the first sample. |
| `baseline` | `Baseline::Zero` | `Zero` makes zero the bottom of a bar; `Minimum` makes the smallest sample the bottom. |
| `pixels` | `true` | Allows the pixel fill when the frame supports it and the Graphite lane in Graphite mode. `false` selects the cell renderer in every mode. |
| `state` | `WidgetState::Normal` | The theme look used when `style` is not set. |

`braille_trend(values, cells, bounds)` is a function, not a builder: it returns the latest `cells * 2` samples as one line of Braille dots, two samples to a cell, for a table cell or a label (a history column in a process table, say). Each sample is one dot at one of four heights between the lowest and highest sample, or between `bounds` when given. A series that never varies sits on the second row from the bottom, a shorter series leaves blank cells at the left, and a sample that is not finite leaves its dot out. The text is a picture: put the numbers in a column beside it for an agent to read.

`SparklineBar`: `value` is a present sample, `absent` is a missing one, `style` sets a style for that bar, and `sample` returns the value if there is one. Zero is a present sample with no height; a missing sample is not zero. `u64`, `Option<u64>` and `SparklineBar` convert to `SparklineBar`.

## Appearance and states

With `style` set, bars use it as given. Without it, bars follow the theme: the series is `TextPrimary` and the latest drawn sample is `Accent`. `Focused` makes the series `Accent` and the latest sample `FocusRing` and bold. `Disabled` makes every bar `TextPrimary` and dim. Hover, pressed, invalid and open look like normal.

The bar's own style is layered on the column style, and a row style is layered on top of that. A color of `Color::Default` in a layered style leaves that channel alone.

## Layout

One sample takes one column, and only as many samples as there are columns are drawn, from the first. Height is scaled to the area's rows in eighths of a cell, so a two-row area has sixteen steps. A missing sample fills its whole column with the absent symbol. `measure` returns one row and one column per sample, clamped to the available size, and `0 x 0` for an empty area. A zero-size area draws nothing and does not read the samples.

## Input and state

`Sparkline` takes no events and keeps no state. The application keeps the sample buffer and passes a slice each frame; a rolling window is the application's `Vec` or ring buffer.

## Named control and agent

Wrap the sparkline in `NamedControl::new(id, AccessibilityRole::Chart, &sparkline).name(...)` and an agent reads it. The control's value is one line per fact: `values:` lists every sample, `-` for a missing one, and `scale:` gives the readings the bars are drawn between, `0..max` or, with `Baseline::Minimum`, `smallest..max`. Its `range` is that scale with `now` the latest present sample, and a sparkline with no present sample has none. A disabled sparkline reads as disabled. See [named controls](../named-controls.md).

`Sparkline::chart_render_mode` overrides the session mode. `Sparkline::render_chart` draws the widget and returns the requested, effective, and supported modes. To let an agent read and switch the mode, [register a chart control](../named-controls.md#query-and-change-chart-render-modes); to give one control both the data and the mode, add the widget's `control_value` and `control_range` to that registration.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Nine-level bars | Match ratatui. | `lunatui-widgets/tests/sparkline.rs::nine_level_bars_match_ratatui` |
| Two-row area | Bars stack across rows. | `lunatui-widgets/tests/sparkline.rs::double_height_bars_match_ratatui` |
| Right to left | The first sample is on the right. | `lunatui-widgets/tests/sparkline.rs::right_to_left_matches_ratatui` |
| Explicit `max` or zero | Match ratatui. | `lunatui-widgets/tests/sparkline.rs::explicit_max_and_zero_max_match_ratatui` |
| Very large values | Keep full precision. | `lunatui-widgets/tests/sparkline.rs::extreme_values_keep_ratatui_precision` |
| Missing samples | Drawn with the absent symbol and style. | `lunatui-widgets/tests/sparkline.rs::absent_samples_match_ratatui` |
| Per-bar styles | Layer on the sparkline style. | `lunatui-widgets/tests/sparkline.rs::per_bar_styles_match_ratatui` |
| `row_styles` | A vertical gradient over the bar style. | `lunatui-widgets/tests/sparkline.rs::row_styles_apply_a_vertical_gradient_over_the_sparkline_style` |
| `THREE_LEVELS` and a block | Match ratatui. | `lunatui-widgets/tests/sparkline.rs::three_levels_and_bordered_block_match_ratatui` |
| Default bar set | `NINE_LEVELS`. | `lunatui-widgets/tests/sparkline.rs::default_bar_set_is_nine_levels` |
| `Baseline::Minimum` | The floor is the smallest sample. | `lunatui-widgets/tests/sparkline.rs::minimum_baseline_lifts_the_floor` |
| Themed states | Normal, focused and disabled use their tokens. | `lunatui-widgets/tests/sparkline.rs::themed_states_use_distinct_tokens` |
| Trend text | One dot per sample at four heights, two to a cell. | `lunatui-widgets/tests/sparkline.rs::a_trend_is_one_dot_per_sample_two_to_a_cell_at_four_heights` |
| Trend length | The newest samples are kept and a short series is padded at the left. | `lunatui-widgets/tests/sparkline.rs::a_trend_keeps_the_newest_samples_and_pads_a_short_series_at_the_left` |
| Trend scale | A flat series sits one step up and `bounds` fix the scale. | `lunatui-widgets/tests/sparkline.rs::a_flat_series_sits_one_step_up_and_bounds_fix_the_scale` |
| Trend with bad samples | A sample that is not finite leaves its dot out. | `lunatui-widgets/tests/sparkline.rs::samples_that_are_not_finite_leave_their_dot_out` |
| `measure` | One column per sample, one row. | `lunatui-widgets/tests/sparkline.rs::measure_follows_the_sample_count` |
| Zero area | The grid stays blank. | `lunatui-widgets/tests/sparkline.rs::zero_area_leaves_the_grid_blank` |
| Pixel heights | Native heights go beyond eighth-cell steps. | `lunatui-widgets/tests/pixel_sparkline.rs::default_calls_render_raw_antialiased_heights_beyond_eighth_cells` |
| Declined pixel fill | The cells stay exactly as drawn. | `lunatui-widgets/tests/pixel_sparkline.rs::every_native_decline_keeps_the_exact_original_cells_and_dirty_spans` |
| Off or incapable frame | No metrics are queried. | `lunatui-widgets/tests/pixel_sparkline.rs::off_and_incapable_paths_do_not_query_metrics_and_zero_area_does_not_read_values` |
| More samples than columns | Only the first columns' worth are drawn. | `no test yet` |
| Agent reads the series | The value lists every sample and the scale drawn; the range ends at the latest sample, and `+` in the app shows up in both the bars and the value. | `lunatui-widgets/tests/agent_read_charts.rs::an_agent_reads_a_sparkline_s_samples_and_the_scale_its_bars_are_drawn_on` |
| Agent acts on it | A `Chart` in a `NamedControl` takes only `set_chart_render_mode`; a disabled chart still reads its data and lists `disabled`. | `lunatui-widgets/tests/agent_read_charts.rs::a_chart_takes_only_a_render_mode_and_a_disabled_one_says_so` |
| Agent switches its render mode | A `NamedControl` carries the chart's requested, effective and supported modes beside its data, and the next frame draws in the mode the agent chose. | `lunatui-widgets/tests/agent_read_charts.rs::a_named_chart_carries_its_render_mode_without_a_second_registration` |
| Agent switches chart mode | The next draw reports the selected mode and falls back if the image is declined. | `lunatui-widgets/tests/pixel_sparkline.rs::agent_switches_chart_modes_and_observes_a_declined_raster_fall_back` |
| One control with data and mode | The data text and the render-mode state share one `Chart` control; switching the mode leaves the data as it was. | `lunatui-widgets/tests/agent_read_charts.rs::one_chart_control_carries_the_data_and_the_render_mode_an_agent_switches` |

## Related

- [`gauge.md`](gauge.md) and [`line-gauge.md`](line-gauge.md): one value against a limit.
- [`heatmap.md`](heatmap.md): a grid of values.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/sparkline.rs::nine_level_bars_match_ratatui`
- `lunatui-widgets/tests/sparkline.rs::themed_states_use_distinct_tokens`
- `lunatui-widgets/tests/pixel_sparkline.rs::default_calls_render_raw_antialiased_heights_beyond_eighth_cells`
- `lunatui-widgets/tests/sparkline.rs::a_trend_is_one_dot_per_sample_two_to_a_cell_at_four_heights`
- `lunatui-widgets/tests/sparkline.rs::a_trend_keeps_the_newest_samples_and_pads_a_short_series_at_the_left`
- `lunatui-widgets/tests/sparkline.rs::a_flat_series_sits_one_step_up_and_bounds_fix_the_scale`
- `lunatui-widgets/tests/sparkline.rs::samples_that_are_not_finite_leave_their_dot_out`
