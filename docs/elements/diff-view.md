# DiffView

A unified diff of one file, drawn with hunk headers, line numbers, colored added and removed lines and the changed part of each paired line highlighted, in a unified or side-by-side layout.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Diff`, `lunatui_widgets::DiffView`, `lunatui_widgets::DiffHunk`, `lunatui_widgets::DiffLine`, `lunatui_widgets::DiffKind`, `lunatui_widgets::DiffLayout` |
| Crate | `lunatui-widgets` |
| Feature | `diff-view` (off by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/diff_view.rs` |
| Role | none |
| Agent actions | none |
| State | none; the application owns the parsed `Diff` and the scroll row |
| Checked at | 0.1.48 |

## When to use

Use `DiffView` to review a change to one file: the output of `diff -u` or `git diff` for that file. For a plain read-only file, use [`code-view.md`](code-view.md). For several files, parse and show one `Diff` at a time. For a stream of log lines, use `LogView`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Diff, DiffLayout, DiffView, Widget};

let diff = Diff::parse("--- a/f\n+++ b/f\n@@ -1,2 +1,2 @@\n keep\n-old\n+new\n");
let (added, removed) = diff.stats();
DiffView::new(&diff)
    .layout(DiffLayout::SideBySide)
    .scroll(0)
    .render(Rect::new(0, 0, 40, 10), &mut cx);
```

Parse once and keep the `Diff`.

## Construction

`Diff`:

| Method | Effect |
|---|---|
| `parse` | Parses unified diff text. The `---` and `+++` lines give the file names, each `@@` line starts a hunk, and lines starting with a space, `+` or `-` are context, added and removed lines. Text before the first hunk (`diff --git`, `index`) and `\ No newline` markers are skipped. An empty line inside a hunk is an empty context line. |
| `old_name` | The file name on the old side. |
| `new_name` | The file name on the new side. |
| `hunks` | The `DiffHunk` values: a `header` and its `lines`. |
| `stats` | The number of added lines and of removed lines. |

`DiffLine` has public fields `kind`, `old`, `new` and `text`; `old` is `None` for an added line and `new` is `None` for a removed line. `DiffHunk` has `header` and `lines`. Both are `non_exhaustive`, as is `DiffKind` (`Context`, `Added`, `Removed`).

`DiffView`:

| Method | Default | Effect |
|---|---|---|
| `new` | unified, row 0, numbers on, intra-line on, `Normal` | A view of the diff. |
| `layout` | `DiffLayout::Unified` | `Unified` lists removed lines, then added lines, with both numbers. `SideBySide` puts old on the left and new on the right with changes paired. |
| `scroll` | `0` | The first row shown; it stops at `max_scroll`. |
| `line_numbers` | `true` | Shows line numbers. |
| `intra_line` | `true` | Draws the changed part of a paired removed and added line inverted. |
| `state` | `WidgetState::Normal` | `Disabled` dims every row. |
| `rows` | | The rows the whole diff takes: one per hunk header and per line when unified, or one per context line and per paired change when side by side. |
| `max_scroll` | | The largest first row that still fills a number of rows. |

## Appearance and states

Added lines use the `Ok` token and removed lines the `Fail` token. Hunk headers have their own row. With `intra_line`, the text between the common start and the common end of a paired line is inverted, and identical text highlights nothing. Text is split on character boundaries. A disabled view dims every row.

## Layout

In the side-by-side layout, a run of removed lines and the added lines that follow it are paired row by row, and the shorter side is left blank. Context lines appear on both sides. Numbers widen for large line numbers, and with numbers off there is no gutter. A long line is cut to its width, and in side-by-side each side stays in its half. Rows past the end of the diff are blank background. `measure` returns one row per displayed row, up to the available space. A zero-size area draws nothing.

## Input and state

`DiffView` takes no events and keeps no state. The application keeps the scroll row, changes it on its own keys, and uses `rows` and `max_scroll` to size a scrollbar and to clamp the scroll.

## Named control and agent

`DiffView` has no accessibility role and no agent action. An agent reads the diff from the application's data. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Parsing | Reads names, hunks and lines. | `lunatui-widgets/tests/diff_view.rs::parsing_reads_names_hunks_and_lines` |
| Line kinds and numbers | Each line has its kind and numbers. | `lunatui-widgets/tests/diff_view.rs::lines_get_their_kind_and_numbers` |
| `stats` | Counts added and removed lines. | `lunatui-widgets/tests/diff_view.rs::stats_count_added_and_removed_lines` |
| Hunks | Restart numbering from their headers. | `lunatui-widgets/tests/diff_view.rs::every_hunk_restarts_numbering_from_its_header` |
| Malformed header | Numbering starts at one. | `lunatui-widgets/tests/diff_view.rs::a_malformed_header_starts_numbering_at_one` |
| Preamble and no-newline markers | Skipped. | `lunatui-widgets/tests/diff_view.rs::preamble_lines_and_no_newline_markers_are_skipped` |
| Empty line in a hunk | Empty context. | `lunatui-widgets/tests/diff_view.rs::an_empty_line_in_a_hunk_is_empty_context` |
| Dashes inside a hunk | Removed text. | `lunatui-widgets/tests/diff_view.rs::dashes_inside_a_hunk_are_removed_text` |
| Unified layout | Removed lines, then added. | `lunatui-widgets/tests/diff_view.rs::the_unified_layout_lists_removed_then_added_lines` |
| Side by side | Pairs changes. | `lunatui-widgets/tests/diff_view.rs::the_side_by_side_layout_pairs_changes` |
| Unpaired removed lines | The right side is blank. | `lunatui-widgets/tests/diff_view.rs::removed_lines_without_a_partner_leave_the_right_side_blank` |
| Row counts | Depend on the layout. | `lunatui-widgets/tests/diff_view.rs::row_counts_depend_on_the_layout` |
| Scrolling | Starts at a later row and stops at the end. | `lunatui-widgets/tests/diff_view.rs::scrolling_starts_at_a_later_row_and_stops_at_the_end` |
| Numbers off | No number columns. | `lunatui-widgets/tests/diff_view.rs::line_numbers_can_be_turned_off` |
| Big numbers | The columns widen. | `lunatui-widgets/tests/diff_view.rs::number_columns_widen_for_big_line_numbers` |
| Colors | Follow the kind of line. | `lunatui-widgets/tests/diff_view.rs::colors_follow_the_kind_of_line` |
| Intra-line | The changed part of a paired line is inverted. | `lunatui-widgets/tests/diff_view.rs::the_changed_part_of_a_paired_line_is_inverted` |
| Identical paired text | Highlights nothing. | `lunatui-widgets/tests/diff_view.rs::identical_paired_text_highlights_nothing` |
| `intra_line(false)` | Whole lines are drawn plainly. | `lunatui-widgets/tests/diff_view.rs::turning_off_intra_line_draws_whole_lines_plainly` |
| Multibyte text | Split on character boundaries. | `lunatui-widgets/tests/diff_view.rs::multibyte_text_is_split_on_character_boundaries` |
| Disabled | Dims every row. | `lunatui-widgets/tests/diff_view.rs::disabled_dims_every_row` |
| Long lines | Clipped to the width. | `lunatui-widgets/tests/diff_view.rs::long_lines_are_clipped_to_the_width` |
| Rows past the diff | Blank background. | `lunatui-widgets/tests/diff_view.rs::rows_past_the_diff_are_blank_background` |
| Empty diff | Draws blank rows. | `lunatui-widgets/tests/diff_view.rs::an_empty_diff_draws_blank_rows` |
| `measure` | One row per displayed row up to the space. | `lunatui-widgets/tests/diff_view.rs::measure_is_one_row_per_displayed_row_up_to_the_space` |
| Zero-size area | Draws nothing. | `lunatui-widgets/tests/diff_view.rs::a_zero_sized_area_draws_nothing` |
| Side by side without numbers | No gutter. | `lunatui-widgets/tests/diff_view.rs::side_by_side_without_line_numbers_has_no_gutter` |
| Text at the edge | Never drawn past the area; each side stays in its half. | `lunatui-widgets/tests/diff_view.rs::side_by_side_text_stays_inside_its_half` |
| Agent reads the diff | No role or action exists for it. | `no test yet` |

## Related

- [`code-view.md`](code-view.md): a read-only file.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/diff_view.rs::parsing_reads_names_hunks_and_lines`
- `lunatui-widgets/tests/diff_view.rs::the_side_by_side_layout_pairs_changes`
- `lunatui-widgets/tests/diff_view.rs::the_changed_part_of_a_paired_line_is_inverted`
