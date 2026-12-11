# Dialog

A modal alert, confirmation or single-line prompt with a shared state for focus and answers.

## Facts

| Row | Content |
| --- | --- |
| Type | `lunatui_widgets::Dialog`, `lunatui_widgets::DialogState`, `lunatui_widgets::DialogKind`, `lunatui_widgets::DialogFocus`, `lunatui_widgets::DialogClosed`, `lunatui_widgets::DialogOutcome`, `lunatui_widgets::DialogControl`, `lunatui_widgets::DialogAct` |
| Crate | `lunatui-widgets` |
| Feature | `dialog` |
| Source | `lunatui-widgets/src/dialog.rs` |
| Role | `Dialog` for the panel; `TextInput` for the prompt field and `Button` for each button |
| Agent actions | `dismiss` on the panel; `focus`, `set_value` on the field; `focus`, `activate` on a button |
| State | `DialogState` |
| Checked at | 0.1.51 |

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
| `controls` | None | Register the panel, field and buttons as named controls. |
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

Pass `ItemControls::new(first_id)` to `Dialog::controls`, with the dialog's layer from `DialogState::layer`, and an open dialog registers these named controls. The id of each is `first_id` plus `DialogControl::index`. A dialog uses the four ids `first_id` to `first_id + 3` (panel 0, field 1, cancel 2, confirm 3), whether or not every control is present. Give each dialog and each other registered widget a `first_id` whose range does not overlap another's, so an agent's request reaches one control.

| Control | Role | Name | Value | Actions |
| --- | --- | --- | --- | --- |
| `DialogControl::Panel` | `Dialog` | the title | the kind: `alert`, `confirm` or `prompt` | `dismiss` |
| `DialogControl::Field` (prompt only) | `TextInput` | the title | the text | `focus`, `set_value` |
| `DialogControl::Cancel` (confirm and prompt) | `Button` | its label | none | `focus`, `activate` |
| `DialogControl::Confirm` | `Button` | its label | none | `focus`, `activate` |

A closed dialog registers nothing. Turn each request into a `DialogControl` with `from_index` and call `DialogState::act` with the layer stack, the focus manager and a `ChangeContext` for the agent. `focus` moves focus to a button or prompt field as Tab does. `activate` on a button answers it as a click does, and `dismiss` on the panel cancels as Escape does; both close the layer and give focus back to the opener. `set_value` on the field focuses it and returns `DialogAct::Text`, because the application owns the prompt text. Read the focus from `DialogState::focused_control`, whose id is the focused id for `Agent::snapshot`. `DialogControl::from_focus` gives the control that holds a `DialogFocus`. A policy that refuses the change leaves the dialog, its focus and its layer as they were.

A destructive confirm button is marked destructive, so by default the agent holds an `activate` on it until the application confirms it. Apply the dialog's action only when the answer is `DialogOutcome::Confirmed`, which is the only outcome Confirm, Enter and a confirmed agent request produce. Cancel and `dismiss` are never held. An alert has no Cancel control and no Field, and an action a control does not take is refused or ignored.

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
- `lunatui-widgets/tests/agent_dialog.rs::an_open_confirm_registers_its_panel_and_buttons_with_names_roles_and_actions`
- `lunatui-widgets/tests/agent_dialog.rs::an_alert_has_a_panel_and_one_button_and_a_prompt_adds_its_field`
- `lunatui-widgets/tests/agent_dialog.rs::confirm_cancel_and_dismiss_reach_the_same_state_by_pointer_keys_and_agent`
- `lunatui-widgets/tests/agent_dialog.rs::focus_moves_by_tab_pointer_and_agent_to_the_same_button`
- `lunatui-widgets/tests/agent_dialog.rs::an_agent_sets_the_prompt_text_and_enter_in_the_field_confirms`
- `lunatui-widgets/tests/agent_dialog.rs::a_destructive_confirm_waits_for_the_app_and_only_a_confirmed_request_acts`
- `lunatui-widgets/tests/agent_dialog.rs::a_policy_veto_leaves_the_dialog_open_with_its_focus_and_layer`
- `lunatui-widgets/tests/agent_dialog.rs::actions_a_control_does_not_take_are_refused_or_ignored`
