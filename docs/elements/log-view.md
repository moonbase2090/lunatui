# LogView

A scrolling list of log entries with a level-colored label, an optional target column and filters by level, target prefix and text, over a ring buffer the application fills.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::LogView`, `lunatui_widgets::LogBuffer`, `lunatui_widgets::LogEntry`, `lunatui_widgets::LogLevel` |
| Crate | `lunatui-widgets` |
| Feature | `log-view` (off by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/log_view.rs` |
| Role | `Log` for the viewport, `Checkbox` for a follow control and `TextInput` for a filter |
| Agent actions | `scroll` on the named log, `toggle` on follow, `set_value` on the filter |
| State | `LogBuffer` holds entries. `LogViewState` stores the query, follow setting and scroll distance. |
| Checked at | 0.1.51 |

## When to use

Use `LogView` for a live stream of messages with levels: an application log, a build output, a task feed. The buffer keeps a fixed number of recent entries. For text that is not made of entries, use `Paragraph` or [`code-view.md`](code-view.md). For a terminal session, use `PseudoTerminal`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{LogBuffer, LogEntry, LogLevel, LogView, Widget};

let mut buffer = LogBuffer::new(1000);
buffer.push(LogEntry::new(LogLevel::Info, "net", "connected").stamp("12:04:31"));

LogView::new(&buffer)
    .min_level(LogLevel::Debug)
    .target_width(8)
    .render(Rect::new(0, 0, 60, 10), &mut cx);
```

## Construction

`LogBuffer`:

| Method | Effect |
|---|---|
| `new` | An empty buffer that keeps at most that many entries, at least one. |
| `push` | Adds an entry as the newest, dropping the oldest when the buffer is full. |
| `clear` | Removes every entry. The dropped count is kept. |
| `len` | The number of entries held. |
| `is_empty` | Whether the buffer holds no entries. |
| `dropped` | How many entries were pushed out to stay within the capacity. |
| `iter` | The entries from oldest to newest. |
| `counts` | The number of entries at each level, from trace to error. |

`LogEntry::new` takes a level, a target and a message; `stamp` adds a time label the application formats, drawn before the level. `LogEntry` has public fields `level`, `target`, `message` and `stamp` and is `non_exhaustive`. `LogLevel` is `non_exhaustive` and ordered `Trace`, `Debug`, `Info`, `Warn`, `Error`.

`LogView`:

| Method | Default | Effect |
|---|---|---|
| `new` | all levels, no filters, following, no target column, `Normal` | A view of the buffer. |
| `control` | none | Registers the visible log lines and scroll position under a name. |
| `position` | | Reports the first visible entry, viewport height and matching count. |
| `view_state` | | Applies a `LogViewState` to the view. |
| `act` | | On `LogViewState`, applies the named filter, follow or scroll request. |
| `min_level` | `LogLevel::Trace` | Hides entries below the level. |
| `target` | none | Shows only entries whose target starts with the prefix. |
| `query` | none | Shows only entries whose message or target contains the text, and highlights the match. Case is ignored unless the query has an uppercase letter. |
| `follow` | `true` | Keeps the newest matching entry on the last row. |
| `scroll` | `0` | With following off, the number of matching entries left out below the view. Zero is the same as following. |
| `target_width` | `0` | Draws each target in a column of that many cells, clipped and padded. Zero hides it. |
| `state` | `WidgetState::Normal` | `Disabled` dims everything. |
| `matching` | | How many entries pass the filters. |
| `max_scroll` | | The largest useful scroll for a number of rows. |

## Appearance and states

Graphite draws proportional text on each visible row. Severity keeps its color, timestamps and targets are muted, and matching message text keeps its highlight.

A row is the stamp if there is one, the level label (`TRACE`, `DEBUG`, `INFO`, `WARN`, `ERROR`), the target if its column is on, and the first line of the message. Each level has its own label color; trace is dim, and messages use the text color. Stamps and targets are dim. The matched part of a message is highlighted. A disabled view dims every entry. The area is filled with the background.

## Layout

One entry is one row, oldest first, and only the first line of a message is drawn. Long messages are cut at the width and wide characters are not split. A short log sits at the bottom of the area. With following on, the last row is the newest matching entry; with it off, `scroll` leaves that many matching entries out below. `measure` returns one row per matching entry, up to the available space. An empty area draws nothing, and a scrolled view does not draw below its area.

## Input and state

`LogView` takes no events and keeps no state. The application owns the `LogBuffer`, pushes entries as they arrive, keeps the filters and the scroll, and uses `matching` and `max_scroll` for a scrollbar or an "N more" hint. When the person scrolls up, the application calls `follow(false)` with a scroll; to go back to the newest entry it calls `follow(true)` or scrolls to zero.

## Named control and agent

Apply `view_state(&state)` and `control(id, name)` to the view. The log snapshot contains the visible lines and their position in the filtered stream. Positive scroll values move toward newer entries. Moving away from the tail pauses follow. Reaching the tail by scrolling resumes it.

Use a named checkbox for follow and a named text input for the filter. Route their actions, and scrolling on the log, to `LogViewState::act(view.position(rows), action)`. Filtering a paused log starts at the first match. When follow is on, filtering shows the latest matches.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Rows | Show the level and message, oldest first. | `lunatui-widgets/tests/log_view.rs::rows_show_the_level_and_message_oldest_first` |
| Target column | Clipped and padded. | `lunatui-widgets/tests/log_view.rs::a_target_column_is_clipped_and_padded` |
| Stamps | First; a blank one is skipped. | `lunatui-widgets/tests/log_view.rs::a_stamp_comes_first_and_a_blank_one_is_skipped` |
| Short log | Sits at the bottom. | `lunatui-widgets/tests/log_view.rs::a_short_log_sits_at_the_bottom` |
| Following | Shows the newest rows. | `lunatui-widgets/tests/log_view.rs::following_shows_the_newest_rows` |
| Scrolling | Leaves entries out below the view. | `lunatui-widgets/tests/log_view.rs::scrolling_leaves_entries_out_below_the_view` |
| Scroll limits | Stops at the oldest entry; zero follows. | `lunatui-widgets/tests/log_view.rs::scrolling_stops_at_the_oldest_entry_and_zero_follows` |
| Following | Ignores the scroll offset. | `lunatui-widgets/tests/log_view.rs::following_ignores_the_scroll_offset` |
| View taller than the log | Still scrolls to nothing. | `lunatui-widgets/tests/log_view.rs::a_view_taller_than_the_log_still_scrolls_to_nothing` |
| Level filter | Hides quieter entries. | `lunatui-widgets/tests/log_view.rs::the_level_filter_hides_quieter_entries` |
| Target filter | Matches a prefix. | `lunatui-widgets/tests/log_view.rs::the_target_filter_matches_a_prefix` |
| Query | Keeps matching messages and targets. | `lunatui-widgets/tests/log_view.rs::the_query_keeps_matching_messages_and_targets` |
| Query with a capital | Matches case exactly. | `lunatui-widgets/tests/log_view.rs::a_query_with_a_capital_matches_case_exactly` |
| Matches | Highlighted in the message; every match. | `lunatui-widgets/tests/log_view.rs::every_match_in_a_message_is_highlighted` |
| Multi-line messages | Only the first line is drawn. | `lunatui-widgets/tests/log_view.rs::only_the_first_line_of_a_message_is_drawn` |
| Long messages | Clipped to the width. | `lunatui-widgets/tests/log_view.rs::long_messages_are_clipped_to_the_width` |
| Wide characters | Not split. | `lunatui-widgets/tests/log_view.rs::wide_characters_are_not_split` |
| Level colors | Each level has its own. | `lunatui-widgets/tests/log_view.rs::each_level_has_its_own_label_color` |
| Trace and messages | Trace is dim; messages use the text color. | `lunatui-widgets/tests/log_view.rs::trace_is_dim_and_messages_use_the_text_color` |
| Stamps and targets | Dim. | `lunatui-widgets/tests/log_view.rs::stamps_and_targets_are_dim` |
| Background | Fills the area. | `lunatui-widgets/tests/log_view.rs::the_background_fills_the_area` |
| Disabled | Dims every entry. | `lunatui-widgets/tests/log_view.rs::disabled_dims_every_entry` |
| Full buffer | Drops the oldest entry. | `lunatui-widgets/tests/log_view.rs::the_buffer_drops_the_oldest_entry_when_full` |
| Zero capacity | Keeps one entry. | `lunatui-widgets/tests/log_view.rs::a_zero_capacity_buffer_keeps_one_entry` |
| `clear` | Empties the buffer but keeps the dropped count. | `lunatui-widgets/tests/log_view.rs::clearing_empties_the_buffer_but_keeps_the_dropped_count` |
| `counts` | Group entries by level. | `lunatui-widgets/tests/log_view.rs::counts_group_entries_by_level` |
| Level order | Trace to error. | `lunatui-widgets/tests/log_view.rs::levels_order_from_trace_to_error` |
| `max_scroll` | Counts entries beyond the rows. | `lunatui-widgets/tests/log_view.rs::max_scroll_counts_entries_beyond_the_rows` |
| `measure` | One row per matching entry up to the space. | `lunatui-widgets/tests/log_view.rs::measure_is_one_row_per_matching_entry_up_to_the_space` |
| Empty area | Draws nothing. | `lunatui-widgets/tests/log_view.rs::an_empty_area_draws_nothing` |
| Scrolled view | Does not draw below its area. | `lunatui-widgets/tests/log_view.rs::a_scrolled_view_does_not_draw_below_its_area` |
| Agent reads the log | Filtered messages and viewport bounds match the keyboard result. | `examples/graphite_data_views.rs::log_filter_follow_and_calendar_navigation_match_named_requests` |

## Related

- [`code-view.md`](code-view.md): read-only text with line numbers.
- `Paragraph`: plain text.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/log_view.rs::rows_show_the_level_and_message_oldest_first`
- `lunatui-widgets/tests/log_view.rs::following_shows_the_newest_rows`
- `lunatui-widgets/tests/log_view.rs::the_query_keeps_matching_messages_and_targets`
- `examples/graphite_data_views.rs::log_filter_follow_and_calendar_navigation_match_named_requests`
- `examples/graphite_data_views.rs::data_views_preserve_cells_on_decline_and_rasterize_each_region`
- `examples/graphite_data_views.rs::pausing_follow_keeps_the_same_lines_after_append`
