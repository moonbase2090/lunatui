# Tooltip

A short text hint that appears beside an anchor after the pointer rests there.

## Facts

| Row | Content |
| --- | --- |
| Type | `lunatui_widgets::Tooltip`, `lunatui_widgets::TooltipState`, `lunatui_widgets::AnchorSide` |
| Crate | `lunatui-widgets` |
| Feature | `tooltip` |
| Source | `lunatui-widgets/src/tooltip.rs`, `lunatui-widgets/src/anchor.rs` |
| Role | none |
| Agent actions | none |
| State | `TooltipState` |
| Checked at | 0.1.46 |

## When to use

Use a Tooltip to explain an icon or unfamiliar control on hover. For a panel that holds interactive widgets, use [Popover](popover.md).

## Quick start

Keep a `TooltipState` between frames. Supply the current pointer hit, elapsed time and whether the user pressed Escape.

```rust,ignore
use lunatui_widgets::{Tooltip, Widget};

// On pointer movement, pass elapsed time from the same clock used for drawing.
state.hover(over_anchor, now);
if escape_pressed {
    state.dismiss();
}

// In the draw step, including the frame scheduled for state.shows_at():
if state.is_shown(now) {
    Tooltip::new("Open the selected file", anchor).render(screen, &mut cx);
}
```

## Construction

| Method | Default | Effect |
| --- | --- | --- |
| `new` | Below the anchor | Build a hint from text and its anchor rectangle. |
| `side` | `AnchorSide::Below` | Set the preferred side. |
| `max_width` | 40 cells | Set the maximum including padding, with a minimum setting of three cells. |
| `style` | Theme colors | Override the fill and text style. |

## Appearance and states

The bubble has one blank cell on either side of its text. It draws `text.primary` on `surface.1` with no border. The app decides whether to draw it from the hover state.

## Layout

`measure` gives the wrapped text size including padding. Text wraps at spaces, breaks long words and starts a row at a newline. `anchor` gives the supplied rectangle. `area` tries the preferred side, its opposite and then the remaining sides. The bubble slides along the chosen side to stay inside the screen. An empty string, too little room for padding and text, or no side that fits yields no bubble.

## Input and state

Keep one `TooltipState` for the anchor. `new` uses a 500 ms delay, and `with_delay` accepts a duration. Call `hover` with whether the pointer is over the anchor and monotonic elapsed time. `shows_at` gives the deadline for a redraw. `is_shown` tests it even if the pointer has stayed still. Call `dismiss` on Escape or a click. Leaving the anchor clears both the timer and dismissal.

## Named control and agent

A tooltip has no named role or action. Hovering it cannot queue a request. Give the anchor an accessible name that makes its action understandable without waiting for the hint.

## Limits and edge cases

| Case | What happens | Test |
| --- | --- | --- |
| Zero delay | The hint can appear on the first hover frame. | `lunatui-widgets/tests/tooltip.rs::a_zero_delay_shows_at_once` |
| Escape or click while hovering | After `dismiss`, the hint stays hidden until the pointer leaves and returns. | `lunatui-widgets/tests/tooltip.rs::a_dismissed_tooltip_stays_hidden_until_the_pointer_comes_back` |
| No side has room | Nothing is drawn. | `lunatui-widgets/tests/tooltip.rs::is_not_drawn_when_no_side_has_room` |

## Related

- [Popover](popover.md)
- [Named controls](../named-controls.md)

## Verified by

- `lunatui-widgets/tests/tooltip.rs::opens_under_the_anchor_with_a_cell_of_padding_each_side`
- `lunatui-widgets/tests/tooltip.rs::wraps_at_spaces_and_is_as_wide_as_its_widest_row`
- `lunatui-widgets/tests/tooltip.rs::shows_after_the_pointer_rests_on_the_anchor_for_the_delay`
- `lunatui-widgets/tests/tooltip.rs::never_covers_its_anchor_and_stays_inside_the_area`
- `lunatui-widgets/tests/tooltip.rs::a_zero_delay_shows_at_once`
- `lunatui-widgets/tests/tooltip.rs::a_dismissed_tooltip_stays_hidden_until_the_pointer_comes_back`
- `lunatui-widgets/tests/tooltip.rs::is_not_drawn_when_no_side_has_room`
