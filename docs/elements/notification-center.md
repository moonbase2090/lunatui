# NotificationCenter and NotificationLog

A list of past notifications, newest first, under a header that counts the unread ones, with a `NotificationLog` that keeps the history.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::NotificationCenter`, `lunatui_widgets::NotificationLog`, `lunatui_widgets::Notification`, `lunatui_widgets::NotificationId` |
| Crate | `lunatui-widgets` |
| Feature | `notification-center` (part of `all-widgets`, not a default feature; it enables `toast`) |
| Source | `lunatui-widgets/src/notification_center.rs` |
| Role | none |
| Agent actions | none |
| State | `NotificationLog`, kept by the application, and the selected position |
| Checked at | 0.1.51 |

## When to use

Use `NotificationCenter` to let the person look back at messages the toasts already showed. The application pushes one entry into the log next to each toast, so the message is still there after the toast goes away. For the messages that appear and vanish, use [`toast.md`](toast.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{NotificationCenter, NotificationLog, ToastKind, Widget};

let mut log = NotificationLog::new(50);
let id = log.push(ToastKind::Success, "Saved", "12:04");

NotificationCenter::new(&log)
    .selected(Some(0))
    .render(Rect::new(0, 0, 40, 10), &mut cx);

// On Enter or a click:
log.mark_read(id);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `NotificationCenter::new` | nothing selected, `Normal` state | A center listing a log. |
| `selected` | none | The highlighted row, counted from the newest. |
| `state` | `WidgetState::Normal` | Disabled dims everything. |
| `controls` | none | Register the history and its visible entries for agent requests. |
| `list_area` | | The cells of the entry rows in an area, below the header. |
| `row_at` | | The position of the row at a point, counted from the newest, if any. |
| `dismiss_at` | | The position of the row whose `×` is at a point, if any. |
| `NotificationLog::new` | | An empty log that keeps at most a number of entries (at least one). |
| `push` | | Adds an unread entry as the newest, dropping the oldest when the log is full. The stamp is a time label the application formats, such as `12:04`; empty for none. |
| `dismiss` | | Removes one entry. Returns whether it was there. |
| `clear` | | Removes every entry. |
| `mark_read` | | Marks one entry read. Returns whether it was there. |
| `mark_all_read` | | Marks every entry read. |
| `act` | | Scrolls the history or selects, marks read or dismisses an entry. |
| `unread` | | How many entries are unread. |
| `len` | | The number of entries held. |
| `is_empty` | | Whether the log holds no entries. |
| `get` | | The entry with an id. |
| `iter` | | The entries from newest to oldest, the order the center lists them. |
| `Notification::id` | | The entry's id. |
| `kind` | | What the entry is about, as a `ToastKind`. |
| `text` | | The message. |
| `stamp` | | The time label the application gave it; empty for none. |
| `read` | | Whether it has been marked read. |

## Appearance and states

The header is a bold bar on `surface.1` with the title `Notifications` and, on the right, the unread count in the accent color followed by `unread`, or `All read` dimmed. The count is dropped when it does not fit. Each row shows a mark (`●` while unread, `○` once read) in the kind's color, the time label dimmed, the message, and a dimmed `×` to dismiss it. Unread messages are bold and read ones dim. The selected row is `surface.0` text on an accent fill across its width, and that styling replaces the kind color of its mark, so the mark shows no kind color there. An empty log says `No notifications`. A disabled center dims the header and the text of every row, and the marks of rows that are not selected. The selected row's accent fill and its mark are not dimmed.

## Layout

The widget is a header row plus one row per entry; `measure` returns that. The list scrolls to keep the selected row in view, and a selection past the end highlights nothing. A long message or stamp is clipped before the `×`, and a row narrower than six columns has no `×`. A header-only area draws just the header and leaves the rows below alone, and an empty area draws nothing.

## Input and state

The application owns the log and the selected position and handles keys: moving the selection, marking read and dismissing. The log keeps the newest entries up to its capacity, numbers them in order, and holds at least one entry. `row_at` and `dismiss_at` map pointer cells to positions counted from the newest, which match `NotificationLog::iter`; map a position back to an `id` with `iter().nth(position)`.

## Named control and agent

Use `NotificationCenter::controls(list_id, rows)` to register the list and its visible entries. The snapshot gives each entry's message, stable id and read status. Pass `Scroll` on the list to `NotificationLog::act` with `None` for the row. For `Select`, `Activate` or `Dismiss`, recover the `NotificationId` from the request's hit id and pass it with the current selection. Activating an entry highlights it and marks it read. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Header | Entries are listed newest first under a header with the unread count. | `lunatui-widgets/tests/notification_center.rs::entries_are_listed_newest_first_under_a_header_with_the_unread_count` |
| Header | Read entries get an open mark and the header says so when all are read. | `lunatui-widgets/tests/notification_center.rs::read_entries_get_an_open_mark_and_the_header_says_so_when_all_are_read` |
| Appearance | The unread count prints every digit. | `lunatui-widgets/tests/notification_center.rs::the_unread_count_prints_every_digit` |
| Log | An empty log says so. | `lunatui-widgets/tests/notification_center.rs::an_empty_log_says_so` |
| Appearance | Entries without a stamp start the message after the mark. | `lunatui-widgets/tests/notification_center.rs::entries_without_a_stamp_start_the_message_after_the_mark` |
| Pointer | Long text and stamps are clipped before the dismiss mark. | `lunatui-widgets/tests/notification_center.rs::long_text_and_stamps_are_clipped_before_the_dismiss_mark` |
| Pointer | A narrow row has no dismiss mark. | `lunatui-widgets/tests/notification_center.rs::a_narrow_row_has_no_dismiss_mark` |
| Header | The header drops the count when it does not fit. | `lunatui-widgets/tests/notification_center.rs::the_header_drops_the_count_when_it_does_not_fit` |
| Appearance | The marks take the kind color and the text follows the read state. | `lunatui-widgets/tests/notification_center.rs::the_marks_take_the_kind_color_and_the_text_follows_the_read_state` |
| Header | The header is a bold bar with an accent count. | `lunatui-widgets/tests/notification_center.rs::the_header_is_a_bold_bar_with_an_accent_count` |
| Selection | The selected row is highlighted across its width. | `lunatui-widgets/tests/notification_center.rs::the_selected_row_is_highlighted_across_its_width` |
| Scrolling | The list scrolls to keep the selected row in view. | `lunatui-widgets/tests/notification_center.rs::the_list_scrolls_to_keep_the_selected_row_in_view` |
| Selection | A selection past the end highlights nothing. | `lunatui-widgets/tests/notification_center.rs::a_selection_past_the_end_highlights_nothing` |
| Pointer | Row at maps cells to positions and follows the scroll. | `lunatui-widgets/tests/notification_center.rs::row_at_maps_cells_to_positions_and_follows_the_scroll` |
| Pointer | Dismiss at finds only the cross. | `lunatui-widgets/tests/notification_center.rs::dismiss_at_finds_only_the_cross` |
| Layout | List area sits below the header. | `lunatui-widgets/tests/notification_center.rs::list_area_sits_below_the_header` |
| Layout | A header only area draws just the header. | `lunatui-widgets/tests/notification_center.rs::a_header_only_area_draws_just_the_header` |
| State | A disabled center dims everything. | `lunatui-widgets/tests/notification_center.rs::a_disabled_center_dims_everything` |
| Layout | An empty area draws nothing. | `lunatui-widgets/tests/notification_center.rs::an_empty_area_draws_nothing` |
| Layout | Measure is the header plus one row per entry. | `lunatui-widgets/tests/notification_center.rs::measure_is_the_header_plus_one_row_per_entry` |
| Log | The log keeps the newest entries and numbers them in order. | `lunatui-widgets/tests/notification_center.rs::the_log_keeps_the_newest_entries_and_numbers_them_in_order` |
| Log | A log holds at least one entry. | `lunatui-widgets/tests/notification_center.rs::a_log_holds_at_least_one_entry` |
| Pointer | Dismiss clear and read marks report what they found. | `lunatui-widgets/tests/notification_center.rs::dismiss_clear_and_read_marks_report_what_they_found` |
| Layout | A header only area leaves the rows below alone. | `lunatui-widgets/tests/notification_center.rs::a_header_only_area_leaves_the_rows_below_alone` |
| Disabled with a selected row | The selected row's accent fill and its mark are not dimmed; its text is. | `no test yet` |
| Agent scrolls, reads or dismisses an entry | Only visible rows are registered. Requests keep the same identity after the row moves. | `lunatui-widgets/tests/agent_floating_feedback.rs::notification_actions_scroll_mark_read_and_dismiss_without_reusing_row_ids` |

## Related

- [`toast.md`](toast.md): the messages that appear and go away.
- [`list.md`](list.md): a general list.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/notification_center.rs::entries_are_listed_newest_first_under_a_header_with_the_unread_count`
- `lunatui-widgets/tests/notification_center.rs::dismiss_clear_and_read_marks_report_what_they_found`
