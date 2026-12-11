# MarkdownView

A parsed Markdown document laid out and drawn to fit the width, with a scroll offset and no input of its own.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::MarkdownView` |
| Crate | `lunatui-widgets` |
| Feature | `markdown` (off by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/markdown_view.rs` |
| Role | none |
| Agent actions | none |
| State | none; the application owns the `Document` and the scroll row |
| Checked at | 0.1.51 |

## When to use

Use `MarkdownView` to show help text, release notes or a README that is written in Markdown. It draws; it does not follow links or select text. For plain text, use [`paragraph.md`](paragraph.md). For a file with its line numbers and highlighting, use `CodeView`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_text::markdown::{Options, parse};
use lunatui_widgets::{MarkdownView, Widget};

let document = parse("# Title\n\nSome text.", Options::gfm());
let view = MarkdownView::new(&document).scroll(0);
let total = view.content_height(40);
view.render(Rect::new(0, 0, 40, 10), &mut cx);
```

Parse once and keep the `Document`. The view borrows it and lays it out again at each render.

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | scroll `0`, no background, `Normal` | A view of the document. |
| `scroll` | `0` | The first visible row of the laid-out document. |
| `background` | none | The style every cell of the area starts from, such as a panel background. |
| `state` | `WidgetState::Normal` | `Disabled` dims all text. |
| `content_height` | | The number of rows the document takes at a width, for sizing a scrollbar. |

## Appearance and states

Text uses the `TextPrimary` token unless `background` sets a foreground. Marks:

| Markdown | Drawn as |
|---|---|
| `**strong**`, headings | Bold; headings in the `Accent` token. |
| `*emphasis*`, `~~strike~~` | Italic, strikethrough. |
| `` `code` `` | `Accent` on the `Surface1` token. |
| Link | Underlined in the `FocusRing` token. The target is not shown and cannot be followed. |
| Image | The alt text in dim square brackets. |
| Raw HTML | Kept as dim text. |
| Heading level 1 and 2 | A rule of `═` or `─` under it. Deeper levels have no rule. |
| Thematic break | A rule of `─` the width of the area. |
| Block quote | A `▎` bar on every row, in `Accent`; nested quotes add bars. |
| Bullet list | `•`, `◦`, `▪` by depth, with a hanging indent. |
| Numbered list | Numbers aligned on the dot. |
| Task item | `☑` or `☐`. |
| Code block | Rows padded to the width on `Surface1`, with a padding row above and below, the first word of the info string as a label row, and long lines cut. |
| Table | Boxed, with column alignment from the header; a cell too wide for the area is cut with `…`. |

`Disabled` dims every cell. A `background` style is applied to every cell of the area.

## Layout

The document is laid out at the width of the area: paragraphs wrap at spaces, a word wider than the area is split, and wide characters count as two cells. Blocks are separated by one blank row, except inside a tight list. Every cell of the area is written each render, so rows past the end of the document come out blank and nothing of an earlier frame remains.

`content_height(width)` gives the row count at that width, and `0` for a width of `0` or an empty document. `measure` returns the available width and `content_height` rows, clamped to the available height. A `scroll` past the end shows blank rows.

## Input and state

`MarkdownView` takes no events. The application owns the scroll row, changes it on its own keys or a `Scrollbar`, and keeps it at most `content_height` minus the area height. The view is cheap to build each frame, but it lays the document out again every time.

## Named control and agent

`MarkdownView` has no accessibility role and no agent action. An agent reads the document from the application's own data, not from the screen. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Paragraph wrap | At word boundaries. | `lunatui-widgets/tests/markdown_view.rs::paragraphs_wrap_at_word_boundaries` |
| Word wider than the area | Split. | `lunatui-widgets/tests/markdown_view.rs::a_word_longer_than_the_width_is_split` |
| Wide characters | Two cells each. | `lunatui-widgets/tests/markdown_view.rs::wide_characters_count_two_cells` |
| Hard and soft breaks | A hard break ends the row; a soft break is a space. | `lunatui-widgets/tests/markdown_view.rs::hard_breaks_end_the_row_and_soft_breaks_are_spaces` |
| Headings | Levels one and two get a rule. | `lunatui-widgets/tests/markdown_view.rs::headings_one_and_two_get_a_rule` |
| Thematic break | Spans the width. | `lunatui-widgets/tests/markdown_view.rs::thematic_breaks_span_the_width` |
| Nested bullets | The glyph changes with depth. | `lunatui-widgets/tests/markdown_view.rs::bullets_change_with_depth` |
| Ordered list | Numbers align. | `lunatui-widgets/tests/markdown_view.rs::ordered_lists_align_their_numbers` |
| Task items | Show their state. | `lunatui-widgets/tests/markdown_view.rs::task_items_show_their_state` |
| Loose list | Blank rows between items. | `lunatui-widgets/tests/markdown_view.rs::loose_lists_have_blank_rows_between_items` |
| Long list item | Hanging indent. | `lunatui-widgets/tests/markdown_view.rs::list_items_wrap_with_a_hanging_indent` |
| Block quote | The bar is on every row. | `lunatui-widgets/tests/markdown_view.rs::block_quotes_keep_their_bar_on_every_row` |
| Code block | Padded, labelled and clipped. | `lunatui-widgets/tests/markdown_view.rs::code_blocks_are_padded_labeled_and_clipped` |
| Table | Boxed and aligned. | `lunatui-widgets/tests/markdown_view.rs::tables_are_boxed_and_aligned` |
| Table wider than the area | A cell is cut with an ellipsis. | `lunatui-widgets/tests/markdown_view.rs::wide_tables_are_cut_with_an_ellipsis` |
| Image and HTML | Alt text in brackets; HTML kept. | `lunatui-widgets/tests/markdown_view.rs::images_show_their_alt_text_and_html_is_kept` |
| Headings and quote bars | Bold in the accent colour. | `lunatui-widgets/tests/markdown_view.rs::headings_are_bold_accent_and_quote_bars_are_accent` |
| Inline marks | Set the text attributes. | `lunatui-widgets/tests/markdown_view.rs::inline_marks_set_text_attributes` |
| Background and disabled | Every cell takes the background; disabled dims. | `lunatui-widgets/tests/markdown_view.rs::background_styles_every_cell_and_disabled_dims` |
| Scroll | The window moves; blank rows fill the end. | `lunatui-widgets/tests/markdown_view.rs::scrolling_moves_the_window_and_blank_rows_fill_the_end` |
| `content_height` and `measure` | Follow the width. | `lunatui-widgets/tests/markdown_view.rs::content_height_and_measure_follow_the_width` |
| Second render over a first | Nothing remains of the first. | `lunatui-widgets/tests/markdown_view.rs::a_second_render_leaves_nothing_of_the_first` |
| Tiny areas | No panic from zero up to six columns and four rows. | `lunatui-widgets/tests/markdown_view.rs::degenerate_areas_do_not_panic` |
| Following a link | Not supported. | `no test yet` |
| Agent reads the document | No role or action exists for it. | `no test yet` |

## Related

- [`paragraph.md`](paragraph.md): plain text.
- [`scrollbar.md`](scrollbar.md): a scroll indicator to pair with `content_height`.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/markdown_view.rs::tables_are_boxed_and_aligned`
- `lunatui-widgets/tests/markdown_view.rs::scrolling_moves_the_window_and_blank_rows_fill_the_end`
- `lunatui-widgets/tests/markdown_view.rs::a_second_render_leaves_nothing_of_the_first`
