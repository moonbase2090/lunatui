# Popover

A non-modal panel that opens beside an anchor and gives focus back to its opener on dismissal.

## Facts

| Row | Content |
| --- | --- |
| Type | `lunatui_widgets::Popover`, `lunatui_widgets::PopoverState`, `lunatui_widgets::AnchorSide` |
| Crate | `lunatui-widgets` |
| Feature | `popover` |
| Source | `lunatui-widgets/src/popover.rs`, `lunatui-widgets/src/anchor.rs` |
| Role | none |
| Agent actions | none |
| State | `PopoverState` |
| Checked at | 0.1.46 |

## When to use

Use a Popover for options or controls that belong to a button. Use a [Tooltip](tooltip.md) for a passive hint and a [Popup](popup.md) for a panel the user can drag.

## Quick start

Keep a `PopoverState` between frames. The anchor is the opener’s screen rectangle and `opener` is its hit id.

```rust,ignore
use lunatui_core::Size;
use lunatui_widgets::{Paragraph, Popover, Widget};

// On activation of the anchor:
state.toggle(&mut layers, &mut focus, anchor, Some(opener));

// Each frame:
if state.is_open() {
    let menu = Popover::new(Paragraph::new("Fit to width"), anchor)
        .title("Zoom")
        .size(Size::new(16, 1));
    state.place(&mut layers, menu.area(screen));
    menu.render(screen, &mut cx);
}
```

## Construction

| Method | Default | Effect |
| --- | --- | --- |
| `new` | Below the anchor | Build a panel for a child widget and anchor rectangle. |
| `side` | `AnchorSide::Below` | Try the requested side first. |
| `title` | None | Write a title on the top border. |
| `size` | Child measurement | Set the content width and height inside the border. |
| `state` | `Normal` | Set the border and title interaction colors. |
| `control` | none | Register the panel by id, its open layer and depth for dismissal requests. |
| `border_type` | Rounded | Choose border glyphs. |
| `style` | Theme panel style | Set the panel foreground and background. |
| `border_style` | State color | Override the border style. |
| `title_style` | State color and attributes | Override the title style. |

## Appearance and states

The panel clears its cells with `text.primary` on `surface.1`. Content inherits missing foreground and background colors from the panel. The border and bold title use `accent`, switch to `focus.ring` when focused and dim when disabled. Other states use the accent treatment. The application sets `WidgetState` and can override each style. The rest of the screen keeps its colors.

## Layout

`measure` returns the available size. `anchor` returns the supplied rectangle. `area` tries the preferred side, its opposite, then the other two. It slides the panel along that side to stay on screen without covering the anchor. It returns `None` if the panel cannot fit or lacks a cell inside its border.

## Input and state

`PopoverState::new` starts closed. `open` pushes a non-modal layer with an anchor and optional opener id. `is_open` and `layer` report its state. Call `place` every drawn frame with the current `area`. The anchor can `toggle` it, or the app can `close` it directly. Route events through the layer stack and pass its receipt to `sync`. Escape and an outside press dismiss the panel and restore focus to its opener. The outside press can still reach the underlying control. For a policy or explicit event source, `toggle_with` and `close_with` leave focus and the layer intact on veto.

## Named control and agent

Give the anchor a named button and route its activation to `PopoverState::toggle_with`. Call `Popover::control(id, layer, z)` with the open layer to expose the panel by title. Pass `Dismiss` and the request's context to `PopoverState::act`. A successful dismissal gives focus back to the anchor, and a guard can refuse it. Register interactive children with their own roles on the open layer.

## Limits and edge cases

| Case | What happens | Test |
| --- | --- | --- |
| No cell inside the border | The panel has no area and draws nothing. | `lunatui-widgets/tests/popover.rs::needs_a_cell_inside_its_border` |
| No side fits | The popover stays hidden for this frame. | `lunatui-widgets/tests/popover.rs::is_not_drawn_when_no_side_has_room` |
| Press outside | The panel closes and the press can still reach its target. | `lunatui-widgets/tests/popover.rs::a_press_inside_keeps_it_open_and_one_outside_closes_it_and_still_lands` |
| Agent dismisses the panel | The layer closes with agent provenance and focus returns to the opener. A veto leaves both unchanged. | `lunatui-widgets/tests/agent_floating_feedback.rs::a_named_popover_dismisses_its_own_layer_and_restores_anchor_focus` |

## Related

- [Tooltip](tooltip.md)
- [Popup](popup.md)
- [Named controls](../named-controls.md)

## Verified by

- `lunatui-widgets/tests/popover.rs::esc_closes_it_and_gives_focus_back_to_the_anchor`
- `lunatui-widgets/tests/popover.rs::a_press_on_the_anchor_opens_it_and_a_second_closes_it`
- `lunatui-widgets/tests/popover.rs::never_covers_its_anchor_and_stays_inside_the_area`
- `lunatui-widgets/tests/popover.rs::takes_its_colors_from_theme_tokens_and_its_state`
- `lunatui-widgets/tests/popover.rs::needs_a_cell_inside_its_border`
- `lunatui-widgets/tests/popover.rs::is_not_drawn_when_no_side_has_room`
- `lunatui-widgets/tests/popover.rs::a_press_inside_keeps_it_open_and_one_outside_closes_it_and_still_lands`
