# Button and Toggle (design system)

A one-row clickable label in five variants and three sizes, and a toggle that stays pressed, both coloured from the design-system tokens.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_button::Button`, `lunatui_button::Variant`, `lunatui_button::ButtonSize`, `lunatui_button::Toggle` |
| Crate | `lunatui-button` |
| Feature | always on |
| Source | `lunatui-button/src/lib.rs` |
| Role | `AccessibilityRole::Button` for `Button`, `AccessibilityRole::Checkbox` for `Toggle` |
| Agent actions | `focus`, `activate` for `Button`; `focus`, `toggle` for `Toggle` |
| State | `ButtonState` (re-exported from `lunatui-widgets`) |
| Checked at | 0.1.50 |

## When to use

Use this crate for the design-system look: five variants, three sizes, and fills that follow the surface the button sits on. Use [`button.md`](button.md) (`lunatui_widgets::Button`) when you want the theme-token look with three variants and no `lunatui-ui-tokens` dependency. The types differ, so pick one per application.

Use `Toggle` for an on/off control that reads as a pressed button. For a labelled box that reads as a checkbox, use the choice crate's `Checkbox`.

## Quick start

```rust,ignore
use lunatui_button::{Button, ButtonSize, ButtonState, Variant};
use lunatui_core::Rect;
use lunatui_widgets::Widget;

let area = Rect::new(2, 1, 12, 1);
let button = Button::new("Deploy")
    .variant(Variant::Default)
    .size(ButtonSize::Medium)
    .state(state.widget_state());
button.render(area, &mut cx);

// In the event step, with the cells a click should reach:
let hit = button.hit_area(area);
if state.pointer_up(column, row, hit) {
    deploy();
}
```

`state` is a `ButtonState` kept between frames, the same type [`button.md`](button.md) describes. Press it with `pointer_down` or `press` first.

## Construction

`Button`:

| Method | Default | Effect |
|---|---|---|
| `new` | `Default` variant, `Medium` size, `Normal` state, on the page background | A button showing `label`. |
| `variant` | `Variant::Default` | How it stands out. See Appearance. |
| `size` | `ButtonSize::Medium` | Blank cells on each side of the label: one, two or four. |
| `state` | `WidgetState::Normal` | The interaction state it paints itself for. |
| `pressed` | `false` | Draws it held down, as while `ButtonState::is_pressed`. |
| `on` | `Role::Background` | The surface it sits on. Outline and ghost fill with it; a secondary button turns darker than a card. |
| `hit_area` | | Returns the cells a click should reach, or an empty rectangle when disabled. |

`Toggle`:

| Method | Default | Effect |
|---|---|---|
| `new` | `Medium` size, `Normal` state, on the page background | A toggle showing `label`, pressed when `on` is true. |
| `size` | `ButtonSize::Medium` | As for `Button`. |
| `state` | `WidgetState::Normal` | The interaction state. |
| `on` | `Role::Background` | The surface it sits on. |
| `is_on` | | Whether the toggle is on. |
| `hit_area` | | As for `Button`. |

## Appearance and states

| Variant | At rest |
|---|---|
| `Default` | Filled with the primary tone. |
| `Secondary` | A quiet raised fill: the card surface on the page, the page background on a card. |
| `Outline` | Square brackets in the border color around the label, on the surface. |
| `Ghost` | Plain text that only fills when focused or pressed. |
| `Destructive` | Filled with the danger tone. |

States override the rest look: a focused button fills with the ring color in bold; a pressed one sinks to the page background in bold; hover, invalid and open have their own colors; disabled is muted and dimmed with no variant fill, on the surface it sits on. When a state would look the same as the rest look, the label is underlined so the state is still visible. A `Toggle` is filled with the primary tone when on and drawn on the card surface when off.

The theme's look (see [Theme file format](../theme-format.md)) changes `Button`. With no look tables, which is the `classic` preset and every older theme file, it draws as described above. `Toggle` does not read the look yet.

| Theme setting | Effect on `Button` |
|---|---|
| `controls.button` | The `Default` variant only. `solid`: as above. `soft`: accent text, bold, on the card surface. `outline`: accent text, bold, on the surface, with brackets. `ghost`: accent text, bold, on the surface. |
| `shape.caps` on a filled button | `round`: powerline caps U+E0B6 and U+E0B4 in the fill color on the page (they need a font that has them). `half`: `▐` and `▌`. `ascii`: `(` and `)`. `square`: no caps. Ghost buttons get none. |
| `shape.caps` on an outline button | The brackets: `[` `]` for `square`, `(` `)` for `round` and `ascii`, `▕` `▏` for `half`. |
| `shape.glyphs = "ascii"` | `round` and `half` caps become `(` and `)`. |
| `focus.style` on a focused button | Replaces the ring fill above. `outline`: the caps, or `[` `]`, in the focus color. `thick`: the same, bold. `glow`: the fill tinted toward the focus color in truecolor, bold otherwise. `underline`: the label underlined and bold. `bracket`: `[` `]` in the focus color. `bar`: a `▌` (`\|` in ASCII) on the left edge. |
| `contrast = "high"` | A focused button without a `focus.style` is drawn `thick`. |

## Layout

The button fills the area it is given with the label centred and cut to fit. It measures as the label's display width plus the size's padding on each side, one row high, never more than the space available. A button in an area with no width draws nothing. `Outline` draws its brackets in the first and last column when the area is at least two wide.

## Input and state

The application keeps a `ButtonState` per button and uses it exactly as [`button.md`](button.md) describes: `press` and `release`, `pointer_down` and `pointer_up`, `on_event` for paint state. `Toggle` keeps no state of its own: the application owns the `bool`, flips it when a click happens and passes it to `Toggle::new`.

## Named control and agent

`Button` reports the role `Button`, its label as the name and its disabled state. An agent may `focus` or `activate` it. `activate` queues a request with source `Agent`; the application applies it as a click. A disabled button makes `act` return `ActError::Disabled`.

`Toggle` reports the role `Checkbox` with its on state as the checked value. Its role takes `toggle`, so an agent flips it with `Action::Toggle`, and the application applies the request to its `bool`: `Act` for `bool` does the flip.

Register either by wrapping it in a `NamedControl` or by using it as a `Field` body with an attached `HitMap`. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| No look tables | The same cells as before theme files had a look, in truecolor, 256 and 16 colors. | `lunatui-button/tests/theme_look.rs::themes_without_look_tables_draw_as_before` |
| Caps on filled, outline and ghost buttons | Filled get caps, outline brackets take their shape, ghost has none; ASCII replaces round caps. | `lunatui-button/tests/theme_look.rs::caps_frame_filled_buttons_and_shape_outline_brackets` |
| Focus styles | Replace the classic ring fill on the focused button only. | `lunatui-button/tests/theme_look.rs::focus_styles_replace_the_classic_focus_fill` |
| Label wider than the area | Cut to the area's width. | `lunatui-button/tests/button.rs::label_is_centred_and_clipped` |
| Area with no width | Nothing is drawn. | `lunatui-button/tests/button.rs::label_is_centred_and_clipped` |
| Disabled | Dimmed, muted, no variant fill; `hit_area` is empty. | `lunatui-button/tests/button.rs::disabled_button_is_muted_without_its_variant_fill` |
| Focus or press on any variant | Visibly different from rest, including `Outline` and `Ghost`. | `lunatui-button/tests/button.rs::focus_stays_visible_for_every_variant_and_toggle` |
| `Outline` | Draws `[` and `]` at the area's edges. | `lunatui-button/tests/button.rs::outline_draws_brackets` |
| Secondary or ghost on a card | The fill follows the surface named with `on`. | `lunatui-button/tests/button.rs::on_card_secondary_insets_and_ghost_blends` |
| New `Variant` or `ButtonSize` value in a later release | Both are `non_exhaustive`; keep a wildcard arm when matching. | `no test yet` |
| Agent activates a disabled button | `ActError::Disabled`; no request is queued. | `lunatui-field/tests/agent.rs::a_disabled_button_stops_taking_requests_once_it_is_drawn_disabled` |
| Agent presses a button inside a form | The request has source `Agent` and the application's click handler runs once. | `lunatui-field/tests/agent.rs::an_agent_finds_and_changes_every_control_of_a_form_by_name` |
| Agent toggles a `Toggle` | `no test yet` | `no test yet` |

## Related

- [Theme file format](../theme-format.md)
- [`button.md`](button.md): the theme-token `Button` and the `ButtonState` this page uses.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-button/tests/theme_look.rs::every_button_style_caps_and_focus_style_matches_its_golden`
- `lunatui-button/tests/button.rs::sizes_set_the_padding`
- `lunatui-button/tests/button.rs::variants_use_token_fills`
- `lunatui-button/tests/button.rs::focus_and_press_change_the_fill`
- `lunatui-button/tests/button.rs::disabled_button_has_no_hit_area_and_dims`
- `lunatui-button/tests/button.rs::state_turns_a_press_into_a_click`
- `lunatui-button/tests/button.rs::toggle_fills_only_when_on`
