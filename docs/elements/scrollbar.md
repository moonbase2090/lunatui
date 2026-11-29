# Scrollbar

A one-cell-wide or one-cell-high track whose thumb shows how much content is visible and where the viewport starts.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Scrollbar` |
| Crate | `lunatui-widgets` |
| Feature | Vertical is always on. Horizontal requires `scroll-view`. |
| Source | `lunatui-widgets/src/scrollbar.rs` |
| Role | none |
| Agent actions | none |
| State | none; the app supplies content length, viewport length and offset |
| Checked at | 0.1.46 |

## When to use

Use a scrollbar beside content you already scroll, such as a virtual list that only draws the visible rows. Use [ScrollView](scroll-view.md) to clip a child widget and lay out both bars automatically.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Scrollbar, Widget};

let total: usize = 100;
let page: usize = 12;
let mut first: usize = 0; // Keep this with the list.
// On a downward wheel step, scroll the list and give the bar the same offset.
first = (first + 1).min(total.saturating_sub(page));
Scrollbar::vertical(total, page, first).render(Rect::new(39, 0, 1, 12), cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `vertical` | Caller supplies lengths and offset in rows | Draw along the first column of the allocated area. |
| `horizontal` | Caller supplies lengths and offset in columns | Draw along the top row. Requires `scroll-view`. |
| `track_style` | Empty style | Style the track outside the thumb. |
| `thumb_style` | Empty style | Style the portion representing the viewport. |

## Appearance and states

A vertical track uses `│` and a solid `█` thumb. A horizontal track uses `─` and a heavier `━` thumb. The widget has no focus or pressed state. Supply colors through the two style builders.

## Layout

`measure` uses the full available length along the track and one cell across it. If either dimension is zero, both measured dimensions are zero. The track length comes from the drawing area; the viewport length comes from the constructor. Thumb length is the viewport's share of the content, rounded up to a whole cell and bounded by the track. For nonempty content and track, the thumb occupies at least one cell.

## Input and state

The application owns the offset and handles wheel, keyboard or pointer events. Update the content's first visible row or column, then construct the next bar from that same value. The drawn thumb stops at the end of the track when the supplied offset exceeds the last page; rendering does not write a corrected offset back to the application.

## Named control and agent

The scrollbar neither registers a control nor takes an action. If agents should scroll a list, expose a named application command that changes the list's offset, then redraw the content and indicator together.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Empty content or area | No track or thumb is drawn. | `lunatui-widgets/tests/scroll_view.rs::a_scrollbar_draws_nothing_without_room_or_content` |
| Content fits and a bar is drawn | The thumb fills the track. | `lunatui-widgets/tests/scroll_view.rs::always_draws_a_scrollbar_for_content_that_fits` |
| Track reaches the coordinate limit | Drawing stops at the last representable cell. | `lunatui-widgets/tests/scroll_view.rs::scrollbars_at_the_coordinate_edges_stop_at_the_last_cell` |

## Related

- [ScrollView and ScrollViewState](scroll-view.md)

## Verified by

- `lunatui-widgets/tests/scroll_view.rs::a_scrollbar_measures_one_cell_across_its_track`
- `lunatui-widgets/tests/scroll_view.rs::an_offset_scrolls_the_content_and_moves_both_thumbs`
