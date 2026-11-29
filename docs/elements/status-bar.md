# StatusBar

A single-line status strip: text, plus segments drawn from the left edge and segments pinned to the right edge, each with its own style.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::StatusBar` |
| Crate | `lunatui-widgets` |
| Feature | always on |
| Source | `lunatui-widgets/src/status_bar.rs` |
| Role | none |
| Agent actions | none |
| State | none |
| Checked at | 0.1.48 |

## When to use

Use `StatusBar` for the footer line of an application: mode, file name, position. For a message that comes and goes, use [`toast.md`](toast.md). For the keys available now, use [`key-hint-bar.md`](key-hint-bar.md).

## Quick start

```rust,ignore
use lunatui_core::{Rect, Style};
use lunatui_widgets::{StatusBar, Widget};

StatusBar::new("ready")
    .left([("NORMAL ", Style::new())])
    .right([("Ln 3, Col 7", Style::new())])
    .render(Rect::new(0, 23, 80, 1), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | no style, no segments | A status line with this text. |
| `style` | `Style::new()` | The text style. The whole row is filled with it first. |
| `left` | none | Segments drawn from the left edge, each with its own style. The text from `new` follows the left segments. |
| `right` | none | Segments drawn so the last one ends at the right edge, each with its own style. |

## Appearance and states

Rendering first fills the whole row with the style, so a shorter status leaves nothing from the previous one behind. With no segments the text is drawn from the left edge in the style. With segments, the left segments are drawn in order and the text follows them, and the right segments are drawn at the right edge.

## Layout

The widget is one row: `measure` returns the available width and one row, and an empty area draws nothing. Text and segments are clipped at the area's edge, and a clipped area at the `u16` edge stays inside the row.

## Input and state

`StatusBar` takes no events and keeps no state. The application passes the text and segments each frame.

## Named control and agent

`StatusBar` has no accessibility role and no agent action. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Basic rendering | The text is drawn on the row. | `lunatui-widgets/tests/chrome.rs::tabs_and_status_render` |
| Segments | Fill the row and pin the right segments to the edge. | `lunatui-widgets/tests/chrome.rs::status_bar_segments_fill_the_row_and_pin_right_segments_to_the_edge` |
| Shorter text | Clears the rest of its row. | `lunatui-widgets/tests/chrome.rs::status_bar_text_clears_the_rest_of_its_row` |
| Area at the `u16` edge | Clipped. | `lunatui-widgets/tests/chrome.rs::status_bar_clips_an_area_at_the_u16_edge` |
| Agent reads the bar | No role or action exists for it. | `no test yet` |

## Related

- [`toast.md`](toast.md): messages that come and go.
- [`key-hint-bar.md`](key-hint-bar.md): the keys available now.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/chrome.rs::status_bar_segments_fill_the_row_and_pin_right_segments_to_the_edge`
- `lunatui-widgets/tests/chrome.rs::status_bar_text_clears_the_rest_of_its_row`
