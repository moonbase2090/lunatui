# StackedBar

A bar split into colored parts, each as wide as its share of the whole, with a dotted tail for what is left over.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::StackedBar` |
| Crate | `lunatui-widgets` |
| Feature | `stacked-bar` (off by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/stacked_bar.rs` |
| Role | none of its own; wrap it in a `NamedControl` with `AccessibilityRole::Meter` |
| Agent actions | none; an agent reads it |
| State | none; the application passes the parts each frame |
| Checked at | 0.1.49 |

## When to use

Use `StackedBar` to show how one whole divides, such as memory by app or a context window by category, where each part needs its own color. For one part against a track, use [`line-gauge.md`](line-gauge.md) or [`progress-bar.md`](progress-bar.md), whose segment colors come from four theme tones.

## Quick start

```rust,ignore
use lunatui_core::{Color, Rect};
use lunatui_widgets::{StackedBar, Widget};

StackedBar::new(8.0)
    .part(2.0, Color::Rgb(0, 200, 120))
    .part(3.0, Color::Rgb(0, 120, 200))
    .render(Rect::new(0, 0, 8, 1), &mut cx);
```

This draws two cells of green, three of blue and a dotted tail.

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | no parts | A bar whose full width stands for the total. A total that is not above zero, or is NaN, draws only the tail. |
| `part` | | Adds a part of an amount in a color after the parts already there. Negative and NaN amounts count as zero; a part that runs past the total is cut off at the end of the bar. |
| `empty_style` | `Style::new()` | The style of the tail: its foreground is the dots, its background the cells behind them. |
| `dotted` | `true` | Draws `·` across the tail, or leaves it blank when `false`. |
| `percent` | | The whole percentage the parts cover, never above 100. |

## Appearance and states

The bar has no focus, hover or disabled look. The application picks every color, so a bar can use a dozen shades. A cell where two parts meet is an eighth block (`▏` to `▉`) in the color of the part before the edge on the color of the part after it, so each edge lands to an eighth of a cell. A cell wholly inside one part is a space on that part's background. The bar fills every row of its area.

## Layout

An edge falls at the part's running amount divided by the total, times eight times the width, rounded to the nearest eighth. A part that rounds to no width draws nothing. `measure` returns the available width and one row, and `0 x 0` for an empty area. An area with no width or height draws nothing.

## Input and state

`StackedBar` takes no events and keeps no state. Build it each frame.

## Named control and agent

Wrap `StackedBar` in a `NamedControl` with `AccessibilityRole::Meter` and a name. The share the parts cover is reported as a whole percent in the control's `range`, which an agent reads from a snapshot, a query or a subscription. The bar takes no action, so `act` with `scroll` is refused. An application that wants an agent to read each part lists the parts in the text beside the bar, as a table does. See [named controls](../named-controls.md).

What a person sees, and what an agent reads:

| Human sees | Agent reads | Result | Test |
|---|---|---|---|
| How much of the bar the parts cover | the control's `range`: `min` 0, `max` 100, `now` the percent | The reading is the covered share as a whole percent. | `lunatui-widgets/tests/stacked_bar.rs::an_agent_reads_the_covered_share_and_has_no_action_to_take` |
| Focus, activate, set a value | none | A bar has no input, so `act` with `scroll` is refused. | `lunatui-widgets/tests/stacked_bar.rs::an_agent_reads_the_covered_share_and_has_no_action_to_take` |

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| An edge inside a cell | An eighth block in the first part's color on the next part's color. | `lunatui-widgets/tests/stacked_bar.rs::a_part_that_ends_inside_a_cell_is_an_eighth_block_on_the_next_part` |
| The tail | Dotted by default, blank with `dotted(false)`, and in `empty_style`. | `lunatui-widgets/tests/stacked_bar.rs::the_tail_is_dotted_or_blank_and_takes_the_empty_style` |
| Parts past the total, NaN or negative amounts | Cut at the end of the bar, and counted as zero. | `lunatui-widgets/tests/stacked_bar.rs::parts_past_the_total_are_cut_and_odd_amounts_count_as_zero` |
| Several rows, an empty area | Every row is filled; an empty area draws nothing. | `lunatui-widgets/tests/stacked_bar.rs::it_fills_every_row_and_draws_nothing_in_an_empty_area` |
| A total of zero | Only the tail, and a reading of zero. | `lunatui-widgets/tests/stacked_bar.rs::a_total_of_zero_draws_only_the_tail_and_reads_zero_percent` |
| Reading | The covered percent. | `lunatui-widgets/tests/stacked_bar.rs::the_control_range_reads_the_covered_percent` |
| `measure` | Available width, one row. | `no test yet` |

## Related

- [`line-gauge.md`](line-gauge.md): one part against a track.
- [`progress-bar.md`](progress-bar.md): a themed bar with up to four tones.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/stacked_bar.rs::a_part_that_ends_inside_a_cell_is_an_eighth_block_on_the_next_part`
- `lunatui-widgets/tests/stacked_bar.rs::the_tail_is_dotted_or_blank_and_takes_the_empty_style`
- `lunatui-widgets/tests/stacked_bar.rs::parts_past_the_total_are_cut_and_odd_amounts_count_as_zero`
- `lunatui-widgets/tests/stacked_bar.rs::it_fills_every_row_and_draws_nothing_in_an_empty_area`
- `lunatui-widgets/tests/stacked_bar.rs::a_total_of_zero_draws_only_the_tail_and_reads_zero_percent`
- `lunatui-widgets/tests/stacked_bar.rs::the_control_range_reads_the_covered_percent`
- `lunatui-widgets/tests/stacked_bar.rs::an_agent_reads_the_covered_share_and_has_no_action_to_take`
