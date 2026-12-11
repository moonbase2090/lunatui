# Slider

A one-row slider for a single value or a range: `━━━━╸──────`, with half-cell precision, an optional label and value text. The widget draws; the application owns the value.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Slider` |
| Crate | `lunatui-widgets` |
| Feature | `slider` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/slider.rs` |
| Role | none of its own; wrap it in a `NamedControl` with `AccessibilityRole::Slider` |
| Agent actions | `focus`, `set_value` |
| State | none; the application keeps an `f64` (or two, for a range) |
| Checked at | 0.1.51 |

## When to use

Use `Slider` for a value dragged or nudged along a track: volume, opacity, a price range. For a number typed with buttons, use `NumberInput`. For a choice among named options, use `Select` or a radio group.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Slider, Widget, WidgetState};

let slider = Slider::new(0.0, 100.0)
    .step(5.0)
    .value(volume)
    .label("Volume")
    .show_value(true, 0)
    .state(WidgetState::Focused);
let area = Rect::new(0, 0, 40, 1);
slider.render(area, &mut cx);

// A click or drag at `column`:
volume = slider.value_at(slider.track_area(area), column);
// The Right key:
volume = slider.nudge(volume, 1);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | value at the minimum, no step, no knob, no label, value text hidden, `Normal` state | A slider over `min..=max`. Bounds given the wrong way round are swapped and a NaN bound counts as zero. |
| `value` | the minimum | A single value, clamped into the bounds. A NaN value counts as the minimum. |
| `range` | none | A range between two values, in either order, clamped into the bounds. |
| `step` | none | Values snap to multiples of the step above the minimum. Zero, negative, infinite and NaN steps are ignored. |
| `knob` | `false` | Draws a `●` on the cell of each end of the filled part. |
| `label` | none | Text before the track, one cell away from it. |
| `show_value` | hidden, precision 0 | Shows the value (or `low–high` for a range) after the track, with the given decimals. |
| `state` | `WidgetState::Normal` | Focused uses the focus ring color for the knob and a bold label; disabled dims. |
| `style` | none | Draws everything in the given `Style` instead of theme tokens. |

## Appearance and states

The filled part of the track is `━` in the accent color, running from the minimum to the value, or between the two ends of a range. An end can sit on a half cell: `╸` or `╺`. The empty part is `─` in dimmed `text.primary`. The label and value text are `text.primary`. Focused, the knob is the `focus.ring` color and the label and knob are bold; disabled, the label, fill and knob are dimmed. An explicit `style` replaces all of these colors and the dim and bold attributes.

## Layout

The slider is one row and `measure` returns the available width. The label takes its width plus one cell before the track; the value text takes the width of the widest value after it. `track_area` gives the cells the track covers, empty when the label and value text leave no room. A narrow area clips the label and leaves no track. Nothing is drawn for an empty area.

## Input and state

The application keeps the value. These methods are the rules to apply in its key and pointer handling:

| Method | Effect |
|---|---|
| `value_at` | The value at a column of the track: the first cell is the minimum and the last the maximum, snapped to the step. Columns outside the track give the nearest end. |
| `value_at_across` | The value at a point inside a column, where `across` runs from 0.0 at the cell's left edge to 1.0 at its right, as a pointer event in pixels gives it. At the centre of a cell it equals `value_at`; between centres the value moves smoothly before it snaps. |
| `nudge` | The value a number of whole steps away (negative goes down), snapped and clamped. The default step is a hundredth of the span. |
| `track_area` | The cells the track covers in an area. |
| `thumb_areas` | The cell of each end of the filled part as `(index, rect)`: index 0 is the single value or the low end, index 1 the high end of a range. |

## Named control and agent

`Slider` has no role of its own. Wrap it in a `NamedControl` with the role `Slider` and a name, with an attached `HitMap`. See [named controls](../named-controls.md).

An agent may `focus` it or `set_value` it with a decimal text. The application takes the request with `Agent::take` and calls `act` with its `f64`: the text is parsed, clamped into the bounds and snapped to the step, like a click on the track. `act` returns `Outcome::Changed` when the value moved, `Outcome::Handled` when it was already there, and `Outcome::Ignored` for any other action or text that is not a finite number. `act` is not an `Act` implementation; lend it to `Request::apply` with `ActWith`. A slider drawn as a range has no `act`: the application sets its two values itself.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| The filled part runs from the minimum to the value | The filled part runs from the minimum to the value. | `lunatui-widgets/tests/slider.rs::the_filled_part_runs_from_the_minimum_to_the_value` |
| The end of the fill can sit on a half cell | The end of the fill can sit on a half cell. | `lunatui-widgets/tests/slider.rs::the_end_of_the_fill_can_sit_on_a_half_cell` |
| A range fills between its ends with half cells on either side | A range fills between its ends, with half cells on either side. | `lunatui-widgets/tests/slider.rs::a_range_fills_between_its_ends_with_half_cells_on_either_side` |
| Values are clamped and nan counts as the minimum | A value outside the bounds is clamped; NaN counts as the minimum. | `lunatui-widgets/tests/slider.rs::values_are_clamped_and_nan_counts_as_the_minimum` |
| Bounds the wrong way round are swapped and a flat span fills nothing | Bounds the wrong way round are swapped; a flat span fills nothing. | `lunatui-widgets/tests/slider.rs::bounds_the_wrong_way_round_are_swapped_and_a_flat_span_fills_nothing` |
| A knob marks the cell of each end | `knob` marks the cell of each end. | `lunatui-widgets/tests/slider.rs::a_knob_marks_the_cell_of_each_end` |
| A label comes before the track and the value after it | The label comes before the track and the value after it. | `lunatui-widgets/tests/slider.rs::a_label_comes_before_the_track_and_the_value_after_it` |
| The value text follows the precision and ranges show both ends | Value text follows the precision, and a range shows both ends. | `lunatui-widgets/tests/slider.rs::the_value_text_follows_the_precision_and_ranges_show_both_ends` |
| The track area leaves room for the label and the widest value | The track leaves room for the label and the widest value. | `lunatui-widgets/tests/slider.rs::the_track_area_leaves_room_for_the_label_and_the_widest_value` |
| Value at maps a column to a value across the track | `value_at` maps a column to a value across the track. | `lunatui-widgets/tests/slider.rs::value_at_maps_a_column_to_a_value_across_the_track` |
| Value at snaps to the step | `value_at` snaps to the step. | `lunatui-widgets/tests/slider.rs::value_at_snaps_to_the_step` |
| Nudge moves by whole steps and stays inside the bounds | `nudge` moves by whole steps and stays inside the bounds. | `lunatui-widgets/tests/slider.rs::nudge_moves_by_whole_steps_and_stays_inside_the_bounds` |
| Invalid steps are ignored | Zero, negative and NaN steps are ignored. | `lunatui-widgets/tests/slider.rs::invalid_steps_are_ignored` |
| Thumb areas are the cells of the ends | `thumb_areas` are the cells of the ends. | `lunatui-widgets/tests/slider.rs::thumb_areas_are_the_cells_of_the_ends` |
| Colors follow the state and the theme | Colors follow the state and the theme. | `lunatui-widgets/tests/slider.rs::colors_follow_the_state_and_the_theme` |
| A disabled slider dims the label the fill and the knob | A disabled slider dims the label, the fill and the knob. | `lunatui-widgets/tests/slider.rs::a_disabled_slider_dims_the_label_the_fill_and_the_knob` |
| An explicit style replaces the theme colors | An explicit style replaces the theme colors. | `lunatui-widgets/tests/slider.rs::an_explicit_style_replaces_the_theme_colors` |
| Nothing is drawn outside the area or for empty areas | Nothing is drawn outside the area or for an empty area. | `lunatui-widgets/tests/slider.rs::nothing_is_drawn_outside_the_area_or_for_empty_areas` |
| A narrow area clips the label and leaves no track | A narrow area clips the label and leaves no track. | `lunatui-widgets/tests/slider.rs::a_narrow_area_clips_the_label_and_leaves_no_track` |
| Measure is the width on one row | `measure` is the available width on one row. | `lunatui-widgets/tests/slider.rs::measure_is_the_width_on_one_row` |
| A range that starts above zero positions values from its minimum | A range that starts above zero positions values from its minimum. | `lunatui-widgets/tests/slider.rs::a_range_that_starts_above_zero_positions_values_from_its_minimum` |
| A range with both ends at the maximum keeps its thumbs on the last cell | A range with both ends at the maximum keeps its thumbs on the last cell. | `lunatui-widgets/tests/slider.rs::a_range_with_both_ends_at_the_maximum_keeps_its_thumbs_on_the_last_cell` |
| A label is not drawn into an empty area | A label is not drawn into an empty area. | `lunatui-widgets/tests/slider.rs::a_label_is_not_drawn_into_an_empty_area` |
| Value at across matches value at at cell centres and moves between them | `value_at_across` matches `value_at` at cell centres and moves smoothly between them. | `lunatui-widgets/tests/slider.rs::value_at_across_matches_value_at_at_cell_centres_and_moves_between_them` |
| Value at across gives the nearest end outside the track | `value_at_across` gives the nearest end outside the track. | `lunatui-widgets/tests/slider.rs::value_at_across_gives_the_nearest_end_outside_the_track` |
| Value at across snaps to the step | `value_at_across` snaps to the step. | `lunatui-widgets/tests/slider.rs::value_at_across_snaps_to_the_step` |
| Agent sets a value | The value is clamped and snapped; text that is not a number is ignored. | `lunatui-widgets/tests/agent_act_widgets.rs::an_agent_sets_a_slider_to_a_clamped_value_on_the_step` |

## Related

- [`number-input.md`](number-input.md): a typed number with buttons.
- [Named controls and agent actions](../named-controls.md): the `ActWith` table row for `Slider`.
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/agent_act_widgets.rs::an_agent_sets_a_slider_to_a_clamped_value_on_the_step`
