# Button

A one-row clickable label with three variants, drawn from theme tokens, plus the `ButtonState` that turns presses into clicks.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Button`, `lunatui_widgets::ButtonVariant`, `lunatui_widgets::ButtonState` |
| Crate | `lunatui-widgets` |
| Feature | `button` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/button.rs` |
| Role | `AccessibilityRole::Button` |
| Agent actions | `focus`, `activate` |
| State | `ButtonState` |
| Checked at | 0.1.47 |

## When to use

Use this `Button` when you want the theme-token look (surface, accent and fail colors) and three variants. Use [`ui-button.md`](ui-button.md) (`lunatui-button`) when you want the design-system look, with five variants, three sizes and surface-aware fills. The two are different types with different builders; pick one per application so the buttons match.

For a control that stays pressed, use `Toggle` (see [`ui-button.md`](ui-button.md)). For a choice among several, use a radio group or a select.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_term::{Event, KeyCode, KeyKind, MouseButton, MouseKind};
use lunatui_widgets::{Button, ButtonState, ButtonVariant, RenderCx, Widget};

let area = Rect::new(2, 1, 12, 1);
let hit = Button::new("Save").hit_area(area);

// In the event step: a click is a release that ends on the button.
let clicked = match &event {
    Event::Mouse(mouse) => match mouse.kind {
        MouseKind::Down(MouseButton::Left) => {
            state.pointer_down(mouse.column, mouse.row, hit);
            false
        }
        MouseKind::Up(MouseButton::Left) => state.pointer_up(mouse.column, mouse.row, hit),
        _ => false,
    },
    Event::Key(key) if matches!(key.code, KeyCode::Enter | KeyCode::Char(' ')) => {
        match key.kind {
            KeyKind::Press => {
                state.press();
                false
            }
            KeyKind::Release => state.release(),
            _ => false,
        }
    }
    _ => false,
};

// In the render step:
let button = Button::new("Save")
    .variant(ButtonVariant::Primary)
    .pressed(state.is_pressed());
button.render(area, &mut cx);
```

`state` is a `ButtonState` the application keeps between frames. A terminal that does not report key releases never calls `release`; see Limits.

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | `Normal` variant, `Normal` state, padding 2, no style override | A button showing `label`. |
| `variant` | `ButtonVariant::Normal` | `Normal` is a plain button on the raised surface, `Primary` is the main action filled with the accent color, `Destructive` labels an action that destroys work in the fail color. |
| `state` | `WidgetState::Normal` | The interaction state the button paints itself for. |
| `pressed` | `false` | Draws the button held down. Ignored when the state is `Disabled`. |
| `padding` | `2` cells | Blank cells on each side of the label when measured. |
| `style` | none | Draws the whole button in one `Style` and ignores the theme tokens. |
| `label` | | Returns the label text. |
| `hit_area` | | Returns the cells a click should reach for an area. |

## Appearance and states

Colors come from theme tokens. The state wins over the variant, in this order:

| State | Look |
|---|---|
| `Disabled` | `text.primary` dimmed on `surface.1`, whatever the variant. Never bold. |
| Pressed (`pressed(true)` or `WidgetState::Pressed`) | The variant's color as bold text on `surface.0`. |
| `Invalid` | `fail` text on `surface.1`. |
| `Open` | Bold `surface.0` text on an `accent` fill. |
| `Hover` | `focus.ring` text on `surface.1`. |
| `Focused` | Bold `surface.0` text on a `focus.ring` fill. A destructive button fills with `fail` instead. |
| `Normal` | `Normal`: `text.primary` on `surface.1`. `Primary`: bold `surface.0` on `accent`. `Destructive`: `fail` text on `surface.1`. |

The application sets `state`. `ButtonState::widget_state` and `ButtonState::on_event` give the pointer and keyboard part (`Hover`, `Pressed`, `Normal`); focus and disabled come from the application's focus manager and rules.

## Layout

The button fills the area it is given. The label is centred in the row at the middle of the area and cut to fit when the area is narrow. An area with no width or no height draws nothing. It measures as the label's display width plus the padding on each side, one row high, never more than the space available. `hit_area` is the drawn area, or an empty rectangle when the button is disabled or the area is empty.

## Input and state

The application keeps one `ButtonState` per button. Pass it the cells from `hit_area` so a disabled button is never pressed by the pointer.

| Method | Effect |
|---|---|
| `on_event` | Takes a decoded event and returns the paint state: a move over the hit area is `Hover`; the left button, Enter or Space is `Pressed`; a release returns to `Hover` or `Normal`; Escape drops a press. It does not report a click. |
| `widget_state` | The paint state now: `Pressed` over `Hover` over `Normal`. |
| `press` | Holds the button down (Enter or Space press). |
| `release` | Lets go and returns whether it was held, which is a click. |
| `cancel` | Lets go without a click, as Escape does. |
| `pointer_down` | Holds it down when the point is in the hit area. Returns whether it is. |
| `pointer_up` | Lets go and returns true only when it was held and the point is still in the hit area. A press dragged off the button and released does not click. |
| `is_pressed` | Whether the button is held down. |
| `new` | A button that is not held down. |

To handle a click, use `press`, `release`, `pointer_down` and `pointer_up`. To only paint hover and pressed, use `on_event`.

## Named control and agent

`Button` reports the role `Button`, its label as the control's name, and its disabled state. Register it by wrapping it in a `NamedControl` with an id, or by putting it in a `Field` as the body, with an attached `HitMap`. See [named controls](../named-controls.md).

An agent finds it by role and exact name and may `focus` it or `activate` it. `activate` queues a request with the button's id and source `Agent`. The application takes the request with `Agent::take` and does what a click does. The library does not call any application code, so the button has no `act` of its own.

A disabled button is a disabled control: `act` returns `ActError::Disabled` and queues nothing. Two buttons with the same name and role make `act` return `ActError::Ambiguous`.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Area too narrow for the label | The label is cut to the area's width. | `lunatui-widgets/tests/button.rs::cuts_the_label_to_a_narrow_area_and_skips_an_empty_one` |
| Area with no width or height | Nothing is drawn and `hit_area` is empty. | `lunatui-widgets/tests/button.rs::hit_area_is_the_drawn_area` |
| Disabled and pressed | Drawn dimmed, never bold; `hit_area` is empty. | `lunatui-widgets/tests/button.rs::a_disabled_button_is_dimmed_and_cannot_be_pressed_or_hit` |
| Press dragged off and released | No click; the press is dropped. | `lunatui-widgets/tests/button.rs::a_pointer_clicks_only_when_it_is_released_on_the_button` |
| `release` with no press | Returns false. | `lunatui-widgets/tests/button.rs::keyboard_press_and_release_click_once` |
| Escape while pressed | The press is dropped with no click. | `no test yet` |
| Terminal does not report key releases | `release` is never called by that path; use the pointer or have the app click on the press. | `no test yet` |
| Label with wide characters | Measured by display width, not by characters. | `lunatui-widgets/tests/button.rs::measures_the_label_with_padding_on_each_side` |
| Explicit `style` | Replaces every token color and attribute, in every state. | `lunatui-widgets/tests/button.rs::an_explicit_style_replaces_the_theme` |
| Agent activates a disabled button | `ActError::Disabled`; no request is queued. The test drives the `lunatui-button` type, which reports the same role and disabled state; none drives this type. | `no test yet` |

## Related

- [`ui-button.md`](ui-button.md): the design-system `Button` and `Toggle`.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/button.rs::centres_the_label_and_fills_the_area`
- `lunatui-widgets/tests/button.rs::draws_the_label_on_the_middle_row_of_a_tall_button`
- `lunatui-widgets/tests/button.rs::rest_colors_follow_the_variant`
- `lunatui-widgets/tests/button.rs::focus_fills_the_button_with_the_focus_ring_or_fail`
- `lunatui-widgets/tests/button.rs::a_pressed_button_sinks_to_the_base_surface`
- `lunatui-widgets/tests/button.rs::button_paints_the_token_for_hover_pressed_invalid_and_open`
- `lunatui-widgets/tests/button.rs::each_widget_state_maps_to_an_existing_token`
- `lunatui-widgets/tests/button.rs::pointer_and_key_events_set_hover_and_pressed`
