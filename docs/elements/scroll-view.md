# ScrollView

A viewport onto a child widget with two-axis scrolling, optional scrollbars and a state object for paging.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::ScrollView`, `lunatui_widgets::ScrollViewState`, `lunatui_widgets::ScrollbarVisibility` |
| Crate | `lunatui-widgets` |
| Feature | `scroll-view` |
| Source | `lunatui-widgets/src/scroll_view.rs` |
| Role | none for the view; visible child controls keep their roles |
| Agent actions | none for the view |
| State | `ScrollViewState` |
| Checked at | 0.1.46 |

## When to use

Use a scroll view for a child with known content dimensions that needs to show a smaller window. For a large virtual data source, draw the visible range yourself and add a [Scrollbar](scrollbar.md). A scroll view renders its child onto an offscreen grid extending to the visible region's bottom-right corner.

## Quick start

```rust,ignore
use lunatui_core::{Rect, Size};
use lunatui_widgets::{Paragraph, ScrollView, ScrollViewState, Widget};

let area = Rect::new(0, 0, 8, 2);
let mut position = ScrollViewState::new(); // Keep between frames.
let view = ScrollView::new(Paragraph::new("one\ntwo\nthree\nfour"), Size::new(5, 4));
view.sync(area, &mut position);
// On Page Down:
position.page_down();
view.scroll(&position).render(area, cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | Top left; automatic bars on both axes | Construct the view with a child and its logical content size. For the state, start at the origin with unknown content and page sizes. |
| `scroll`, `offset` | (0, 0) | Copy the state's offsets or directly set the first visible content column and row. |
| `scrollbars` | `Automatic` | Set visibility on both axes to `Automatic`, `Always` or `Never`. |
| `vertical_scrollbar`, `horizontal_scrollbar` | `Automatic` | Set visibility independently for one axis. |
| `state` | Normal | Set the scrollbar appearance. |
| `track_style`, `thumb_style` | Theme | Override the corresponding scrollbar style. |

## Appearance and states

The track uses `Surface1`. The thumb uses `Accent` normally, `FocusRing` when focused and dim `TextPrimary` when disabled. Default styles preserve the sampled background. The child supplies its own appearance. Cells without a background show the surface beneath the view.

## Layout

`content_size` on the view gives the logical size passed to the constructor. `measure` clamps that size to the available space. `viewport` gives the remaining content rectangle after reserving the rightmost column and bottom row for visible bars. Reserving one bar can make the other necessary. A hidden bar leaves its axis scrollable. Rendering clips the child to the visible rectangle and clips and translates its registered controls into screen coordinates.

## Input and state

Map application input to state updates. Call `sync` with the current area before handling size-dependent commands, including after a resize. It records `content_size` and `page_size` on the state and clamps the offsets. Then pass that state to `scroll` before drawing.

- `with_offset` starts at a specified column and row. Read them through `offset` and change them together with `set_offset`.
- `scroll_up`, `scroll_down`, `scroll_left` and `scroll_right` move by the requested cell count.
- `page_up` and `page_down` retain one row of overlap when the page has room. Before the first sync, a page step is one row.
- `scroll_to_top` resets both axes. `scroll_to_bottom` requests the last vertical page, leaving the horizontal offset alone. `is_at_bottom` reports whether the last row is visible and returns true before sizes are known.

## Named control and agent

The view has no scroll action or named role of its own. A visible child control keeps its name, role and actions at its translated rectangle. To reach offscreen content, the app must first change the viewport and redraw. An app that offers an agent a paging command can route it through the same state methods as keyboard input.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Offset beyond the last page | Sync clamps the stored offsets. | `lunatui-widgets/tests/scroll_view.rs::sync_pulls_an_offset_back_into_range` |
| Bar consumes the last free row | The other axis can now need a bar. | `lunatui-widgets/tests/scroll_view.rs::a_horizontal_scrollbar_that_takes_the_last_row_brings_the_vertical_one` |
| Wide glyph clipped through the middle | The partial glyph becomes blank. | `lunatui-widgets/tests/scroll_view.rs::a_wide_glyph_cut_by_the_viewport_edge_becomes_blank` |

## Related

- [Scrollbar](scrollbar.md) for a standalone indicator
- [Named controls](../named-controls.md) for driving child controls

## Verified by

- `lunatui-widgets/tests/scroll_view.rs::sync_records_sizes_so_paging_stops_at_the_last_page`
- `lunatui-widgets/tests/scroll_view.rs::scrollbar_colors_follow_the_widget_state`
