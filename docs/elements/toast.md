# Toast and ToastStack

Short messages that appear over the screen and go away: a boxed toast in the corner of a pane, or a one-row status toast at the bottom right, kept in a `ToastStack` driven by a clock the application owns.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::ToastStack`, `lunatui_widgets::Toast`, `lunatui_widgets::ToastId`, `lunatui_widgets::ToastKind`, `lunatui_widgets::ToastScope`, `lunatui_widgets::ToastPlacement` |
| Crate | `lunatui-widgets` |
| Feature | `toast` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/toast.rs` |
| Role | none |
| Agent actions | none |
| State | `ToastStack`, kept by the application |
| Checked at | 0.1.51 |

## When to use

Use toasts for news the person should see but need not answer: a save finished, a connection dropped. For a record the person can look back at, push the same message into a [`notification-center.md`](notification-center.md) log. For something that needs an answer, use a dialog ([`dialog.md`](dialog.md)).

## Quick start

```rust,ignore
use std::time::Duration;

use lunatui_core::Rect;
use lunatui_widgets::{ToastKind, ToastScope, ToastStack};

let mut toasts = ToastStack::new();
let now = Duration::from_secs(10);
toasts.push(now, Some(Duration::from_secs(4)), ToastScope::Status, ToastKind::Success, "Saved");

// Every frame, with the same clock:
toasts.expire(now);
toasts.render(now, Rect::new(0, 0, 80, 24), |_pane| None, &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `ToastStack::new` | empty, shows up to four toasts per pane and four status toasts | A stack with no toasts. |
| `max_visible` | `4` | The most toasts shown at once per pane, and for the status row. Older ones wait their turn. |
| `push` | | Adds a toast at a time that lasts a given time to live, or until dismissed when it is `None`. Returns its `ToastId`. |
| `expire` | | Removes every toast whose time is up at a time and returns their ids, oldest first. |
| `dismiss` | | Removes one toast. Returns whether it was there. |
| `clear` | | Removes every toast. |
| `len` | | The number of toasts held, shown or waiting. |
| `is_empty` | | Whether the stack holds no toasts. |
| `get` | | The toast with an id. |
| `placements` | | Where each shown toast sits at a time, oldest first, as `ToastPlacement` values with an id, a rectangle and a layer depth. |
| `layer` | | The toasts' layer for the application's layer stack at a time, or `None` when no toast is shown. |
| `render` | | Draws the shown toasts at a time. |
| `render_named` | | Draws and registers the visible toasts. |
| `act` | | Dismisses a live toast by id. |
| `Toast::id` | | The toast's id. |
| `text` | | The message. |
| `kind` | | The kind. |
| `scope` | | Where it appears. |
| `expires` | | The clock time at which it goes away, or `None` for a toast that stays until dismissed. |

## Appearance and states

A toast's kind picks its color: `Info` uses the accent, `Success` the ok color, `Warning` the warn color and `Error` the fail color. A pane toast is a rounded box with that color as its border and the message in `text.primary`, on `surface.1`, inside a three-row box. A status toast is one row on `surface.1` with the message in the kind's color. A status toast draws over a pane toast.

## Layout

A pane toast sits in the bottom-right corner of the pane with its id; a status toast sits on the bottom rows of the whole area, right aligned, one row each. Within a scope the newest toast takes the corner and older ones stack above it, so only the newest `max_visible` that fit are shown. A toast that does not fit the pane is left out, a long message is clipped to the pane width, and a pane too narrow for a box shows nothing. A toast for a pane that is not on screen waits, and each pane keeps its own stack.

## Input and state

The stack takes no events and reads no system clock. Times are durations since any fixed start, such as `Clock::now`, passed to every call, so a test that advances a virtual clock sees exactly when each toast goes away. Call `expire` each frame to drop toasts whose time is up, and `dismiss` for a click. `placements` also skips toasts past their time, so a toast never draws late even if `expire` has not run. A zero time to live is gone at once. Ids keep counting after toasts go away.

## Named control and agent

Use `ToastStack::render_named` with `ItemControls` to register each visible message. Its name includes its stable `ToastId`, so two messages with the same text can be dismissed separately. Convert the request's hit id back to a toast id and pass `Dismiss` to `ToastStack::act` through `ActWith`, using the current time. The toast layer is non-modal and stays open until its last visible toast expires or is dismissed. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Pane scope | A pane toast is a rounded box in the pane corner. | `lunatui-widgets/tests/toast.rs::a_pane_toast_is_a_rounded_box_in_the_pane_corner` |
| Stacking | The newest toast takes the corner and older ones stack above. | `lunatui-widgets/tests/toast.rs::the_newest_toast_takes_the_corner_and_older_ones_stack_above` |
| Status scope | Newer toasts sit above older ones and status above panes. | `lunatui-widgets/tests/toast.rs::newer_toasts_sit_above_older_ones_and_status_above_panes` |
| Timing | A toast goes away exactly when its time is up. | `lunatui-widgets/tests/toast.rs::a_toast_goes_away_exactly_when_its_time_is_up` |
| Timing | Expiry is per toast and sticky toasts stay. | `lunatui-widgets/tests/toast.rs::expiry_is_per_toast_and_sticky_toasts_stay` |
| Timing | A zero ttl toast is gone at once. | `lunatui-widgets/tests/toast.rs::a_zero_ttl_toast_is_gone_at_once` |
| Timing | Expired toasts leave a gap that older ones fall into. | `lunatui-widgets/tests/toast.rs::expired_toasts_leave_a_gap_that_older_ones_fall_into` |
| Stacking | Only the newest toasts up to the limit are shown. | `lunatui-widgets/tests/toast.rs::only_the_newest_toasts_up_to_the_limit_are_shown` |
| Pane scope | Toasts that do not fit the pane are left out. | `lunatui-widgets/tests/toast.rs::toasts_that_do_not_fit_the_pane_are_left_out` |
| Pane scope | A long message is clipped to the pane width. | `lunatui-widgets/tests/toast.rs::a_long_message_is_clipped_to_the_pane_width` |
| Pane scope | A pane too narrow for a box shows nothing. | `lunatui-widgets/tests/toast.rs::a_pane_too_narrow_for_a_box_shows_nothing` |
| Pane scope | A toast for a pane that is not on screen waits. | `lunatui-widgets/tests/toast.rs::a_toast_for_a_pane_that_is_not_on_screen_waits` |
| Pane scope | Panes keep their own stacks. | `lunatui-widgets/tests/toast.rs::panes_keep_their_own_stacks` |
| Status scope | A status toast is one row on the bottom right. | `lunatui-widgets/tests/toast.rs::a_status_toast_is_one_row_on_the_bottom_right` |
| Status scope | Status toasts stack upward one row each. | `lunatui-widgets/tests/toast.rs::status_toasts_stack_upward_one_row_each` |
| Status scope | A status toast draws over a pane toast. | `lunatui-widgets/tests/toast.rs::a_status_toast_draws_over_a_pane_toast` |
| Appearance | Kinds pick their theme colors and the fill is the surface. | `lunatui-widgets/tests/toast.rs::kinds_pick_their_theme_colors_and_the_fill_is_the_surface` |
| Removal | Dismiss and clear remove toasts. | `lunatui-widgets/tests/toast.rs::dismiss_and_clear_remove_toasts` |
| Ids | Ids keep counting after toasts go away. | `lunatui-widgets/tests/toast.rs::ids_keep_counting_after_toasts_go_away` |
| Drawing | Drawing with nothing to show leaves the grid alone. | `lunatui-widgets/tests/toast.rs::drawing_with_nothing_to_show_leaves_the_grid_alone` |
| Agent dismisses a visible toast | The stable id targets one message. An expired request leaves the stack alone. | `lunatui-widgets/tests/agent_floating_feedback.rs::toast_actions_target_visible_stable_ids_and_ignore_an_expired_request` |
| The `layer` | A non-modal layer over the cells the shown toasts cover that Esc and outside presses leave alone. | `no test yet` |

## Related

- [`notification-center.md`](notification-center.md): a history of messages.
- [`dialog.md`](dialog.md): something that needs an answer.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/toast.rs::a_pane_toast_is_a_rounded_box_in_the_pane_corner`
- `lunatui-widgets/tests/toast.rs::a_toast_goes_away_exactly_when_its_time_is_up`
