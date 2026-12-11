# Popup

A bordered panel that can dim the screen and remember where the user dragged it.

## Facts

| Row | Content |
| --- | --- |
| Type | `lunatui_widgets::Popup`, `lunatui_widgets::PopupState`, `lunatui_widgets::Placement` |
| Crate | `lunatui-widgets` |
| Feature | `popup` |
| Source | `lunatui-widgets/src/popup.rs` |
| Role | none |
| Agent actions | none |
| State | `PopupState` |
| Checked at | 0.1.46 |

## When to use

Use a Popup for a movable inspector or an explicitly positioned panel. For a panel that opens beside its anchor and closes on an outside press, use [Popover](popover.md). For a modal question, use [Dialog](dialog.md).

## Quick start

Keep a `PopupState` between frames. Route a cell-coordinate mouse event to it and draw the inspector at the resulting position.

```rust,ignore
use lunatui_term::{MouseButton, MouseKind};
use lunatui_core::Size;
use lunatui_widgets::{Paragraph, Popup, Widget};

// Route pointer events against the panel recorded on the previous frame.
match mouse.kind {
    MouseKind::Down(MouseButton::Left) => { state.press(mouse.column, mouse.row); }
    MouseKind::Drag(MouseButton::Left) => state.drag(mouse.column, mouse.row),
    MouseKind::Up(MouseButton::Left) => state.release(),
    _ => {}
}

// Each frame, record the clamped panel for the next press.
let panel = Popup::new(Paragraph::new("3 files selected"))
    .title("Selection")
    .size(Size::new(20, 1))
    .position(&state);
panel.sync(screen, &mut state);
panel.render(screen, &mut cx);
```

## Construction

| Method | Default | Effect |
| --- | --- | --- |
| `new` | Centered | Build a popup around a child widget. |
| `title` | None | Write a title on the top border. |
| `size` | Child measurement | Set the content width and height inside the border. |
| `state` | `Normal` | Set the border and title interaction colors. |
| `control` | none | Register the drawn panel by id, layer and depth for movement and reset requests. |
| `border_type` | Rounded | Choose border glyphs. |
| `style` | Theme panel style | Set the panel foreground and background. |
| `border_style` | State color | Override the border style. |
| `title_style` | State color and attributes | Override the title style. |
| `placement` | `Placement::Center` | Use the center, an absolute `At` position or a rectangle to open `Above`, `Below`, `Left` or `Right` of. |
| `position` | No moved position | Read a moved position from `PopupState`. It takes precedence over placement. |
| `backdrop` | 0.5 | Fade foreground and background toward `surface.0`. Zero leaves the screen outside the panel untouched. |

## Appearance and states

The panel clears its cells with `text.primary` on `surface.1`. Content inherits missing foreground and background colors from the panel. The border and bold title use `accent`, switch to `focus.ring` when focused and dim when disabled. Other states use the accent treatment. The application sets `WidgetState` and can override each style.

## Layout

`measure` returns the available size. `area` computes the panel from the child’s requested size plus a one-cell border, clamped to the drawing area. Centering leaves an odd spare cell on the right or bottom. Anchored placements can flip to the opposite side. Final clamping keeps even a moved panel within the screen.

## Input and state

`PopupState::new` starts without a recorded area. Call `position` and `sync` each frame. `press` starts a drag anywhere inside the recorded panel, `drag` keeps the grabbed cell under the pointer, and `release` ends the drag. `is_dragging` reports the grab. For keyboard movement use `move_by` after the first sync, or `move_to` for absolute coordinates. `moved_to` reports the requested corner, and `area` on the state reports the recorded rectangle. `reset` drops the moved position and grab so placement applies on the next frame. The app controls visibility and event routing.

## Named control and agent

Call `Popup::control(id, layer, z)` to register the panel at its drawn rectangle. Its title supplies the name. Apply `MoveBy { columns, rows }` and `Reset` requests to `PopupState` with `request.apply`. The next render uses the same placement and bounds as a pointer drag. Use named buttons for application-owned opening and closing.

## Limits and edge cases

| Case | What happens | Test |
| --- | --- | --- |
| No previous frame | A press has no recorded area to grab. | `no test yet` |
| Panel larger than the screen | The frame fills the drawing area. | `lunatui-widgets/tests/popup.rs::a_popup_larger_than_the_area_fills_it` |
| Border uses all available cells | The child skips drawing. | `lunatui-widgets/tests/popup.rs::content_is_not_drawn_when_the_border_leaves_no_room` |
| Agent moves and resets the panel | Hit testing follows the drawn bounds. Reset returns to the original placement. | `lunatui-widgets/tests/agent_floating_feedback.rs::a_named_popup_moves_and_resets_with_the_same_bounds_as_a_pointer_drag` |

## Related

- [Popover](popover.md)
- [Overlay](overlay.md)
- [Named controls](../named-controls.md)

## Verified by

- `lunatui-widgets/tests/popup.rs::dragging_moves_the_popup_and_reset_brings_it_back`
- `lunatui-widgets/tests/popup.rs::theme_colors_follow_the_widget_state`
- `lunatui-widgets/tests/popup.rs::explicit_styles_win`
- `lunatui-widgets/tests/popup.rs::below_flips_above_when_there_is_no_room_below`
- `lunatui-widgets/tests/popup.rs::the_backdrop_fades_what_is_behind_toward_the_surface`
- `lunatui-widgets/tests/popup.rs::a_popup_larger_than_the_area_fills_it`
- `lunatui-widgets/tests/popup.rs::content_is_not_drawn_when_the_border_leaves_no_room`
