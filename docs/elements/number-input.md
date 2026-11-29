# NumberInput

A one-row number field with minus and plus buttons, a range, a step and decimals. The widget draws; the application owns the value and the text being typed.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::NumberInput` |
| Crate | `lunatui-widgets` |
| Feature | `number-input` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/number_input.rs` |
| Role | none of its own; wrap it in a `NamedControl` with `AccessibilityRole::TextInput` |
| Agent actions | `focus`, `set_value` |
| State | none; the application keeps an `f64` and, while typing, a text and a caret |
| Checked at | 0.1.46 |

## When to use

Use `NumberInput` for a bounded number the person types or nudges: a count, a price, a port. For a value dragged along a track, use `Slider`. For free text, use `TextInput`. For a choice from named options, use `Select`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{NumberInput, Widget, WidgetState};

let input = NumberInput::new(count)
    .range(0.0, 20.0)
    .step(1.0)
    .state(WidgetState::Focused);
input.render(Rect::new(0, 0, 14, 1), &mut cx);

// Plus button or Up key:
count = input.nudge(1);
// Minus button or Down key:
count = input.nudge(-1);
```

`count` is the application's `f64`. Draw the plus and minus buttons' hit areas with `plus_area` and `minus_area`.

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | unbounded, step 1, no decimals, no prefix or suffix, `Normal` state | A field showing `value`. |
| `range` | `-inf..=inf` | Limits the value to `min..=max`. Bounds given backwards are put in order. |
| `step` | `1.0` | How far one `nudge` step moves the value. A step that is not a positive number counts as one. |
| `decimals` | `0` | Digits shown after the decimal point; the value is rounded to them. |
| `prefix` | none | Text before the number, such as a currency sign. |
| `suffix` | none | Text after the number, such as a unit. |
| `edit` | not editing | Shows the text being typed, with a caret before its `caret`th character, instead of the formatted value. |
| `state` | `WidgetState::Normal` | Focused draws the number in the accent color and bold; disabled dims everything. |
| `style` | none | Draws the text in the given `Style` instead of theme colors. |

## Appearance and states

The field is `surface.1` with the number in `text.primary`, right-aligned between the two buttons. Focused, the number is `accent` and bold. Disabled, everything is dimmed. While `edit` text cannot be committed, the text is drawn in `fail`, unless the state is disabled or an explicit `style` is supplied. A button that cannot move the value any further, because the value is at the bound, is dimmed (`at_min` and `at_max` report this). With `edit` set and the state `Focused`, an inverted caret is drawn at the caret position, counting the prefix; unfocused, no caret is drawn. An explicit `style` sets the text color and wins over the focused, fail and default colors; the dim and bold attributes still follow the state.

## Layout

The widget is one row high. The minus button, the field and the plus button split the area: each button is three cells wide, and below nine columns the buttons are left out and the field takes the whole width. `minus_area`, `plus_area` and `field_area` give the cells for hit testing, and are empty or narrow accordingly. Text that does not fit is clipped. `measure` returns the width of the longest of the minimum, the maximum and the value (formatted), plus the prefix, suffix, two cells of padding and the two buttons, capped at the available width.

## Input and state

The application keeps the value and the typed text. These methods are the rules it applies in key handling:

| Method | Effect |
|---|---|
| `nudge` | The value moved by a number of steps (negative to go down), rounded to the decimals and kept in the range. A value outside the range is pulled in first; a NaN counts as zero inside the range. |
| `format` | The value shown with this widget's decimals, clamped to the range, never as a negative zero. |
| `accepts` | Whether text could still become a number as the person types: it may be empty or end in a sign or a point. A minus sign needs a negative lower bound, a point needs decimals, digits after the point are limited to the decimals, and the text is limited to twenty bytes. |
| `parse` | The number in the text, rounded to the decimals and clamped, or `None` when the text is empty, only a sign or point, or not accepted. |
| `at_min` | Whether the value is at the lower bound. |
| `at_max` | Whether the value is at the upper bound. |
| `minus_area` | The cells of the minus button in an area. |
| `plus_area` | The cells of the plus button in an area. |
| `field_area` | The cells of the number field in an area. |

## Named control and agent

`NumberInput` has no role of its own. Wrap it in a `NamedControl` with the role `TextInput` and a name, with an attached `HitMap`. See [named controls](../named-controls.md).

An agent may `focus` the control or `set_value` it with a decimal text. The application takes the request with `Agent::take` and calls `act` on the field with its `f64`: the text goes through `parse`, so it is held to the same rules as typing, rounded and clamped. `act` returns `Outcome::Changed` when the value moved, `Outcome::Handled` when it was already there, and `Outcome::Ignored` for any other action or text the field does not accept, such as a negative number when the lower bound is zero, or `12abc`. `act` is not an `Act` implementation, because the value is a plain `f64`; lend it to `Request::apply` with `ActWith`.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Value right-aligned | Between the buttons, as the area allows. | `lunatui-widgets/tests/number_input.rs::the_value_is_right_aligned_between_the_buttons` |
| Decimals, prefix, suffix | They surround the number. | `lunatui-widgets/tests/number_input.rs::decimals_prefix_and_suffix_surround_the_number` |
| Negative value that rounds to zero | Shown without a sign. | `lunatui-widgets/tests/number_input.rs::a_negative_value_that_rounds_to_zero_shows_no_sign` |
| `format` | Rounds and clamps. | `lunatui-widgets/tests/number_input.rs::format_rounds_and_clamps_to_the_range` |
| `nudge` | Moves by steps and stays in range. | `lunatui-widgets/tests/number_input.rs::nudge_moves_by_steps_and_stays_inside_the_range` |
| Decimal steps | Decimal steps do not drift. | `lunatui-widgets/tests/number_input.rs::nudge_does_not_drift_on_decimal_steps` |
| Value outside the range | `nudge` pulls it back in. | `lunatui-widgets/tests/number_input.rs::nudge_pulls_an_out_of_range_value_back_in` |
| NaN value | Counts as zero inside the range. | `lunatui-widgets/tests/number_input.rs::a_nan_value_counts_as_zero_inside_the_range` |
| Bad step, backwards range | A bad step counts as one; the range is put in order. | `lunatui-widgets/tests/number_input.rs::a_bad_step_counts_as_one_and_a_backwards_range_is_put_in_order` |
| Partial text while typing | `accepts` allows an empty text, a sign or a trailing point. | `lunatui-widgets/tests/number_input.rs::accepts_allows_partial_entries_while_typing` |
| Sign and point | A sign needs a negative bound; a point needs decimals. | `lunatui-widgets/tests/number_input.rs::accepts_needs_a_negative_bound_for_a_sign_and_decimals_for_a_point` |
| Long text | `accepts` rejects text over the length limit. | `lunatui-widgets/tests/number_input.rs::accepts_limits_the_length_of_the_text` |
| `parse` | Reads, rounds and clamps. | `lunatui-widgets/tests/number_input.rs::parse_reads_a_number_rounds_it_and_clamps_it` |
| `parse` of text with no digits or bad characters | `None`. | `lunatui-widgets/tests/number_input.rs::parse_rejects_text_without_digits_or_with_bad_characters` |
| Value at a bound | The matching button is spent and dimmed. | `lunatui-widgets/tests/number_input.rs::the_bounds_report_when_a_button_is_spent` |
| Buttons and field | Split the area. | `lunatui-widgets/tests/number_input.rs::the_buttons_and_field_split_the_area` |
| Under nine columns | The buttons are dropped. | `lunatui-widgets/tests/number_input.rs::narrow_areas_drop_the_buttons` |
| Editing | The typed text and an inverted caret, only when focused. | `lunatui-widgets/tests/number_input.rs::editing_shows_the_typed_text_and_an_inverted_caret_when_focused` |
| Caret at the end | Sits on a blank cell after the text. | `lunatui-widgets/tests/number_input.rs::the_caret_at_the_end_sits_on_a_blank_cell_after_the_text` |
| Prefix and caret | The caret counts the prefix. | `lunatui-widgets/tests/number_input.rs::the_caret_counts_the_prefix_and_is_not_drawn_unfocused` |
| Text that cannot be committed | Drawn in the fail color. | `lunatui-widgets/tests/number_input.rs::text_that_cannot_be_committed_is_drawn_in_the_fail_color` |
| State colors | Follow the state; spent buttons are dimmed. | `lunatui-widgets/tests/number_input.rs::colors_follow_the_state_and_spent_buttons_are_dimmed` |
| Explicit style | Colors the text. | `lunatui-widgets/tests/number_input.rs::an_explicit_style_colors_the_text` |
| Long text in the field | Clipped. | `lunatui-widgets/tests/number_input.rs::long_text_is_clipped_to_the_field` |
| Empty area | Nothing is drawn. | `lunatui-widgets/tests/number_input.rs::nothing_is_drawn_for_empty_areas_or_outside_the_area` |
| `measure` | Fits the longest number between the buttons. | `lunatui-widgets/tests/number_input.rs::measure_fits_the_longest_number_between_the_buttons` |
| Agent sets a value | Within the range; out-of-range text clamps; a negative or non-number text is ignored. | `lunatui-widgets/tests/agent_act_widgets.rs::an_agent_sets_a_number_field_within_its_range` |

## Related

- [`text-input.md`](text-input.md): a free-text field.
- [Named controls and agent actions](../named-controls.md): the `ActWith` table row for `NumberInput`.
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/agent_act_widgets.rs::an_agent_sets_a_number_field_within_its_range`
