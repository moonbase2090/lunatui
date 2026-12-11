# AlertDialog

A destructive confirmation with Cancel and Continue buttons.

## Facts

| Row | Content |
| --- | --- |
| Type | `lunatui_dialog::AlertDialog`, `lunatui_dialog::DialogState` |
| Crate | `lunatui-dialog` |
| Feature | always on |
| Source | `lunatui-dialog/src/lib.rs` (`AlertDialog`) |
| Role | `Dialog` for the panel; `Button` for Cancel and the action |
| Agent actions | `focus`, `dismiss` on the panel; `focus`, `activate` on a button |
| State | `DialogState` |
| Checked at | 0.1.51 |

## When to use

Use this panel to ask before discarding work or performing another destructive action. For a notice the user only needs to acknowledge, use `Dialog::alert` on the [Dialog](dialog.md) page.

## Quick start

Keep a `lunatui_dialog::DialogState` between frames. This example opens with Cancel focused and handles a click at the supplied screen coordinates.

```rust,ignore
use lunatui_dialog::{AlertDialog, DialogFocus, DialogKind, DialogOutcome};
use lunatui_widgets::Widget;

let panel = AlertDialog::new("Discard draft?", "Your edits will be lost.")
    .action("Discard");
state.open(DialogKind::Confirm, &mut layers, Some(opener));
state.set_focus(DialogFocus::Cancel);
let panel = panel.state(&state);
state.place(&mut layers, panel.area(screen));
panel.render(screen, &mut cx);

// On a button press, apply the change only for the affirmative answer.
let hit = panel.control_at(screen, column, row);
let discard = state.click(hit, &mut layers, &mut focus)
    .into_value().flatten()
    .is_some_and(|answer| answer.outcome() == DialogOutcome::Confirmed);
```

## Construction

| Method | Default | Effect |
| --- | --- | --- |
| `new` | Cancel and Continue | Build a confirmation for the supplied title and description. |
| `action` | Continue | Name the affirmative action. |
| `cancel` | Cancel | Name the cancellation action. |
| `destructive` | true | Use the `fail` color for the affirmative action. |
| `state` | Confirm focused | Paint the focus held by the supplied `DialogState`. |
| `width` | 52 columns | Set panel width including the border. |
| `controls` | None | Register the panel and both buttons as named controls. |
| `backdrop` | 0.55 | Set the fraction by which to fade the screen toward `surface.0`. |

## Appearance and states

The rounded panel wraps the description above two right-aligned buttons. The focused affirmative button has a bold label on `fail`. With `destructive(false)` it uses `focus.ring`. Cancel uses the ordinary focus ring when focused.

## Layout

The panel centers within the available rectangle. `area` returns its clamped bounds. `control_at` maps a screen coordinate to the button actually drawn there. A shortened label has only its visible button cells for hit testing.

## Input and state

Use the shared `DialogState` with `DialogKind::Confirm` so both buttons can receive focus. `open` initially focuses Confirm. To start on Cancel, call `set_focus` after opening as above. Each frame, draw while `is_open` and call `place`. Map Tab to `next`, Shift+Tab to `previous`, Enter to `activate` and a pointer press to `click`. Pass the layer stack’s Escape receipt to `sync`. See the [shared state](dialog.md) for outcomes, vetoes and focus restoration.

## Named control and agent

`AlertDialog::controls(ItemControls::new(first_id))` registers the open panel (role `Dialog`, named by the title, value `confirm`) and its two buttons (role `Button`, named by their labels), with ids from `DialogControl::index`. The action button is marked destructive while `destructive` is on, which is the default, so an agent's `activate` on it is held until the application confirms it. Only a confirmed outcome should perform the destructive action. `focus` on a button moves focus, `activate` on Cancel cancels, and `dismiss` on the panel cancels as Escape does. Apply each request with `DialogState::act`, as the [canonical Dialog](dialog.md#named-control-and-agent) describes.

## Limits and edge cases

| Case | What happens | Test |
| --- | --- | --- |
| Press on Cancel | Returns `Cancelled`, closes the layer and restores focus to its opener. | `lunatui-dialog/tests/dialog.rs::clicks_find_the_button_and_close_the_dialog` |
| Destructive color switched off | The focused action uses the ring color. | `lunatui-dialog/tests/dialog.rs::a_non_destructive_alert_dialog_uses_the_ring` |

## Related

- [Canonical Dialog and shared state](dialog.md)
- [Design-system Dialog](ui-dialog.md)
- [Named controls](../named-controls.md)

## Verified by

- `lunatui-dialog/tests/dialog.rs::an_alert_dialog_defaults_to_cancel_and_a_danger_action`
- `lunatui-dialog/tests/dialog.rs::clicks_find_the_button_and_close_the_dialog`
- `lunatui-dialog/tests/dialog.rs::a_non_destructive_alert_dialog_uses_the_ring`
- `lunatui-dialog/tests/dialog.rs::an_alert_dialog_holds_its_destructive_action_for_the_app`
