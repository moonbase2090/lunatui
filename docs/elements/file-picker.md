# FilePicker

A file browser for a listing the application provides: the path, a filter, a header, one row per entry with its size and modified time, and a count line. The widget does no filesystem access.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::FilePicker`, `lunatui_widgets::FileEntry`, `lunatui_widgets::FileKind`, `lunatui_widgets::FilePickerState` |
| Crate | `lunatui-widgets` |
| Feature | `file-picker` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/file_picker.rs`, `lunatui-widgets/src/input_state.rs` (`FilePickerState`) |
| Role | none |
| Agent actions | none |
| State | `FilePickerState` |
| Checked at | 0.1.48 |

## When to use

Use `FilePicker` to browse and mark files or folders from a listing you read yourself. It never touches the disk: the application lists, sorts and filters the folder. For a flat list of choices, use `List` or `Select`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_runtime::Handle;
use lunatui_widgets::{FileEntry, FilePicker, FilePickerState, Widget, WidgetState};

let entries = [
    FileEntry::directory("src"),
    FileEntry::file("Cargo.toml", 1024).modified("Oct 31 14:02"),
];
let mut state = FilePickerState::new();
state.sync(&entries, 10);

// In the event step:
state.handle(&event);

// In the render step:
FilePicker::new("/work/project", &entries)
    .active(state.focused())
    .marked(state.marked())
    .state(WidgetState::Focused)
    .render(Rect::new(0, 0, 60, 14), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | no active row, nothing marked, empty filter, `Normal` state | A picker showing the entries of the folder at a path. |
| `active` | none | The highlighted row, as an index into the entries. |
| `marked` | none | The rows chosen so far, as indices into the entries, drawn with a check. |
| `filter` | empty | The text of the filter the application applied to the listing. |
| `state` | `WidgetState::Normal` | Focused draws a cursor in the filter. The active row is filled with the accent color whatever the state. Disabled dims the rows; the active segment of the scroll thumb keeps the accent color. |
| `FileEntry::directory` | | A folder with the given name. |
| `FileEntry::file` | | A file with a name and a size in bytes. |
| `modified` | empty | The modified time as the application wants it shown, such as `Oct 31 14:02`. |
| `modified_text` | | The modified time text, empty if none. |
| `name` | | The entry's name. |
| `kind` | | Whether the entry is a folder or a file. |

## Appearance and states

The path, the filter and a header come first, then one row per entry, then a count line (`1 item`, `N items`, with the number selected when rows are marked). Folders are drawn in the accent color and files plainly. The active row is filled with the accent. Marked rows get a check. Sizes are rounded into units (`B`, `KB`, `MB`, `GB`, `TB`). The filter text replaces the hint, and a focused picker adds a cursor in it. An empty folder says so. Disabled dims the rows, except that the active segment of the scroll thumb keeps the accent color.

## Layout

The picker uses three header rows and one footer row. Narrow areas drop the modified column, then the size column. A long path keeps its end behind an ellipsis. The list scrolls to keep the active row in view and shows a scroll thumb when it overflows; no thumb when every entry fits. An active row past the last entry is ignored, and too-small areas draw nothing. `measure` wants the header rows, the entries and the count line. Drawing allocates nothing.

## Input and state

`FilePickerState` keeps the focused row, the marked rows and the type-ahead. Up and Down move and stop at the ends, Page Up and Page Down move a page, Home and End jump, typing jumps to the next name that starts with what was typed, Space marks or unmarks the focused row (`Outcome::Toggled`) and Enter opens it (`Outcome::Activated`). Moving to another folder should start from a fresh state.

| Method | Effect |
|---|---|
| `FilePickerState::new` | No entries yet. |
| `sync` | Records the folder's entries and how many rows fit on screen. |
| `set_time` | The current time, for the type-ahead timeout. |
| `focused` | The focused row. |
| `marked` | The marked rows, lowest first. |
| `FilePicker::step` | The row some steps from the current one out of the total, stopping at the first and last row. From `None`, any step lands on the first row; `None` when there are no rows. |
| `toggle` | Adds an index to the sorted marked rows, or removes it when it is already there. |
| `parent` | The folder that holds a path: everything before its last `/`, `/` for a top-level folder, and the path itself at the root or when it has no `/`. |
| `matches` | Whether a name contains a query, ignoring case. Everything matches an empty query. |
| `list_area` | The cells the entry rows take in an area. |
| `entry_at` | The index of the entry on the row at a point, if any. |

## Named control and agent

`FilePicker` has no accessibility role and no agent action today, so an agent cannot list or choose entries through `Agent::act`. An application that needs it can register its own named controls, for example one `ListItem` per visible row; the picker does not do so. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Filter | Draws the path filter header entries and count. | `lunatui-widgets/tests/file_picker.rs::draws_the_path_filter_header_entries_and_count` |
| Appearance | The active row is filled with the accent and other rows are not. | `lunatui-widgets/tests/file_picker.rs::the_active_row_is_filled_with_the_accent_and_other_rows_are_not` |
| Appearance | Directories are accented and files are plain. | `lunatui-widgets/tests/file_picker.rs::directories_are_accented_and_files_are_plain` |
| Marks | Marked rows get a check and the count says how many are selected. | `lunatui-widgets/tests/file_picker.rs::marked_rows_get_a_check_and_the_count_says_how_many_are_selected` |
| Appearance | A single entry says item not items. | `lunatui-widgets/tests/file_picker.rs::a_single_entry_says_item_not_items` |
| Appearance | Sizes are rounded into units. | `lunatui-widgets/tests/file_picker.rs::sizes_are_rounded_into_units` |
| Layout | Narrow areas drop the modified column then the size column. | `lunatui-widgets/tests/file_picker.rs::narrow_areas_drop_the_modified_column_then_the_size_column` |
| Appearance | A long path keeps its end behind an ellipsis. | `lunatui-widgets/tests/file_picker.rs::a_long_path_keeps_its_end_behind_an_ellipsis` |
| Filter | The filter text replaces the hint and focus adds a cursor. | `lunatui-widgets/tests/file_picker.rs::the_filter_text_replaces_the_hint_and_focus_adds_a_cursor` |
| Scrolling | The list scrolls to keep the active row in view and shows a thumb. | `lunatui-widgets/tests/file_picker.rs::the_list_scrolls_to_keep_the_active_row_in_view_and_shows_a_thumb` |
| Scrolling | No thumb is drawn when every entry fits. | `lunatui-widgets/tests/file_picker.rs::no_thumb_is_drawn_when_every_entry_fits` |
| Appearance | An empty folder says so. | `lunatui-widgets/tests/file_picker.rs::an_empty_folder_says_so` |
| State | A disabled picker dims its rows. The scroll thumb's active segment is not dimmed; no test asserts that. | `lunatui-widgets/tests/file_picker.rs::a_disabled_picker_dims_its_rows` |
| Edge case | The active row past the last entry is ignored. | `lunatui-widgets/tests/file_picker.rs::the_active_row_past_the_last_entry_is_ignored` |
| Layout | Too small areas draw nothing and do not panic. | `lunatui-widgets/tests/file_picker.rs::too_small_areas_draw_nothing_and_do_not_panic` |
| Pointer | Hit testing maps rows to entries after scrolling. | `lunatui-widgets/tests/file_picker.rs::hit_testing_maps_rows_to_entries_after_scrolling` |
| Keyboard | Step moves by delta and stops at the ends. | `lunatui-widgets/tests/file_picker.rs::step_moves_by_delta_and_stops_at_the_ends` |
| Keyboard | Typing jumps to names and shares the type ahead timeout. | `lunatui-widgets/tests/file_picker.rs::typing_jumps_to_names_and_shares_the_type_ahead_timeout` |
| Keyboard | Space marks rows enter opens and paging stops at the ends. | `lunatui-widgets/tests/file_picker.rs::space_marks_rows_enter_opens_and_paging_stops_at_the_ends` |
| Marks | Toggle keeps the marks sorted and flips membership. | `lunatui-widgets/tests/file_picker.rs::toggle_keeps_the_marks_sorted_and_flips_membership` |
| Path | Parent drops the last path segment. | `lunatui-widgets/tests/file_picker.rs::parent_drops_the_last_path_segment` |
| Filter | Matches ignores case and accepts an empty query. | `lunatui-widgets/tests/file_picker.rs::matches_ignores_case_and_accepts_an_empty_query` |
| Layout | Measure wants the header rows the entries and the count line. | `lunatui-widgets/tests/file_picker.rs::measure_wants_the_header_rows_the_entries_and_the_count_line` |
| Agent drives the picker | No role or action exists for it. | `no test yet` |

## Related

- [`text-input.md`](text-input.md): the filter field is the application's.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/file_picker.rs::draws_the_path_filter_header_entries_and_count`
- `lunatui-widgets/tests/file_picker.rs::space_marks_rows_enter_opens_and_paging_stops_at_the_ends`
