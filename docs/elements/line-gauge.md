# LineGauge

A one-row progress line: `━` for the filled part and `─` for the rest.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::LineGauge` |
| Crate | `lunatui-widgets` |
| Feature | `line-gauge` (off by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/line_gauge.rs` |
| Role | none |
| Agent actions | none |
| State | none; the application passes the ratio each frame |
| Checked at | 0.1.48 |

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

## Appearance and states

The line has no focus, hover or disabled look and does not read the theme. The application picks both styles.

## Layout

The line is drawn on the middle row of the area. A cell is filled when its left edge is below the ratio times the width, so any ratio above zero fills at least one cell, and a ratio of 0.34 on ten cells fills four. `measure` returns the available width and one row, and `0 x 0` for an empty area. An area with no width or height draws nothing.

## Input and state

`LineGauge` takes no events and keeps no state. Build it each frame.

## Named control and agent

`LineGauge` has no accessibility role and no agent action. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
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
