# Dialog

A modal alert, confirmation or single-line prompt with a shared state for focus and answers.

## Facts

| Row | Content |
| --- | --- |
| Type | `lunatui_widgets::Dialog`, `lunatui_widgets::DialogState`, `lunatui_widgets::DialogKind`, `lunatui_widgets::DialogFocus`, `lunatui_widgets::DialogClosed`, `lunatui_widgets::DialogOutcome` |
| Crate | `lunatui-widgets` |
| Feature | `dialog` |
| Source | `lunatui-widgets/src/dialog.rs` |
| Role | none |
| Agent actions | none |
| State | `DialogState` |
| Checked at | 0.1.46 |

## When to use

Use this canonical Dialog for new alerts, confirmations and prompts. It owns the renderer and state used by both families. Applications using the design-system crate can keep its [compatibility wrapper](ui-dialog.md). For a destructive confirmation with ready-made labels, see [AlertDialog](alert-dialog.md).

## Quick start

Keep a `DialogState`, a layer stack and a focus manager in the application. Here `opener` is the id of the control that opened the editor’s leave prompt.

```rust,ignore
use lunatui_widgets::{Dialog, Widget};

let dialog = Dialog::confirm("Leave editor?", "Unsaved edits will be lost.");
// When the user asks to leave:
state.open(dialog.kind(), &mut layers, Some(opener));

// In the draw step:
if state.is_open() {
    let panel = dialog.state(&state);
    state.place(&mut layers, panel.area(screen));
    panel.render(screen, &mut cx);
}

// On Enter routed to this dialog:
let answer = state.activate(&mut layers, &mut focus).into_value();
let outcome = answer.map(|closed| closed.outcome());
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
| `backdrop` | 0.55 | Fade the screen toward `surface.0` by a fraction from zero to one. |

## Appearance and states

The raised panel uses `surface.1` and `text.primary`. The focused button uses a bold label on `focus.ring`, or on `fail` for a destructive confirmation. An unfocused destructive label stays `fail`. An empty prompt shows the dimmed placeholder. The focused prompt draws a caret and scrolls the text to keep it in view.

## Layout

The widget measures to the available size. `area` gives the centered panel within it. The message wraps to the inner width and determines panel height. Buttons sit below the message, or below the prompt field, with Confirm last on the right. When a row falls below the inner area it disappears from both drawing and `control_at`.

## Input and state

Keep a `DialogState` between frames. `new` starts closed. On `open`, supply the `DialogKind`, the layer stack and an optional opener id to restore on close. `is_open`, `kind`, `layer` and `focus` report the current state. Open a prompt with focus on Input, a confirmation or alert with focus on Confirm.

Map Tab and Shift+Tab to `next` and `previous`. They wrap within the dialog. `set_focus` accepts only controls present in its kind. Enter calls `activate`. A pointer press calls `click` with the result of `control_at`. A field press focuses Input. Cancel returns `Cancelled`, while Confirm and Enter in the field return `Confirmed`. Read `outcome` on the returned `DialogClosed`. The application edits the prompt text and caret.

Pass each event through the layer stack first. After the stack handles Escape, `sync` reports the cancellation. The modal layer consumes outside presses. Call `place` with the drawn panel each frame. Use `activate_with` or `click_with` to supply a change source and a policy that can veto the action before focus or the stack changes.

## Named control and agent

The dialog and its painted controls register no named controls. The title and button labels alone give an agent no target. To expose a decision, register an application-owned named button while the dialog is open. Drain its activation request, map its id to `DialogFocus::Cancel` or `DialogFocus::Confirm`, and call `click_with` with agent provenance. Apply the decision only after an accepted close.

## Limits and edge cases

| Case | What happens | Test |
| --- | --- | --- |
| Outside press | The dialog stays open and the screen beneath receives no press. | `lunatui-widgets/tests/dialog.rs::a_press_outside_leaves_the_dialog_open_and_never_reaches_the_screen` |
| Short panel | Rows below the interior disappear. | `lunatui-widgets/tests/dialog.rs::rows_that_reach_the_bottom_border_are_not_drawn` |
| Caret inside a multibyte character | The field displays the caret at its start. | `lunatui-widgets/tests/dialog.rs::caret_inside_a_character_moves_to_its_start` |

## Related

- [Dialog in the design system](ui-dialog.md)
- [AlertDialog](alert-dialog.md)
- [Popup](popup.md)
- [Named controls](../named-controls.md)

## Verified by

- `lunatui-widgets/tests/dialog.rs::confirm_wraps_the_message_and_right_aligns_its_buttons`
- `lunatui-widgets/tests/dialog.rs::focused_and_destructive_buttons_take_their_tokens`
- `lunatui-widgets/tests/dialog.rs::answering_reports_the_outcome_once`
- `lunatui-widgets/tests/dialog.rs::esc_cancels_through_the_layer_stack_and_focus_returns_to_the_opener`
- `lunatui-widgets/tests/dialog.rs::tab_cycles_inside_the_dialog_in_both_directions`
- `lunatui-widgets/tests/dialog.rs::a_press_outside_leaves_the_dialog_open_and_never_reaches_the_screen`
- `lunatui-widgets/tests/dialog.rs::rows_that_reach_the_bottom_border_are_not_drawn`
- `lunatui-widgets/tests/dialog.rs::caret_inside_a_character_moves_to_its_start`
