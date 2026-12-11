# Dialog (design system)

The design-system Dialog wraps the core modal and uses the design system’s rounded border.

## Facts

| Row | Content |
| --- | --- |
| Type | `lunatui_dialog::Dialog`, `lunatui_dialog::DialogState`, `lunatui_dialog::DialogKind`, `lunatui_dialog::DialogFocus`, `lunatui_dialog::DialogClosed`, `lunatui_dialog::DialogOutcome` |
| Crate | `lunatui-dialog` |
| Feature | always on |
| Source | `lunatui-dialog/src/lib.rs` (`Dialog`) |
| Role | `Dialog` for the panel; `TextInput` for the prompt field and `Button` for each button |
| Agent actions | `focus`, `dismiss` on the panel; `focus`, `set_value` on the field; `focus`, `activate` on a button |
| State | `DialogState` |
| Checked at | 0.1.51 |

## When to use

Use this compatibility path in code that imports `lunatui_dialog::Dialog`. It forwards drawing, sizing and hit testing to the [canonical Dialog](dialog.md) and re-exports the same state and outcome types. Use [AlertDialog](alert-dialog.md) for a two-button destructive confirmation.

## Quick start

Keep a `lunatui_dialog::DialogState` between frames. This example opens a rename prompt and handles a pointer press at the supplied screen coordinates.

```rust,ignore
use lunatui_dialog::Dialog;
use lunatui_widgets::Widget;

let prompt = Dialog::prompt("Rename", "Enter the new name.", "draft", 5);
state.open(prompt.kind(), &mut layers, Some(opener));
let prompt = prompt.state(&state);
state.place(&mut layers, prompt.area(screen));
prompt.render(screen, &mut cx);

// On a press routed to the panel:
let target = prompt.control_at(screen, column, row);
let answer = state.click(target, &mut layers, &mut focus).into_value();
```

## Construction

| Method | Default | Effect |
| --- | --- | --- |
| `alert` | One button | Show a message with an OK button. |
| `confirm` | Two buttons | Ask a question with Cancel and OK. |
| `prompt` | One field and two buttons | Show the supplied text with the caret at a byte offset. |
| `placeholder` | Empty string | Show a hint in an empty prompt. |
| `confirm_label` | OK | Set the affirmative button text. |
| `cancel_label` | Cancel | Set the cancel button text. |
| `destructive` | false | Use the `fail` color for the affirmative button. |
| `width` | 52 columns | Set the panel width including its border. |
| `state` | First focus for the kind | Show the current `DialogState` focus when the dialog has that control. |
| `border_type` | Rounded | Set the border glyphs. |
| `controls` | None | Register the panel, field and buttons as named controls. |
| `backdrop` | 0.55 | Fade the screen toward `surface.0` by a fraction from zero to one. |

## Appearance and states

The raised panel uses `surface.1` and `text.primary`. The focused button uses a bold label on `focus.ring`, or on `fail` for a destructive confirmation. An unfocused destructive label stays `fail`. An empty prompt shows the dimmed placeholder. The focused prompt draws a caret and scrolls the text to keep it in view.

## Layout

The widget measures to the available size. `area` gives the centered panel within it. The message wraps to the inner width and determines panel height. Buttons sit below the message, or below the prompt field, with Confirm last on the right. When a row falls below the inner area it disappears from both drawing and `control_at`.

## Input and state

Keep the re-exported `DialogState` in the application and open it with the widget’s `kind`. Render while `is_open` and update the layer rectangle with `place` each frame. Route Tab and Shift+Tab to `next` and `previous`, Enter to `activate`, and pointer presses through `control_at` to `click`. Handle Escape with the layer stack and pass the receipt to `sync`. The [canonical Dialog](dialog.md) describes the full state API, including focus restoration and vetoes.

## Named control and agent

`Dialog::controls` forwards to the [canonical Dialog](dialog.md#named-control-and-agent), and the design-system crate re-exports `DialogControl` and `DialogAct` with `ItemControls`. The controls, their roles and names, `DialogState::act` and the destructive-confirm rule are the same. Only a `DialogOutcome::Confirmed` answer should perform the action.

## Limits and edge cases

| Case | What happens | Test |
| --- | --- | --- |
| Requested width exceeds the screen | The panel stays inside the available rectangle. | `lunatui-dialog/tests/dialog.rs::the_panel_stays_inside_a_small_area` |
| Empty prompt | The placeholder appears in the field. | `lunatui-dialog/tests/dialog.rs::a_prompt_shows_its_text_or_placeholder` |

## Related

- [Canonical Dialog and shared state](dialog.md)
- [AlertDialog](alert-dialog.md)
- [Named controls](../named-controls.md)

## Verified by

- `lunatui-dialog/tests/dialog.rs::the_panel_has_a_rounded_border_title_and_message`
- `lunatui-dialog/tests/dialog.rs::confirm_and_prompt_have_cancel_and_ok`
- `lunatui-dialog/tests/dialog.rs::state_moves_focus_between_the_buttons`
- `lunatui-dialog/tests/dialog.rs::the_panel_stays_inside_a_small_area`
- `lunatui-dialog/tests/dialog.rs::a_prompt_shows_its_text_or_placeholder`
- `lunatui-dialog/tests/dialog.rs::the_design_system_dialog_registers_the_same_named_controls`
