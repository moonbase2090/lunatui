# Timeline

A scrollable time axis of labeled lanes holding spans and milestones, as in a Gantt chart. The application owns the data, the visible window, the first lane and the selection.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Timeline`, `lunatui_widgets::TimelineLane`, `lunatui_widgets::TimelineItem`, `lunatui_widgets::TimelineItemId`, `lunatui_widgets::TimelineTick`, `lunatui_widgets::TimelineView`, `lunatui_widgets::TimelineStatus` |
| Crate | `lunatui-widgets` |
| Feature | `timeline` (off by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/timeline.rs` |
| Role | none |
| Agent actions | none |
| State | `TimelineView` for the window; the application owns the selection and the first lane |
| Checked at | 0.1.51 |

## When to use

Use `Timeline` for work or events laid out over time: a release schedule, a deploy history, build stages. Times are plain `i64` values in whatever unit the application uses. For a series of numbers, use [`sparkline.md`](sparkline.md). For a grid of intensities, use [`heatmap.md`](heatmap.md). For rows of text with columns, use [`table.md`](table.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Timeline, TimelineItem, TimelineItemId, TimelineLane, TimelineView, Widget};

let items = [TimelineItem::span(0, 50).label("build"), TimelineItem::milestone(75)];
let lanes = [TimelineLane::new("", &items)];
let timeline = Timeline::new(&lanes).view(TimelineView::new(0, 100));
let area = Rect::new(0, 0, 20, 1);
timeline.render(area, &mut cx);

// Pointer: which item is under this cell?
let hit = timeline.item_at(area, column, row);
```

## Construction

`Timeline`:

| Method | Default | Effect |
|---|---|---|
| `new` | window `0..100`, no ticks, first lane at the top, no now marker, nothing selected, `Normal` | A timeline over the lanes. |
| `ticks` | none | Reserves a two-row axis header and labels it at the tick times. |
| `view` | `0..100` | The visible time window. |
| `lane_offset` | `0` | The first visible lane, for vertical scrolling. An offset past the end shows no lanes. |
| `now` | none | Marks the current time. A time outside the window draws nothing. |
| `selected` | none | A logical item the application owns. A position outside the lanes is ignored. |
| `state` | `WidgetState::Normal` | `Focused` or `Disabled` presentation, without changing selection. |
| `bounds` | | Returns the earliest start and latest end over every item, or `None`. Use it to bound panning. |
| `x_at` | | The terminal column that draws a time, or `None` outside the window or area. |
| `time_at` | | The time at the left edge of a column, rounded down, or `None` outside the lane area. |
| `item_at` | | The topmost item drawn at a cell, or `None`. |

Data types:

| Type and method | Effect |
|---|---|
| `TimelineLane::new` | A label and a slice of items. |
| `TimelineItem::span` | A span over `start..end`; reversed bounds are sorted. |
| `TimelineItem::milestone` | A point in time. |
| `TimelineItem::label` | The text drawn in a span or to the right of a milestone. |
| `TimelineItem::progress` | The finished share of a span, as a percent; above 100 finishes it. |
| `TimelineItem::status` | `TimelineStatus::Planned` (default), `Done`, `AtRisk` or `Blocked`. |
| `TimelineTick::new` | A label at a time. Ticks are expected in ascending order. |

`TimelineItemId` has two public fields, `lane` and `item`, both zero based. `TimelineStatus` and `TimelineTick` are `non_exhaustive`; keep a wildcard arm and use `..` when destructuring.

## Appearance and states

A span is filled with its status color, with the label inside it: `Accent` for planned, `Ok` for done, `Warn` for at risk, `Fail` for blocked. With progress, the finished share keeps the status color and the rest is the track. Without progress, a planned span has not started and is all track; done, at-risk and blocked spans are solid. A milestone is a `◆` with its label to the right. Items draw in slice order, so a later item covers an earlier one where they overlap.

With ticks, a two-row header shows each label at its time and an axis rule with `┬` marks. `now` draws a `▼` on the rule and `┊` through empty lane cells. Selection makes the item bold and underlined; when focused, the selected lane's label is in the focus color. A disabled timeline draws dimmed `░` swatches and no selection.

## Layout

Lane labels take a gutter as wide as the longest label plus one column. The rest of the width is the time axis, `view` mapped onto it. A span shorter than a column keeps one cell, and a partial column rounds outward. Spans clip at the window's edges, and items wholly outside the window are hidden. `measure` returns the available width and one row per lane after the offset plus two for a header, clamped to the available size, and `0 x 0` with no lanes. `x_at`, `time_at` and `item_at` use the same layout as `render`.

`TimelineView` is the window: `new` sorts reversed bounds and makes a zero-length window one unit long; `start`, `end` and `len` read it; `is_empty` is always false; `pan` moves it; `zoom_in` halves and `zoom_out` doubles it around the center; `reveal` pans the least distance that brings a range into view. These return a new view and saturate at the `i64` range.

## Input and state

`Timeline` takes no events. The application keeps a `TimelineView`, the first lane and the selected `TimelineItemId`, changes them on its own keys, and passes them each frame. It uses `bounds` to stop panning, `reveal` to follow the selection, and `item_at`, `x_at` and `time_at` to turn a pointer into an item or a time.

## Named control and agent

`Timeline` has no accessibility role and no agent action. An application that wants an agent to pick an item exposes that choice through its own controls. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Span with a status | Filled in the status color with its label. | `lunatui-widgets/tests/timeline.rs::spans_fill_their_columns_with_the_status_color_and_label` |
| Each status | Uses its own token. | `lunatui-widgets/tests/timeline.rs::each_status_uses_its_semantic_token` |
| Progress | Splits a span into finished and track columns. | `lunatui-widgets/tests/timeline.rs::progress_splits_a_span_into_finished_and_track_columns` |
| Planned without progress | All track; other statuses solid. | `lunatui-widgets/tests/timeline.rs::planned_spans_without_progress_are_all_track_and_others_are_solid` |
| Progress over 100 | Finishes the span. | `lunatui-widgets/tests/timeline.rs::progress_over_one_hundred_finishes_the_span` |
| Short spans | Keep one cell; partial columns round outward. | `lunatui-widgets/tests/timeline.rs::short_spans_keep_one_cell_and_partial_columns_round_outward` |
| Milestones | A diamond with the label to its right. | `lunatui-widgets/tests/timeline.rs::milestones_draw_a_diamond_with_the_label_to_its_right` |
| Milestone label at the edge | Clipped. | `lunatui-widgets/tests/timeline.rs::milestone_labels_clip_at_the_right_edge` |
| Lane labels | A gutter, clipped inside it. | `lunatui-widgets/tests/timeline.rs::lane_labels_take_a_gutter_and_clip_inside_it` |
| Ticks | Labels at their time, marks on the rule. | `lunatui-widgets/tests/timeline.rs::ticks_draw_labels_at_their_time_and_marks_on_the_rule` |
| `now` | Marks the rule and empty lane cells, not spans. | `lunatui-widgets/tests/timeline.rs::now_marks_the_rule_and_empty_lane_cells_but_not_spans` |
| `now` outside the window | Draws nothing. | `lunatui-widgets/tests/timeline.rs::now_outside_the_view_draws_nothing` |
| Panning | Moves items and clips spans at the edges. | `lunatui-widgets/tests/timeline.rs::panning_moves_items_and_clips_spans_at_the_view_edges` |
| Items outside the window | Hidden. | `lunatui-widgets/tests/timeline.rs::items_entirely_outside_the_view_are_hidden` |
| Selection | Underlines the item and colors the lane label when focused. | `lunatui-widgets/tests/timeline.rs::selection_underlines_the_item_and_focus_colors_its_lane_label` |
| Selected milestone | Underlined. | `lunatui-widgets/tests/timeline.rs::a_selected_milestone_is_underlined` |
| Disabled | Dim swatches; selection dropped. | `lunatui-widgets/tests/timeline.rs::disabled_timelines_use_dim_swatches_and_drop_selection` |
| `item_at` | Returns the topmost item; a milestone answers only on its glyph. | `lunatui-widgets/tests/timeline.rs::item_at_returns_the_topmost_item_and_milestones_only_on_their_glyph` |
| `x_at` and `time_at` | Share the render geometry. | `lunatui-widgets/tests/timeline.rs::x_at_and_time_at_share_the_render_geometry` |
| `lane_offset` | Scrolls lanes vertically. | `lunatui-widgets/tests/timeline.rs::lane_offset_scrolls_lanes_vertically` |
| Small areas | Rendering stays inside the area. | `lunatui-widgets/tests/timeline.rs::rendering_stays_inside_the_area` |
| `bounds` | Covers every item. | `lunatui-widgets/tests/timeline.rs::bounds_cover_every_item` |
| `measure` | Lanes plus header within the available size. | `lunatui-widgets/tests/timeline.rs::measure_reports_lanes_plus_header_within_the_available_size` |
| `TimelineView` | Pans, zooms and reveals. | `lunatui-widgets/tests/timeline.rs::view_pans_zooms_and_reveals` |
| Reveal a milestone at the exclusive end | Brought into view. | `lunatui-widgets/tests/timeline.rs::view_reveals_a_milestone_at_the_exclusive_end` |
| View arithmetic at the limits | Saturates. | `lunatui-widgets/tests/timeline.rs::view_arithmetic_saturates_at_the_time_range` |
| Agent picks an item | No role or action exists for it. | `no test yet` |

## Related

- [`heatmap.md`](heatmap.md): a grid of intensities.
- [`sparkline.md`](sparkline.md): a series of numbers.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/timeline.rs::spans_fill_their_columns_with_the_status_color_and_label`
- `lunatui-widgets/tests/timeline.rs::ticks_draw_labels_at_their_time_and_marks_on_the_rule`
- `lunatui-widgets/tests/timeline.rs::view_pans_zooms_and_reveals`
