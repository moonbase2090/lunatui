# Lightcycle

A decorative animated trail that runs around the edge of its area, drawn with Braille dots. It is stateless: the application supplies the elapsed time for each frame.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Lightcycle` |
| Crate | `lunatui-widgets` |
| Feature | always on |
| Source | `lunatui-widgets/src/lightcycle.rs` |
| Role | none |
| Agent actions | none |
| State | none; the application keeps the clock |
| Checked at | 0.1.51 |

## When to use

Use `Lightcycle` for an idle or loading flourish around a panel or a splash area. It carries no information. For progress that means something, use `ProgressBar` or `Spinner`.

## Quick start

```rust,ignore
use std::time::Duration;
use lunatui_core::Rect;
use lunatui_widgets::{Lightcycle, Widget};

let frame = Lightcycle::new(started.elapsed()).period(Duration::from_secs(4));
frame.render(Rect::new(0, 0, 40, 10), &mut cx);
```

Request a redraw at the frame rate you want. The widget does not own a clock and does not schedule redraws.

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | | Samples a frame at the given elapsed time. |
| `period` | the path length in sub-cells divided by 60 per second | Sets the time for one lap. A zero period counts as one nanosecond. |
| `trail` | head `Rgb(90, 255, 190)`, tail `Rgb(20, 80, 110)` | Sets the head style and the style of the oldest part of the trail. |

## Appearance and states

The path is an octagon, a rectangle with chamfered corners, traced along the edge of the area in sub-cell steps of 2 columns by 4 rows per cell. The head leads a trail of 48 dots. Each lit cell shows a Braille glyph made of the dots in it, and the glyph colors fade from the head style to the tail style. Colors are blended in RGB when both are RGB; otherwise the head color is used for the first half of the trail and the tail color for the rest, and the same split chooses the attributes. Cells with no dot are left as they were, and the widget has no focus or disabled look.

## Layout

The path scales with the area: the chamfer is a quarter of the smaller sub-cell side, at least one, and never more than half of a side less one sub-cell, so in an area one cell wide it is zero and the path is a plain rectangle. An area with no width or height draws nothing. `measure` asks for one cell, clamped to the available size, so give the widget an area from the layout.

## Input and state

No input and no state. The same elapsed time gives the same frame, and the head wraps to the start after one period.

## Named control and agent

`Lightcycle` has no accessibility role and no agent action. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Time | The frame advances with elapsed time and wraps after one period. | `lunatui-widgets/tests/chrome.rs::lightcycle_raster_advances_with_virtual_time_and_wraps` |
| Default speed | Changes between frames at 60 Hz. | `lunatui-widgets/tests/chrome.rs::lightcycle_raster_changes_at_sixty_hertz_virtual_time` |
| Trail colors | Interpolated between head and tail; an empty area draws nothing. | `lunatui-widgets/tests/chrome.rs::lightcycle_raster_colors_the_trail_and_handles_empty_areas` |
| Octagon geometry | The chamfer and the lap length scale with the area. | `no test yet` |
| Non-RGB colors | The head color is used for the first half and the tail color for the rest. | `no test yet` |
| `measure` | One cell, clamped. | `no test yet` |

## Related

- [`progress-bar.md`](progress-bar.md): progress that means something.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/chrome.rs::lightcycle_raster_advances_with_virtual_time_and_wraps`
- `lunatui-widgets/tests/chrome.rs::lightcycle_raster_changes_at_sixty_hertz_virtual_time`
- `lunatui-widgets/tests/chrome.rs::lightcycle_raster_colors_the_trail_and_handles_empty_areas`
