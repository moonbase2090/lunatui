# ColorPicker

A color picker: a saturation and value square beside a hue bar, with a swatch, the hex code and the numbers below.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::ColorPicker`, `lunatui_widgets::ColorPickerState`, `lunatui_widgets::ColorPickerFocus` |
| Crate | `lunatui-widgets` |
| Feature | `color-picker` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/color_picker.rs` |
| Role | none |
| Agent actions | none |
| State | `ColorPickerState` |
| Checked at | 0.1.49 |

## When to use

Use `ColorPicker` to let a person choose an RGB color by dragging in the square and bar, nudging with the keyboard, or typing a hex code. For a named theme choice from a short list, use `Select` or a radio group.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{ColorPicker, ColorPickerState, Widget, WidgetState};

let mut state = ColorPickerState::from_rgb(18, 171, 205);

// Keyboard: Tab-like focus change and arrow nudges.
state.next_focus();
state.nudge(0, 1);

// Pointer, with the area the picker was drawn in:
let area = Rect::new(0, 0, 20, 6);
state.pointer(4, 1, area);

ColorPicker::new()
    .view(&state)
    .state(WidgetState::Focused)
    .render(area, &mut cx);
let (red, green, blue) = state.rgb();
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | pure red, no state view, `Normal` state | A picker showing pure red. |
| `view` | none | Draws the color, focus and typed digits of a `ColorPickerState`. |
| `state` | `WidgetState::Normal` | Disabled dims everything. Focus within the picker comes from `ColorPickerState::focus` and shows only when the widget is `Focused`. |
| `square_area` | | The cells of the saturation and value square in an area, if any fit. |
| `hue_area` | | The cells of the hue bar in an area, if any fit. |
| `hex_area` | | The cells of the swatch and hex row in an area. |

## Appearance and states

The square and the bar are drawn with `▀` half blocks, two color samples per cell, so a picker four rows tall resolves eight steps of value. The square runs from white to the hue across and down to black; the bar runs from red to just short of red. The current color is marked with `●` in the square and `◂` beside the bar, and the mark has a contrasting color. The last row is a four-cell swatch of the color, `#RRGGBB`, and as much of `H`, `S` and `V` as fits. The part the keyboard moves is in the focus ring color, only when the widget is focused. A half-typed hex shows its digits with `_` for those still to come. Disabled dims every cell.

## Layout

The picker needs at least six columns and two rows; in less it draws what fits, and a narrow or short area leaves out the square and bar. A wide picker shows the value too. An area with no cells draws nothing. Any non-empty area draws as much of the swatch and hex row as fits: a one-cell area shows only the swatch cell, with no hex characters; tiny areas do not panic. It measures at most its natural size. Drawing allocates nothing.

## Input and state

The application keeps a `ColorPickerState`. The color is held as hue in degrees, saturation and value from zero to one, so dragging inside the square never changes the hue, even at a gray.

| Method | Effect |
|---|---|
| `ColorPickerState::new` | Pure red, the square focused. |
| `from_rgb` | A state showing the given red, green and blue. |
| `from_hsv` | A state showing a hue (wrapped into 0 up to 360), saturation and value (clamped; NaN counts as zero). |
| `set_hsv` | Shows the given hue, saturation and value, and drops any half-typed hex. |
| `set_rgb` | Shows the given color and drops any half-typed hex. A gray keeps the hue already chosen. |
| `rgb` | The color as red, green and blue. |
| `color` | The color as a cell color. |
| `hue` | Hue in degrees, from 0 up to but not including 360. |
| `saturation` | Saturation from zero to one. |
| `value` | Value (brightness) from zero to one. |
| `hex` | The color as `#RRGGBB` in uppercase ASCII. |
| `focus` | The part the keyboard moves: the square, the hue bar or the hex entry. |
| `set_focus` | Moves the keyboard to a part, dropping a half-typed hex when it leaves the entry. |
| `next_focus` | Moves to the next part: square, hue, hex, and round again. |
| `previous_focus` | Moves to the previous part. |
| `nudge` | Moves the focused part by columns and rows, right and down positive. On the square a step is one hundredth: columns change saturation, rows change value, and up makes it brighter. On the hue bar a step is one degree, either direction moves it, and it wraps. The hex entry does not move. |
| `is_editing` | Whether hex digits are being typed. |
| `typed` | The digits typed so far, without the `#`. |
| `type_digit` | Types one hex digit on the hex entry; anything else, and a seventh digit, is ignored. Returns whether it was taken. |
| `backspace` | Removes the last typed digit. Returns whether there was one. |
| `cancel_hex` | Drops the typed digits and shows the color again. |
| `commit_hex` | Applies the typed digits when they are three (`F80` for `FF8800`) or six. Returns whether a color was applied; otherwise the digits stay for more typing. |
| `pointer` | Sets the part under a point from a click or drag in a picker drawn in an area. A point inside the square or the hue bar sets that part and focuses it, and returns true. A point in the hex row focuses the hex entry and returns false. A point anywhere else changes nothing and returns false. A point outside the square or bar does not clamp to its edge, so a drag that leaves the square stops updating it; call `pointer` again with a point inside. |

## Named control and agent

`ColorPicker` has no accessibility role and no agent action today: no role takes a color, so an agent cannot drive it through `Agent::act`. An application that needs it can set the color itself from its own input, for example with `set_rgb`. See [named controls](../named-controls.md) for the roles that exist.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Color model | Rgb round trips through the state. | `lunatui-widgets/tests/color_picker.rs::rgb_round_trips_through_the_state` |
| Color model | Hsv of primaries and secondaries. | `lunatui-widgets/tests/color_picker.rs::hsv_of_primaries_and_secondaries` |
| Color model | A gray keeps the hue already chosen. | `lunatui-widgets/tests/color_picker.rs::a_gray_keeps_the_hue_already_chosen` |
| Hex entry | Hex is uppercase with a hash. | `lunatui-widgets/tests/color_picker.rs::hex_is_uppercase_with_a_hash` |
| Keyboard | Nudging the square moves saturation and value. | `lunatui-widgets/tests/color_picker.rs::nudging_the_square_moves_saturation_and_value` |
| Keyboard | Nudging the hue wraps in both directions. | `lunatui-widgets/tests/color_picker.rs::nudging_the_hue_wraps_in_both_directions` |
| Hex entry | The hex entry ignores nudges. | `lunatui-widgets/tests/color_picker.rs::the_hex_entry_ignores_nudges` |
| Hex entry | Focus cycles both ways and drops a half typed hex. | `lunatui-widgets/tests/color_picker.rs::focus_cycles_both_ways_and_drops_a_half_typed_hex` |
| Hex entry | Typing takes only hex digits on the entry and at most six. | `lunatui-widgets/tests/color_picker.rs::typing_takes_only_hex_digits_on_the_entry_and_at_most_six` |
| Hex entry | Backspace removes the last digit and ends editing when empty. | `lunatui-widgets/tests/color_picker.rs::backspace_removes_the_last_digit_and_ends_editing_when_empty` |
| Hex entry | Commit applies six digits and expands three. | `lunatui-widgets/tests/color_picker.rs::commit_applies_six_digits_and_expands_three` |
| Hex entry | Commit with the wrong digit count keeps the digits. | `lunatui-widgets/tests/color_picker.rs::commit_with_the_wrong_digit_count_keeps_the_digits` |
| Hex entry | The layout puts square bar and hex row apart. | `lunatui-widgets/tests/color_picker.rs::the_layout_puts_square_bar_and_hex_row_apart` |
| Layout | A narrow or short area leaves out the square and bar. | `lunatui-widgets/tests/color_picker.rs::a_narrow_or_short_area_leaves_out_the_square_and_bar` |
| Color model | The square runs white to the hue across and down to black. | `lunatui-widgets/tests/color_picker.rs::the_square_runs_white_to_the_hue_across_and_down_to_black` |
| Color model | The hue bar starts red and ends just short of red. | `lunatui-widgets/tests/color_picker.rs::the_hue_bar_starts_red_and_ends_just_short_of_red` |
| Pointer | The knob marks the color and the pointer marks the hue. | `lunatui-widgets/tests/color_picker.rs::the_knob_marks_the_color_and_the_pointer_marks_the_hue` |
| Appearance | The knob has a contrasting color. | `lunatui-widgets/tests/color_picker.rs::the_knob_has_a_contrasting_color` |
| Hex entry | The readout shows swatch hex and numbers. | `lunatui-widgets/tests/color_picker.rs::the_readout_shows_swatch_hex_and_numbers` |
| Layout | A wide picker shows value too. | `lunatui-widgets/tests/color_picker.rs::a_wide_picker_shows_value_too` |
| Hex entry | Typing shows digits and underscores. | `lunatui-widgets/tests/color_picker.rs::typing_shows_digits_and_underscores` |
| Focus | Only the focused part is in the focus ring color. | `lunatui-widgets/tests/color_picker.rs::only_the_focused_part_is_in_the_focus_ring_color` |
| Focus | An unfocused picker shows no focus ring. | `lunatui-widgets/tests/color_picker.rs::an_unfocused_picker_shows_no_focus_ring` |
| State | Disabled dims every cell it draws. | `lunatui-widgets/tests/color_picker.rs::disabled_dims_every_cell_it_draws` |
| Pointer | Clicking the square sets saturation and value from the corners. | `lunatui-widgets/tests/color_picker.rs::clicking_the_square_sets_saturation_and_value_from_the_corners` |
| Pointer | Clicking the bar sets the hue and focuses it. | `lunatui-widgets/tests/color_picker.rs::clicking_the_bar_sets_the_hue_and_focuses_it` |
| Pointer | Clicking the hex row focuses the entry without changing the color. | `lunatui-widgets/tests/color_picker.rs::clicking_the_hex_row_focuses_the_entry_without_changing_the_color` |
| Pointer | Clicks outside the picker change nothing. | `lunatui-widgets/tests/color_picker.rs::clicks_outside_the_picker_change_nothing` |
| Pointer | Pointer positions follow the area origin. | `lunatui-widgets/tests/color_picker.rs::pointer_positions_follow_the_area_origin` |
| Layout | A zero-sized area draws nothing; tiny areas do not panic. | `lunatui-widgets/tests/color_picker.rs::empty_and_tiny_areas_draw_nothing_and_do_not_panic` |
| Layout | A one-cell area draws only the swatch cell. | `no test yet` |
| Layout | It measures at most its natural size. | `lunatui-widgets/tests/color_picker.rs::it_measures_at_most_its_natural_size` |
| Color model | Hsv is clamped and the hue wraps. | `lunatui-widgets/tests/color_picker.rs::hsv_is_clamped_and_the_hue_wraps` |
| Color model | A hue just below zero wraps to zero not 360. | `lunatui-widgets/tests/color_picker.rs::a_hue_just_below_zero_wraps_to_zero_not_360` |
| Appearance | The knob ink counts the blue channel. | `lunatui-widgets/tests/color_picker.rs::the_knob_ink_counts_the_blue_channel` |
| Agent drives the picker | No role or action exists for it. | `no test yet` |

## Related

- [`slider.md`](slider.md): a single value along a track.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/color_picker.rs::rgb_round_trips_through_the_state`
- `lunatui-widgets/tests/color_picker.rs::clicking_the_square_sets_saturation_and_value_from_the_corners`
