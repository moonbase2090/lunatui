# Paragraph and TextView

Plain text drawn row by row in one style, with optional word wrapping and a scroll offset. `TextView` is the same text with a wrap cache kept between frames.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Paragraph`, `lunatui_widgets::TextView`, `lunatui_widgets::TextWrap` |
| Crate | `lunatui-widgets` |
| Feature | always on |
| Source | `lunatui-widgets/src/paragraph.rs` |
| Role | none |
| Agent actions | none |
| State | none; the application owns the scroll offset |
| Checked at | 0.1.49 |

## When to use

Use `Paragraph` for a short text that is drawn once per frame: a label, a message, a help line. Use `TextView` when the text is long and the area width rarely changes, so the wrapped rows can be reused between frames. Neither parses markup. For Markdown, use [`markdown-view.md`](markdown-view.md). For large letters, use [`big-text.md`](big-text.md). For a text field that edits, use [`text-input.md`](text-input.md) or [`text-area.md`](text-area.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Paragraph, TextWrap, Widget};

let paragraph = Paragraph::new("one two three four")
    .wrap(TextWrap { trim: true })
    .scroll((0, 0));
paragraph.render(Rect::new(0, 0, 8, 3), &mut cx);
```

The text is `&str` or `String`. It is copied into the widget.

## Construction

`Paragraph`:

| Method | Default | Effect |
|---|---|---|
| `new` | no wrap, scroll `(0, 0)`, `Style::new()` | A paragraph of the text. |
| `wrap` | no wrapping | Wraps lines at the area width. `TextWrap { trim: true }` trims leading whitespace on continuation rows. |
| `scroll` | `(0, 0)` | The first visible row and the number of columns to skip, as `(rows, columns)`. |
| `style` | `Style::new()` | The style of every glyph. |
| `text` | | Returns the text. |

`TextView` takes the same builders: `new`, `wrap`, `scroll` and `style`. It adds `cache_mut`, which gives mutable access to its `WrapCache` for a benchmark, and `render`, which takes `&mut self` so it can update the cache.

## Appearance and states

The text is drawn in the one `style` you give. The widget has no focus, hover or disabled look and does not read the theme: with the default `Style::new()` the text takes whatever the frame draws by default. Pass a style from your tokens to colour it.

## Layout

Without `wrap`, each line of the text is one row, cut at the right edge of the area. With `wrap`, a line is broken at spaces, and a word longer than the width is broken inside the word. A break space stays at the end of the row it follows when it fits in the width; with `trim` on, a separator that falls past the width is dropped. A newline always starts a row.

The vertical scroll skips that many rows from the top of the laid-out text. The horizontal scroll skips that many columns from the left of every row. A wide character that straddles the offset is kept whole, so the row can start at its first cell. A wide character that does not fit at the right edge is left out and its cell keeps what was there.

`measure` returns the available width and the number of rows the text takes at that width, never more than the available height. An empty text is one row. An area with no width or no height measures as `0 x 0` and draws nothing.

`render` writes only the cells the text covers. Cells to the right of a short row, and rows below the text, keep what was in the frame before. Clear or fill the area first when it is reused.

## Input and state

`Paragraph` and `TextView` take no events and keep no state. The application owns the scroll offset, changes it on its own keys, and passes it in each frame. `TextView` keeps only its wrap cache, which it refreshes when the text, the width or the wrap setting changes.

## Named control and agent

`Paragraph` and `TextView` have no accessibility role and no agent action. An application that wants an agent to read the text passes the same string to the agent through its own snapshot or puts it in a labelled control. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Wrapped line | Matches ratatui's wrapping with `trim` on. | `lunatui-widgets/tests/paragraph_ratatui.rs::wrapped_log_line_matches_ratatui` |
| Word longer than the width | Broken inside the word. | `lunatui-widgets/tests/paragraph_ratatui.rs::overlong_word_wrap_matches_ratatui` |
| No `wrap` | One row per line, cut at the right edge. | `no test yet` |
| Vertical scroll | The first visible row moves down by that many rows. | `no test yet` |
| Horizontal scroll over a wide character | The whole character is kept. | `no test yet` |
| Rows past the end of the text | Left as they were. | `no test yet` |
| `measure` | Width is the available width; height is the wrapped row count, at most the available height. | `no test yet` |
| `TextView` | Rows come from the cache and match `Paragraph`. | `no test yet` |
| `trim: false` | Leading whitespace on continuation rows is kept. | `no test yet` |
| Agent reads the text | No role or action exists for it. | `no test yet` |

## Related

- [`markdown-view.md`](markdown-view.md): formatted text.
- [`big-text.md`](big-text.md): large text.
- [`text-area.md`](text-area.md): an editable text.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/paragraph_ratatui.rs::wrapped_log_line_matches_ratatui`
- `lunatui-widgets/tests/paragraph_ratatui.rs::overlong_word_wrap_matches_ratatui`
