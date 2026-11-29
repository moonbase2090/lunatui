# Overlay

An Overlay tints the cells behind a child widget and draws the child in an absolute rectangle.

## Facts

| Row | Content |
| --- | --- |
| Type | `lunatui_widgets::Overlay` |
| Crate | `lunatui-widgets` |
| Feature | always on |
| Source | `lunatui-widgets/src/overlay.rs` |
| Role | none |
| Agent actions | none |
| State | none |
| Checked at | 0.1.46 |

## When to use

Use an Overlay when the application already knows the child’s bounds and owns open, close and focus behavior. Use [Popup](popup.md) for automatic sizing and a titled frame, or [Dialog](dialog.md) for a modal question.

## Quick start

Keep `open` in the application and draw the overlay after the rest of the screen.

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Block, Overlay, Widget};

// The application handles Escape and keeps the visibility flag.
if escape_pressed {
    open = false;
}
if open {
    let panel = Block::bordered().title("Preview");
    let bounds = Rect::new(screen.x.saturating_add(2), screen.y.saturating_add(1), 20, 5);
    Overlay::new(panel, bounds).render(screen, &mut cx);
}
```

## Construction

| Method | Default | Effect |
| --- | --- | --- |
| `new` | Black tint at 0.55 | Take the child and its absolute rectangle. |
| `backdrop` | 0.55, `Color::Rgb(0, 0, 0)` | Set tint and alpha. Alpha is clamped between zero and one. |

## Appearance and states

Draw the background first. The overlay blends the tint into each background color, preserving glyphs and foreground colors. It then draws the child. Default background colors resolve through the theme surface. The public `blend_rgb` helper returns the rounded red, green and blue components for a blend.

## Layout

The child receives the intersection of its absolute rectangle and the drawing area. The caller positions it, including any centering. An empty drawing area skips both passes. `measure` returns the available size, or zero by zero if either dimension is zero.

## Input and state

Overlay has no state type or event handler. Keep an application-owned flag for visibility. If the child should block interaction with the screen underneath, route input and focus through a modal layer while it is open.

## Named control and agent

Overlay registers no control and accepts no agent actions. Register the child’s actionable controls at their drawn locations with the appropriate layer, and have the application handle their requests.

## Limits and edge cases

| Case | What happens | Test |
| --- | --- | --- |
| Child rectangle misses the drawing area | Only the backdrop is drawn. | `no test yet` |
| Existing text behind the child | The backdrop preserves the glyphs as it blends the background. | `lunatui-widgets/tests/overlay.rs::backdrop_blend_snapshot` |
| Terminal default background | The theme surface supplies the base color. | `lunatui-widgets/tests/overlay.rs::default_background_blends_with_theme_surface` |

## Related

- [Popup](popup.md)
- [Dialog](dialog.md)
- [Named controls](../named-controls.md)

## Verified by

- `lunatui-widgets/tests/overlay.rs::blend_rgb_midpoint`
- `lunatui-widgets/tests/overlay.rs::overlay_renders_modal_block`
- `lunatui-widgets/tests/overlay.rs::backdrop_blend_snapshot`
- `lunatui-widgets/tests/overlay.rs::default_background_blends_with_theme_surface`
