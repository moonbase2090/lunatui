# Breadcrumbs

A path of clickable segments on one row, such as `Home › Projects › lunatui › src`. When the path is wider than the area, the middle collapses to `…`.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Breadcrumbs` |
| Crate | `lunatui-widgets` |
| Feature | always on |
| Source | `lunatui-widgets/src/breadcrumbs.rs` |
| Role | none |
| Agent actions | none |
| State | none; the application keeps the path and the hovered segment |
| Checked at | 0.1.51 |

## When to use

Use `Breadcrumbs` to show where the person is in a hierarchy and let them jump up it: a folder path, a settings trail. For switching between sibling views, use [`tabs.md`](tabs.md). For a menu of commands, use a menu.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Breadcrumbs, Widget};

let crumbs = Breadcrumbs::new(["Home", "Projects", "lunatui", "src"]);
let area = Rect::new(0, 0, 30, 1);
crumbs.render(area, &mut cx);

// Which segment did a click land on?
let hit = crumbs
    .segment_areas(area)
    .into_iter()
    .find(|(_, rect)| column >= rect.x && column < rect.x + rect.width);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | separator ` › `, no styles, nothing hovered | A path with the segments in order, root first. |
| `separator` | ` › ` | The text between segments. |
| `style` | `Style::new()` | The style of every segment except the last, and of the collapsed `…`. |
| `current_style` | `Style::new()` | The style of the last segment, the place the path ends. |
| `separator_style` | `Style::new()` | The style of the separators. |
| `hover` | none | A style laid over the segment at an index while the pointer is on it. An index that is not a shown segment changes nothing. |
| `segment_areas` | | Where each shown segment sits in an area, as `(index, rect)` pairs in path order, for hit testing. Collapsed segments and the `…` that stands for them have no entry. A single remaining segment that had to be cut covers the cells that show. |

## Appearance and states

The row is cleared first, then drawn left to right: segments in `style`, the last one in `current_style`, and the separators in `separator_style`. The collapsed `…` takes the segment style. A hovered segment gets the hover style laid over its own, including the last segment. Hovering the index of a collapsed segment changes nothing. A redraw clears what was in the row.

## Layout

The widget is one row: `measure` returns the available width and one row, and an empty area draws and reports nothing. When the path is wider than the area, the middle collapses to `…`: the first segment and as many of the last ones as fit stay. Two segments collapse to the last. When even the last segment does not fit, it is cut with `…`. Wide characters count by display width, and a custom separator is used everywhere.

## Input and state

`Breadcrumbs` takes no events and keeps no state. The application passes the path each frame, finds the clicked segment with `segment_areas`, and passes the pointer's segment to `hover`. A click on segment `index` means the application navigates to the path up to and including that segment.

## Named control and agent

`Breadcrumbs` has no accessibility role and no agent action, so an agent cannot read or click its segments through `Agent::act`. An application that needs it can register its own `Button` controls from `segment_areas`, for example with `NamedControl`. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Collapsing | A path that fits is drawn in full. | `lunatui-widgets/tests/breadcrumbs.rs::a_path_that_fits_is_drawn_in_full` |
| Collapsing | A path one cell too wide collapses its middle. | `lunatui-widgets/tests/breadcrumbs.rs::a_path_one_cell_too_wide_collapses_its_middle` |
| Collapsing | The collapse keeps fewer trailing segments as the room shrinks. | `lunatui-widgets/tests/breadcrumbs.rs::the_collapse_keeps_fewer_trailing_segments_as_the_room_shrinks` |
| Collapsing | The last segment alone is cut with an ellipsis when it still does not fit. | `lunatui-widgets/tests/breadcrumbs.rs::the_last_segment_alone_is_cut_with_an_ellipsis_when_it_still_does_not_fit` |
| Collapsing | Two segments collapse to the last. | `lunatui-widgets/tests/breadcrumbs.rs::two_segments_collapse_to_the_last` |
| Behavior | One segment and no segments. | `lunatui-widgets/tests/breadcrumbs.rs::one_segment_and_no_segments` |
| Layout | A custom separator is used everywhere. | `lunatui-widgets/tests/breadcrumbs.rs::a_custom_separator_is_used_everywhere` |
| Layout | Wide characters count by display width. | `lunatui-widgets/tests/breadcrumbs.rs::wide_characters_count_by_display_width` |
| Hit testing | Segment areas follow the drawn cells. | `lunatui-widgets/tests/breadcrumbs.rs::segment_areas_follow_the_drawn_cells` |
| Hit testing | Collapsed segments have no area and the rest keep their indexes. | `lunatui-widgets/tests/breadcrumbs.rs::collapsed_segments_have_no_area_and_the_rest_keep_their_indexes` |
| Collapsing | A cut last segment covers the cells that show. | `lunatui-widgets/tests/breadcrumbs.rs::a_cut_last_segment_covers_the_cells_that_show` |
| Hit testing | Empty areas draw and report nothing. | `lunatui-widgets/tests/breadcrumbs.rs::empty_areas_draw_and_report_nothing` |
| Styles | Styles go to segments the last segment and separators. | `lunatui-widgets/tests/breadcrumbs.rs::styles_go_to_segments_the_last_segment_and_separators` |
| Styles | The collapsed ellipsis takes the segment style. | `lunatui-widgets/tests/breadcrumbs.rs::the_collapsed_ellipsis_takes_the_segment_style` |
| Hover | Hover lays its style over one segment only. | `lunatui-widgets/tests/breadcrumbs.rs::hover_lays_its_style_over_one_segment_only` |
| Hover | Hovering the last segment and a collapsed one. | `lunatui-widgets/tests/breadcrumbs.rs::hovering_the_last_segment_and_a_collapsed_one` |
| Drawing | A redraw clears what was in the row. | `lunatui-widgets/tests/breadcrumbs.rs::a_redraw_clears_what_was_in_the_row` |
| Layout | Measure wants one row. | `lunatui-widgets/tests/breadcrumbs.rs::measure_wants_one_row` |
| Agent clicks a segment | No role or action exists for the widget. | `no test yet` |

## Related

- [`tabs.md`](tabs.md): sibling views.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/breadcrumbs.rs::a_path_one_cell_too_wide_collapses_its_middle`
- `lunatui-widgets/tests/breadcrumbs.rs::segment_areas_follow_the_drawn_cells`
