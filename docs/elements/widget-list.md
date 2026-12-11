# WidgetList and WidgetListState

A vertical list whose items are different widgets with different heights, and which scrolls row by row. The application keeps the scroll and selection state.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::WidgetList`, `lunatui_widgets::WidgetListState`, `lunatui_widgets::ItemArea` |
| Crate | `lunatui-widgets` |
| Feature | `widget-list` (on by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/widget_list.rs` |
| Role | none |
| Agent actions | none |
| State | `WidgetListState` |
| Checked at | 0.1.51 |

## When to use

Use `WidgetList` when each row is its own small layout (a card, a message, a form row) and heights differ. For uniform text rows with a selection, use `List`. For a table, use `DataTable`. For one tall child that scrolls, use `ScrollView`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{RenderCx, Widget, WidgetList, WidgetListState};

let list = WidgetList::new(
    heights.len(),
    |index, _width| heights[index],
    |index, area, selected, cx: &mut RenderCx<'_>| draw_card(index, area, selected, cx),
)
.state(state)
.scroll_padding(1);

state = list.scrolled(area);
list.render(area, &mut cx);
```

## Construction

`WidgetList`:

| Method | Default | Effect |
|---|---|---|
| `new` | | A list of `len` items with a height closure `(index, width) -> rows` and a draw closure `(index, area, selected, cx)`. |
| `style` | `Style::new()` | Style of the cells behind the items. |
| `highlight_style` | `Style::new()` | Style filled behind the selected item before it is drawn. |
| `state` | `WidgetListState::new()` | Scroll position and selection. |
| `scroll_padding` | `0` | Rows kept visible past the selected item when scrolling reveals it. |
| `scrolled` | | The state with `offset` and `skip` moved the least that puts the selected item in the area. Persist it. |
| `item_areas` | | Where each visible item sits, as `ItemArea` values, for hit testing. |

`WidgetListState` has public fields `selected`, `offset` and `skip`:

| Method | Effect |
|---|---|
| `new` | Nothing selected, scrolled to the top. |
| `select_next` | Selects the next item of `len`, or the first when none is selected; the last item stays selected. |
| `select_previous` | Selects the previous item, or the last when none is selected; the first item stays selected. |

`ItemArea` is `non_exhaustive` with public fields `index`, `rect` (the visible part), `skip` (rows cut off above) and `height` (the full height).

## Appearance and states

The area is filled with `style`. The selected item gets `highlight_style` filled behind every visible row of it before its draw closure runs. Cells an item leaves with the default background take the list or highlight background. The widget does not draw a scrollbar; add `Scrollbar` beside it if you want one.

## Layout

The height closure gets the area width, so items can wrap. The draw closure is given an area of exactly the item's height. An item cut by the top or bottom edge is drawn whole off-screen and clipped, so it scrolls row by row, and hit regions of controls inside it are clipped with it. A height of zero hides an item. An item taller than the area shows its top rows when selected. `measure` sums the item heights at the available width, up to the available rows.

## Input and state

The application owns `WidgetListState`. Move the selection with `select_next` and `select_previous`, call `scrolled` with the area to keep the selection on screen, and store the result. Use `item_areas` to map a click to an item. Out-of-range `selected` and `offset` values are clamped, and an empty list or empty area resets the state.

## Named control and agent

`WidgetList` has no accessibility role and no agent action of its own; the controls the draw closure paints keep theirs. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Stacking | Items of different heights stack and clear stale cells. | `lunatui-widgets/tests/widget_list.rs::items_of_different_heights_stack_and_clear_stale_cells` |
| Partial first item | Shows only its lower rows. | `lunatui-widgets/tests/widget_list.rs::a_partly_scrolled_first_item_shows_only_its_lower_rows` |
| Last item | Cut at the area bottom. | `lunatui-widgets/tests/widget_list.rs::the_last_visible_item_is_cut_at_the_area_bottom` |
| Select below | Scrolls the item fully into view. | `lunatui-widgets/tests/widget_list.rs::selecting_an_item_below_the_area_scrolls_it_fully_into_view` |
| Select above | Scrolls to the item's first row. | `lunatui-widgets/tests/widget_list.rs::selecting_an_item_above_the_area_scrolls_to_its_first_row` |
| Already visible | Does not move the scroll. | `lunatui-widgets/tests/widget_list.rs::a_selected_item_already_in_view_does_not_move_the_scroll` |
| Taller than the area | Shows its top rows. | `lunatui-widgets/tests/widget_list.rs::an_item_taller_than_the_area_shows_its_top_rows` |
| Scroll padding | Reveals the next item before the selection reaches the edge. | `lunatui-widgets/tests/widget_list.rs::scroll_padding_reveals_the_next_item_before_the_selection_reaches_the_edge` |
| Highlight | Behind every row of the selected item, including a cut one. | `lunatui-widgets/tests/widget_list.rs::the_selected_item_gets_the_highlight_behind_every_one_of_its_rows` |
| Unselected cut item | Gets no highlight. | `lunatui-widgets/tests/widget_list.rs::an_unselected_item_cut_by_the_area_bottom_gets_no_highlight` |
| `item_areas` | Report the visible rect, skip and full height. | `lunatui-widgets/tests/widget_list.rs::item_areas_report_the_visible_rect_skip_and_full_height` |
| Zero height | Takes no rows. | `lunatui-widgets/tests/widget_list.rs::zero_height_items_take_no_rows` |
| Empty list or area | Draws nothing. | `lunatui-widgets/tests/widget_list.rs::empty_lists_and_empty_areas_draw_nothing` |
| Width | The height closure sees the area width. | `lunatui-widgets/tests/widget_list.rs::the_height_closure_sees_the_area_width` |
| State stepping | Clamps at the ends and starts from the edges. | `lunatui-widgets/tests/widget_list.rs::state_stepping_clamps_at_the_ends_and_starts_from_the_edges` |
| `measure` | Sums heights up to the available rows. | `lunatui-widgets/tests/widget_list.rs::measure_sums_item_heights_up_to_the_available_rows` |
| Padding above | Capped at half the area and never past what exists. | `lunatui-widgets/tests/widget_list.rs::padding_above_is_capped_at_half_the_area` |
| Index past the end | Selection and offset clamp to the last item. | `lunatui-widgets/tests/widget_list.rs::a_selection_and_offset_past_the_end_clamp_to_the_last_item` |
| Empty area | A zero width or height resets the state. | `lunatui-widgets/tests/widget_list.rs::a_zero_width_or_zero_height_area_resets_the_state` |
| Cut items | Drawn at their full height, then clipped. | `lunatui-widgets/tests/widget_list.rs::items_cut_by_an_edge_are_drawn_at_their_full_height` |
| Stepping at `usize::MAX` | Does not overflow. | `lunatui-widgets/tests/widget_list.rs::stepping_forward_from_the_largest_index_does_not_overflow` |

## Related

- [`list.md`](list.md): uniform rows.
- [`scroll-view.md`](scroll-view.md): one tall child that scrolls.
- [`scrollbar.md`](scrollbar.md): a bar to put beside the list.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/widget_list.rs::items_of_different_heights_stack_and_clear_stale_cells`
- `lunatui-widgets/tests/widget_list.rs::selecting_an_item_below_the_area_scrolls_it_fully_into_view`
- `lunatui-widgets/tests/widget_list.rs::item_areas_report_the_visible_rect_skip_and_full_height`
- `lunatui-widgets/tests/widget_list.rs::state_stepping_clamps_at_the_ends_and_starts_from_the_edges`
