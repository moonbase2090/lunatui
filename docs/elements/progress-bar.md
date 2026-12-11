# ProgressBar

A progress bar for a known share done, stacked colored segments, or work of unknown size, drawn as antialiased native bands with an eighth-block cell fallback.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::ProgressBar`, `lunatui_widgets::ProgressTone` |
| Crate | `lunatui-widgets` |
| Feature | `progress`, which is on by default because the default feature `pixel-progress` enables it, and is part of `all-widgets`; native bands need `pixel-progress` |
| Source | `lunatui-widgets/src/progress_bar.rs`, `lunatui-widgets/src/progress_bar/graphite.rs`, `lunatui-widgets/src/progress_bar/pixel.rs` |
| Role | none of its own; wrap it in a `NamedControl` with `AccessibilityRole::Meter` |
| Agent actions | none; an agent reads it |
| State | none; the application keeps the ratio or tick |
| Checked at | 0.1.50 |

## When to use

Use `ProgressBar` for work with a known amount, a split of several parts (for example passed, skipped and failed), or work with no known size. For an animation with no end in sight in one cell, use [`spinner.md`](spinner.md). For a value the person sets, use [`slider.md`](slider.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{ProgressBar, ProgressTone, Widget};

ProgressBar::new()
    .segment(0.5, ProgressTone::Ok)
    .segment(0.1, ProgressTone::Fail)
    .label("Tests")
    .show_percent(true)
    .render(Rect::new(0, 0, 40, 1), &mut cx);

// Work of unknown size, one tick per frame:
ProgressBar::new().indeterminate(tick).render(Rect::new(0, 1, 40, 1), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | empty, no label, no percentage, `Normal` state, native bands on | An empty bar. |
| `ratio` | | One accent segment of a share of the bar, replacing any segments. The ratio is clamped into 0 to 1 and NaN counts as zero. |
| `segment` | | Adds a segment of a share after the ones already there, in a `ProgressTone`. Negative and NaN amounts count as zero, and segments past the end are cut off. |
| `indeterminate` | | A block a quarter of the track wide that bounces from end to end, moving one eighth of a cell per tick. Replaces the segments. |
| `label` | none | Text before the bar, one cell away from it. |
| `show_percent` | `false` | Shows the filled share as a whole percentage after the bar. An indeterminate bar shows nothing. |
| `state` | `WidgetState::Normal` | Focused draws the label bold; disabled dims everything. |
| `style` | none | Draws the filled part in the style's foreground instead of theme colors. |
| `pixels` | `true` | Uses antialiased native bands when the frame supports them, and the smooth rounded bar in Graphite mode. Set it to `false` to keep eighth-block cells. Builds without `pixel-progress` use cells outside Graphite mode. |
| `percent` | | The filled share as a whole percentage, or `None` for an indeterminate bar. |
| `track_area` | | The cells the bar covers in an area: what is left of the width after the label and the widest percentage text. |

## Appearance and states

The filled part is drawn in the theme color of each segment's tone: `Accent`, `Ok`, `Warn` or `Fail`. The unfilled part is the raised surface color. The fill ends on an eighth of a cell, and a cell where two segments meet shows both colors (the first two when several edges fall in one cell). The label and percentage are `text.primary`. A disabled bar dims everything and a focused one draws the label bold. An explicit `style` replaces the segment colors.

In Graphite mode, when the sink takes pixels, the bar is a rounded track three eighths of a cell tall, centered in the area, with each segment drawn as a continuous fill that ends at its exact share. Segments are drawn longest first, so they meet in the order they were added. The label and percentage are proportional text, the label cut with an ellipsis to its cells and the percentage right aligned. The indeterminate block moves along the track in the same steps. A disabled bar mixes every fill halfway toward the track and draws its text in `text.muted`. The cells under the bar are blanked, and the label and track keep the same cells as in Cell mode.

## Layout

The bar fills every row of its area, with the label before it and the widest percentage text (` 100%`) after it taken from the width; `measure` returns the available width on one row. An empty area, and cells outside the area, draw nothing. A one-cell indeterminate bar is a single block.

## Input and state

`ProgressBar` takes no events and keeps no state. The application passes the ratio, the segments or the tick each frame. For an indeterminate bar, advance the tick once per frame; the block bounces off both ends.

## Named control and agent

Wrap `ProgressBar` in a `NamedControl` with `AccessibilityRole::Meter`. Its label is the control's name, so a bar with no label needs `.name()`. The share the segments fill is reported as a whole percent in the control's `range`, the same number `percent()` returns and the bar prints. The percent is the nearest one. A ratio that is exactly half-way between two percents in binary takes the lower one (0.125 is 12); a decimal half-way value such as 0.025 is stored a little above or below the half-way point and rounds by that (0.025 is 3). A `LineGauge` stores an `f32` and a bar an `f64`, so the same decimal can read differently on the two (0.045 is 4 on the bar and 5 on the gauge). An indeterminate bar has no reading, so its `range` is empty. The bar takes no action. See [named controls](../named-controls.md).

What a person sees, and what an agent reads:

| Human sees | Agent reads | Result | Test |
|---|---|---|---|
| The percent printed after the bar and the filled part of the track | the control's `range`: `min` 0, `max` 100, `now` the percent | The reading equals the percent shown. | `lunatui-widgets/tests/agent_read_gauges.rs::a_progress_bar_reading_follows_the_percent_it_prints_and_none_when_it_sweeps` |
| The value change as the application moves it | a snapshot or `Subscription` | A new reading is a change. | `no test yet` |
| Focus, activate, set a value | none | A gauge has no input, so `act` with `scroll` is refused for the bar as for the line gauge. | `lunatui-widgets/tests/agent_read_gauges.rs::an_agent_reads_the_text_big_text_draws_and_has_no_action_to_take` |


## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Graphite layout | Label, track and percentage are drawn in the cells they take in Cell mode. | `lunatui-widgets/tests/graphite_widgets.rs::a_graphite_progress_bar_draws_label_track_and_percent_in_the_same_cells` |
| Graphite segments | Segments meet in order and the indeterminate block moves. | `lunatui-widgets/tests/graphite_widgets.rs::graphite_progress_segments_meet_in_order_and_an_indeterminate_block_moves` |
| Graphite disabled | A disabled bar is dimmed halfway toward its track. | `lunatui-widgets/tests/graphite_widgets.rs::a_disabled_graphite_progress_bar_is_dimmed_toward_its_track` |
| Cell output | Cell mode, a declining sink and `pixels(false)` draw the cells unchanged. | `lunatui-widgets/tests/graphite_widgets.rs::a_progress_bar_draws_the_cell_mode_cells_when_pixels_are_not_shown` |
| Fill | A ratio fills whole cells from the left. | `lunatui-widgets/tests/progress_bar.rs::a_ratio_fills_whole_cells_from_the_left` |
| Fill | The fill ends on an eighth of a cell. | `lunatui-widgets/tests/progress_bar.rs::the_fill_ends_on_an_eighth_of_a_cell` |
| Fill | Ratios are clamped and nan counts as zero. | `lunatui-widgets/tests/progress_bar.rs::ratios_are_clamped_and_nan_counts_as_zero` |
| Segments | Stacked segments follow each other and share the cell where they meet. | `lunatui-widgets/tests/progress_bar.rs::stacked_segments_follow_each_other_and_share_the_cell_where_they_meet` |
| Segments | Segments past the end are cut off and bad amounts count as zero. | `lunatui-widgets/tests/progress_bar.rs::segments_past_the_end_are_cut_off_and_bad_amounts_count_as_zero` |
| Fill | A new ratio replaces segments and segments replace a ratio mode. | `lunatui-widgets/tests/progress_bar.rs::a_new_ratio_replaces_segments_and_segments_replace_a_ratio_mode` |
| Indeterminate | An indeterminate bar slides a quarter wide block along the track. | `lunatui-widgets/tests/progress_bar.rs::an_indeterminate_bar_slides_a_quarter_wide_block_along_the_track` |
| Indeterminate | The indeterminate block bounces off both ends. | `lunatui-widgets/tests/progress_bar.rs::the_indeterminate_block_bounces_off_both_ends` |
| Indeterminate | A one cell indeterminate bar is a single block. | `lunatui-widgets/tests/progress_bar.rs::a_one_cell_indeterminate_bar_is_a_single_block` |
| Indeterminate | The percentage is the filled share and absent when indeterminate. | `lunatui-widgets/tests/progress_bar.rs::the_percentage_is_the_filled_share_and_absent_when_indeterminate` |
| Percentage | A label comes before the track and the percentage after it. | `lunatui-widgets/tests/progress_bar.rs::a_label_comes_before_the_track_and_the_percentage_after_it` |
| Percentage | The track area leaves room for the label and the widest percentage. | `lunatui-widgets/tests/progress_bar.rs::the_track_area_leaves_room_for_the_label_and_the_widest_percentage` |
| Fill | The bar fills every row of its area. | `lunatui-widgets/tests/progress_bar.rs::the_bar_fills_every_row_of_its_area` |
| Colors | Colors follow the theme and a disabled bar is dimmed. | `lunatui-widgets/tests/progress_bar.rs::colors_follow_the_theme_and_a_disabled_bar_is_dimmed` |
| Segments | An explicit style replaces the segment colors. | `lunatui-widgets/tests/progress_bar.rs::an_explicit_style_replaces_the_segment_colors` |
| Layout | Nothing is drawn for empty areas or outside the area. | `lunatui-widgets/tests/progress_bar.rs::nothing_is_drawn_for_empty_areas_or_outside_the_area` |
| Layout | Measure is the width on one row. | `lunatui-widgets/tests/progress_bar.rs::measure_is_the_width_on_one_row` |
| Segments | A cell with several segment edges shows the first two colors. | `lunatui-widgets/tests/progress_bar.rs::a_cell_with_several_segment_edges_shows_the_first_two_colors` |
| Native bands | A fractional boundary is antialiased and repeated on every row. | `lunatui-widgets/tests/pixel_progress.rs::fractional_boundary_is_antialiased_and_repeated_on_every_row` |
| Native bands, disabled | A disabled bar dims every semantic color. | `lunatui-widgets/tests/pixel_progress.rs::focused_changes_only_text_and_disabled_dims_every_semantic_color` |
| Native bands, explicit style | Uses only the filled foreground. | `lunatui-widgets/tests/pixel_progress.rs::explicit_style_uses_only_filled_foreground` |
| Agent reads progress | No role or action exists for it. | `no test yet` |

## Related

- [`spinner.md`](spinner.md): an animation with no known end.
- [`slider.md`](slider.md): a value the person sets.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/progress_bar.rs::a_ratio_fills_whole_cells_from_the_left`
- `lunatui-widgets/tests/progress_bar.rs::stacked_segments_follow_each_other_and_share_the_cell_where_they_meet`
- `lunatui-widgets/tests/graphite_widgets.rs::a_graphite_progress_bar_draws_label_track_and_percent_in_the_same_cells`
- `lunatui-widgets/tests/graphite_widgets.rs::graphite_progress_segments_meet_in_order_and_an_indeterminate_block_moves`
- `lunatui-widgets/tests/graphite_widgets.rs::a_disabled_graphite_progress_bar_is_dimmed_toward_its_track`
- `lunatui-widgets/tests/graphite_widgets.rs::a_progress_bar_draws_the_cell_mode_cells_when_pixels_are_not_shown`
- `lunatui-widgets/tests/agent_read_gauges.rs::a_progress_bar_reading_follows_the_percent_it_prints_and_none_when_it_sweeps`
- `lunatui-widgets/tests/agent_read_gauges.rs::an_agent_reads_the_same_reading_a_person_sees_as_the_gauges_fill`
