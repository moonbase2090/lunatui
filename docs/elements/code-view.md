# CodeView

Read-only lines of code or text with a line-number gutter, gutter marks, a cursor line, a scrollbar and a highlight hook.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::CodeView`, `lunatui_widgets::CodeViewState`, `lunatui_widgets::CodeMark`, `lunatui_widgets::CodeHighlight` |
| Crate | `lunatui-widgets` |
| Feature | `code-view` (off by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/code_view.rs` |
| Role | none |
| Agent actions | none |
| State | `CodeViewState`, kept by the application between frames |
| Checked at | 0.1.48 |

## When to use

Use `CodeView` to show a file, a diff side or a log excerpt that a person reads and scrolls but does not edit. For editing, use [`text-area.md`](text-area.md). For a side-by-side or unified diff, use `DiffView`. For a stream of log entries with levels, use `LogView`. For plain wrapped text, use `Paragraph`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{CodeMark, CodeView, CodeViewState, Widget};

let lines = ["fn main() {", "    run();", "}"];
let marks = [(1, CodeMark::Added)];
let mut state = CodeViewState::new();
let area = Rect::new(0, 0, 40, 10);

let view = CodeView::new(&lines).marks(&marks).view(&state);
view.sync(area, &mut state);
view.render(area, &mut cx);

// In the event step:
state.down(1);
```

`sync` tells the state how many lines exist and how many rows show; call it each frame before moving.

## Construction

`CodeView`:

| Method | Default | Effect |
|---|---|---|
| `new` | numbered from one, scrolled to the top, no marks, no highlighter, tab width 4, numbers and scrollbar on, `Normal` | A view of borrowed lines. The lines may be `&str` or `String`. |
| `first_line_number` | `1` | The number shown beside the first line. |
| `view` | top left, no cursor | Scrolls and places the cursor as a `CodeViewState` says. |
| `marks` | none | Gutter signs as `(line index, mark)` pairs. The first pair for a line is drawn. |
| `highlight` | none | A `CodeHighlight` that styles byte ranges of each visible line. A closure with the same signature works. |
| `tab_width` | `4` | Columns between tab stops, at least one. |
| `line_numbers` | `true` | Whether to draw line numbers. |
| `scrollbar` | `true` | Whether to draw a scrollbar when the lines do not fit. |
| `state` | `WidgetState::Normal` | `Focused` draws the cursor line number in the focus ring color. |
| `gutter_width` | | The columns the gutter takes: the mark column, the widest line number and a blank column. |
| `text_area` | | The cells the text is drawn in, right of the gutter and left of the scrollbar. |
| `line_at` | | The line drawn on a row inside an area, or `None`. |
| `sync` | | Records the line count and visible rows in a `CodeViewState` and keeps its top line and cursor in range. |

`CodeMark` is `non_exhaustive`: `Added` (`▎`, ok), `Changed` (`▎`, warn), `Removed` (`▁`, fail), `Error` (`●`, fail), `Warning` (`●`, warn), `Info` (`●`, accent) and `Breakpoint` (`◆`, fail).

## Appearance and states

Text is `TextPrimary`. Line numbers are right aligned and dimmed. The cursor line is drawn on `Surface1` with its number bold in `Accent`, or in `FocusRing` when the view is focused. A highlighter lays a style over byte ranges of a line: a color left as `Color::Default` keeps the line's color, and empty attributes keep the line's. A vertical scrollbar takes the right column when the lines do not fit.

## Layout

Each row shows one line, from the top line on, cut at the right edge. There is no wrapping. A tab moves to the next multiple of the tab width. A wide character cut by either edge becomes a blank. The gutter is a column of marks when any are given, then the numbers, then a blank column. The scrollbar is drawn only when the lines do not fit and the area is wider than one column. Rows past the last line are blanked inside the area only.

## Input and state

`CodeViewState` is kept by the application. It holds the top line, the left column scrolled off and the cursor line.

| Method | Effect |
|---|---|
| `new` | Scrolled to the top left, without a cursor. |
| `top` | The first line shown. |
| `left` | Columns scrolled off the left. |
| `cursor` | The line with the cursor, if any. |
| `set_cursor` | Puts the cursor on a line, or removes it, and scrolls so it shows. |
| `down` | Moves the cursor down, or scrolls down without a cursor. |
| `up` | Moves the cursor up, or scrolls up without a cursor. |
| `page_down` | Moves down by one screen of rows. |
| `page_up` | Moves up by one screen of rows. |
| `scroll_to` | Makes a line the first shown, as far as the last screen allows. |
| `scroll_left` | Scrolls the text left. |
| `scroll_right` | Scrolls the text right. |

The application maps keys to these methods. `line_at` turns a click row into a line, which it can pass to `set_cursor`.

## Named control and agent

`CodeView` has no accessibility role and no agent action. An agent reads the text from the application's own data. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Numbers | Each line is numbered; rows past the end are blank. | `lunatui-widgets/tests/code_view.rs::numbers_each_line_and_blanks_rows_past_the_end` |
| Gutter width | Grows with the last line number. | `lunatui-widgets/tests/code_view.rs::the_gutter_grows_with_the_last_line_number` |
| Marks | Take a column before the numbers. | `lunatui-widgets/tests/code_view.rs::marks_take_a_column_before_the_numbers` |
| Cursor line | Raised, with its number standing out. | `lunatui-widgets/tests/code_view.rs::the_cursor_line_is_raised_and_its_number_stands_out` |
| Scrolling | Down and right. | `lunatui-widgets/tests/code_view.rs::scrolls_down_and_right` |
| Tabs | Stop at the tab width. | `lunatui-widgets/tests/code_view.rs::tabs_stop_at_the_tab_width` |
| Wide characters at an edge | Become blanks. | `lunatui-widgets/tests/code_view.rs::wide_characters_cut_at_either_edge_become_blanks` |
| Highlight | Styles byte ranges over the line. | `lunatui-widgets/tests/code_view.rs::the_highlight_hook_styles_byte_ranges_over_the_line` |
| Highlight mid-line | Covers only its range. | `lunatui-widgets/tests/code_view.rs::a_highlight_mid_line_covers_only_its_range` |
| Scrollbar | Takes the right column when lines overflow. | `lunatui-widgets/tests/code_view.rs::a_scrollbar_takes_the_right_column_when_lines_overflow` |
| Exact fit | No scrollbar. | `lunatui-widgets/tests/code_view.rs::no_scrollbar_when_the_lines_exactly_fit` |
| `line_at` | Maps rows to lines, counted from the top of the area. | `lunatui-widgets/tests/code_view.rs::line_at_maps_rows_to_lines` |
| Cursor | Stays on screen and in range. | `lunatui-widgets/tests/code_view.rs::the_cursor_stays_on_screen_and_in_range` |
| Scrolling without a cursor | Stops at the last screen. | `lunatui-widgets/tests/code_view.rs::scrolling_without_a_cursor_stops_at_the_last_screen` |
| `sync` with shorter text | Keeps the cursor inside it. | `lunatui-widgets/tests/code_view.rs::sync_keeps_a_cursor_inside_shorter_text` |
| Rows past the end | Blanked inside the area only. | `lunatui-widgets/tests/code_view.rs::rows_past_the_end_are_blanked_inside_the_area_only` |
| Agent reads the text | No role or action exists for it. | `no test yet` |

## Related

- [`text-area.md`](text-area.md): an editable text.
- `Paragraph`: wrapped plain text.
- [`scrollbar.md`](scrollbar.md): the scroll indicator `CodeView` draws.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/code_view.rs::numbers_each_line_and_blanks_rows_past_the_end`
- `lunatui-widgets/tests/code_view.rs::the_cursor_stays_on_screen_and_in_range`
- `lunatui-widgets/tests/code_view.rs::the_highlight_hook_styles_byte_ranges_over_the_line`
