# LineGauge

A one-row progress line: `━` for the filled part and `─` for the rest.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::LineGauge` |
| Crate | `lunatui-widgets` |
| Feature | `line-gauge` (off by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/line_gauge.rs`, `lunatui-widgets/src/line_gauge/graphite.rs` |
| Role | none of its own; wrap it in a `NamedControl` with `AccessibilityRole::Meter` |
| Agent actions | none; an agent reads it |
| State | none; the application passes the ratio each frame |
| Checked at | 0.1.51 |

## When to use

Use `LineGauge` where a bar is too heavy: beside a label, inside a list row, under a heading. It always shows some fill once the ratio is above zero. For a thicker bar with eighths or a pixel edge, use [`gauge.md`](gauge.md). For a themed bar with states, use [`progress-bar.md`](progress-bar.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{LineGauge, Widget};

LineGauge::new(0.5).render(Rect::new(0, 0, 8, 1), &mut cx);
```

This draws `━━━━────`.

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | `Style::new()` for both parts | A line at the ratio, clamped to 0 through 1. |
| `filled_style` | `Style::new()` | The style of the `━` cells. |
| `unfilled_style` | `Style::new()` | The style of the `─` cells. |
| `pixels` | `true` | Draws a smooth rounded line in Graphite mode. Set it to `false` to keep the cell line there too. |

## Appearance and states

The line has no focus, hover or disabled look. The application picks both styles.

In Graphite mode, when the sink takes pixels, the line is a rounded track on the middle row, a quarter of a cell tall, and the fill ends at the exact ratio instead of at a whole cell. The foregrounds of `filled_style` and `unfilled_style` color it. A part with no color of its own takes the theme `accent` for the fill and `surface.1` for the track. The cells under the line are blanked. In Cell mode, or when the sink declines, the output is the cell line above, byte for byte.

## Layout

The line is drawn on the middle row of the area. A cell is filled when its left edge is below the ratio times the width, so any ratio above zero fills at least one cell, and a ratio of 0.34 on ten cells fills four. `measure` returns the available width and one row, and `0 x 0` for an empty area. An area with no width or height draws nothing.

## Input and state

`LineGauge` takes no events and keeps no state. Build it each frame.

## Named control and agent

Wrap `LineGauge` in a `NamedControl` with `AccessibilityRole::Meter` and a name. Its ratio is reported as a whole percent in the control's `range`, which an agent reads from a snapshot, a query or a subscription. The percent is the nearest one. A ratio that is exactly half-way between two percents in binary takes the lower one (0.125 is 12); a decimal half-way value such as 0.025 is stored a little above or below the half-way point and rounds by that (0.025 is 3). The gauge takes no action, and the accessibility export never writes the reading. See [named controls](../named-controls.md).

What a person sees, and what an agent reads:

| Human sees | Agent reads | Result | Test |
|---|---|---|---|
| The filled part of the line, as a share of its width | the control's `range`: `min` 0, `max` 100, `now` the percent | The reading is the fill a person sees, as a whole percent of the width; the gauge prints no number itself. A `LineGauge` and a `ProgressBar` give the same percent for the same stored ratio, but the gauge stores an `f32` and the bar an `f64`, so a decimal such as 0.045 reads 5 on the gauge and 4 on the bar. | `lunatui-widgets/tests/agent_read_gauges.rs::an_agent_reads_the_same_reading_a_person_sees_as_the_gauges_fill`; `lunatui-widgets/tests/agent_read_gauges.rs::a_line_gauge_and_a_progress_bar_round_every_ratio_to_the_same_percent` |
| The value change as the application moves it | a snapshot or `Subscription` | A new reading is a change. | `no test yet` |
| Focus, activate, set a value | none | A gauge has no input, so `act` with `scroll` is refused. | `lunatui-widgets/tests/agent_read_gauges.rs::an_agent_reads_the_text_big_text_draws_and_has_no_action_to_take` |


## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Graphite fill | The fill ends at the exact ratio, not at a whole cell. | `lunatui-widgets/tests/graphite_widgets.rs::a_graphite_line_gauge_ends_its_fill_at_the_exact_ratio` |
| Graphite colors | Parts without a color use the theme, any progress shows and full reaches the end. | `lunatui-widgets/tests/graphite_widgets.rs::a_graphite_line_gauge_uses_theme_colors_by_default_and_shows_any_progress` |
| Cell output | Cell mode, a declining sink and `pixels(false)` draw the cell line unchanged. | `lunatui-widgets/tests/graphite_widgets.rs::a_line_gauge_draws_the_cell_mode_cells_when_pixels_are_not_shown` |
| Small ratio | Rounds up so any progress shows. | `lunatui-widgets/tests/line_gauge.rs::filled_cells_round_up_so_any_progress_shows` |
| Styles | Each applies to its own part. | `lunatui-widgets/tests/line_gauge.rs::filled_and_unfilled_styles_apply_to_their_parts` |
| Ratio out of range | Clamped to 0 and 1. | `lunatui-widgets/tests/line_gauge.rs::ratio_is_clamped` |
| `measure` | Available width, one row. | `no test yet` |
| Agent reads the value | No role or action exists for it. | `no test yet` |

## Related

- [`gauge.md`](gauge.md): a bar with eighths or a pixel edge.
- [`progress-bar.md`](progress-bar.md): a themed bar.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/line_gauge.rs::filled_cells_round_up_so_any_progress_shows`
- `lunatui-widgets/tests/line_gauge.rs::ratio_is_clamped`
- `lunatui-widgets/tests/graphite_widgets.rs::a_graphite_line_gauge_ends_its_fill_at_the_exact_ratio`
- `lunatui-widgets/tests/graphite_widgets.rs::a_graphite_line_gauge_uses_theme_colors_by_default_and_shows_any_progress`
- `lunatui-widgets/tests/graphite_widgets.rs::a_line_gauge_draws_the_cell_mode_cells_when_pixels_are_not_shown`
- `lunatui-widgets/tests/agent_read_gauges.rs::an_agent_reads_the_same_reading_a_person_sees_as_the_gauges_fill`
- `lunatui-widgets/tests/agent_read_gauges.rs::an_agent_reads_the_text_big_text_draws_and_has_no_action_to_take`
