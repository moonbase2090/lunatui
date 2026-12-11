# StatusDot

A one-cell `●` in the color of a state: ok, fail or idle.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::StatusDot`, `lunatui_widgets::StatusState` |
| Crate | `lunatui-widgets` |
| Feature | always on |
| Source | `lunatui-widgets/src/status_dot.rs` |
| Role | none |
| Agent actions | none |
| State | none |
| Checked at | 0.1.50 |

## When to use

Use `StatusDot` as a small state mark beside a name: a connection, a service, a test. For a mark with text, use [`badge.md`](badge.md). For work in progress, use [`spinner.md`](spinner.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{StatusDot, StatusState, Widget};

StatusDot::new(StatusState::Ok).render(Rect::new(0, 0, 1, 1), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | | A dot for a `StatusState`: `Ok`, `Fail` or `Idle`. |

## Appearance and states

The dot is `●` drawn in the foreground color of its state: the ok color for `Ok`, the fail color for `Fail`, and `text.primary` for `Idle` (there is no dimmer token yet). It sets no background.

## Layout

The dot is one cell: `measure` returns one by one, clamped to the available size, and an empty area draws nothing. It draws at the top left of the area it is given.

## Input and state

`StatusDot` takes no events and keeps no state. The application picks the state each frame.

## Named control and agent

`StatusDot` has no accessibility role and no agent action, and its state is carried by color only, so name the thing it marks in text next to it. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| `measure` | One cell. | `lunatui-widgets/tests/status_dot.rs::measure_is_one_cell` |
| `measure` clamp | Clamps to the available size. | `lunatui-widgets/tests/status_dot.rs::measure_clamps_to_available` |
| Empty area | Draws nothing. | `lunatui-widgets/tests/status_dot.rs::render_skips_zero_area` |
| Glyph | Renders the bullet. | `lunatui-widgets/tests/status_dot.rs::renders_bullet_glyph` |
| States | Each state has its own styled snapshot. | `lunatui-widgets/tests/status_dot.rs::styled_snapshots_differ_across_states` |
| Color profiles | Every state in truecolor at two sizes. | `lunatui-widgets/tests/status_dot.rs::every_state_truecolor_at_two_sizes` |
| Large area | Renders in an 80 by 24 area. | `lunatui-widgets/tests/status_dot.rs::renders_on_80_by_24_area` |
| Agent reads the state | No role or action exists for it. | `no test yet` |

## Related

- [`badge.md`](badge.md): a state mark with text.
- [`spinner.md`](spinner.md): work in progress.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/status_dot.rs::renders_bullet_glyph`
- `lunatui-widgets/tests/status_dot.rs::styled_snapshots_differ_across_states`
