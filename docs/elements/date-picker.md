# DatePicker

A month grid for choosing a date or a range of dates, with previous and next month arrows, bounds and a fixed size.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::DatePicker` |
| Crate | `lunatui-widgets` |
| Feature | `date-picker` (part of `all-widgets`, not a default feature; it enables `calendar`) |
| Source | `lunatui-widgets/src/date_picker.rs` |
| Role | none of its own; wrap it in a `NamedControl` with `AccessibilityRole::Calendar` |
| Agent actions | `focus`, `set_value` |
| State | none; the application keeps the cursor `Date`, the selection and the bounds |
| Checked at | 0.1.46 |

## When to use

Use `DatePicker` to choose a date or a range with a calendar the person navigates. For a read-only month, or one with event markers, use [`calendar.md`](calendar.md). For a date typed as text, use `TextInput`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Date, DatePicker, Widget, WidgetState};

let picker = DatePicker::new(cursor)
    .selected(chosen)
    .today(today)
    .min(earliest)
    .state(WidgetState::Focused);
picker.render(Rect::new(0, 0, DatePicker::WIDTH, DatePicker::HEIGHT), &mut cx);

// Arrow keys and page keys:
cursor = picker.clamped(DatePicker::shift_days(cursor, 1));
cursor = picker.clamped(DatePicker::shift_months(cursor, -1));
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | no selection, no today, no bounds, weeks start on Sunday, `Normal` state | A picker showing the month of the cursor, with the cursor on that day. |
| `selected` | none | Marks a date as the chosen day. |
| `range` | none | Marks the days from one date to another, in either order, as the chosen range. |
| `today` | none | Draws a date in the accent color as today. |
| `min` | none | The earliest date that can be chosen. |
| `max` | none | The latest date that can be chosen. |
| `week_start` | `WeekStart::Sunday` | The first weekday of each row. |
| `state` | `WidgetState::Normal` | Focused underlines the cursor day; disabled dims everything. |
| `WIDTH` | 21 | Columns the picker draws in. |
| `HEIGHT` | 8 | Rows the picker draws in. |

## Appearance and states

The header shows the month with previous and next arrows in the accent color; the arrows dim when the bounds stop navigation. A weekday row follows, then the days in cells three columns wide. A single chosen date or the two ends of a range are `surface.0` text on an `accent` fill; days between them sit on a `surface.1` band. Today is `accent` on `surface.0`, except that a day strictly inside a chosen range keeps the band, and a range end keeps its fill, even when it is today. The order is: range end, then inside the range, then today, then a plain day. Days outside the bounds are dimmed. Focused, the cursor day is underlined. Disabled dims everything and shows no cursor.

## Layout

The picker is always 21 columns by 8 rows, so the layout does not jump between months; a month that needs six rows fills them. A narrow or short area clips instead of overflowing, and an empty area draws nothing. `measure` returns the fixed size clamped to the available space, so an area smaller than 21 by 8 gets less.

## Input and state

`DatePicker` takes no events. The application keeps the cursor and the selection and moves them in its key handling:

| Method | Effect |
|---|---|
| `allows` | Whether a date is within the bounds. |
| `clamped` | A date moved to the nearest date within the bounds. |
| `shift_days` | A date moved by a number of days, for arrow keys. The cost grows with the size of the shift. |
| `shift_months` | A date moved by a number of months, for page keys. A day the new month does not have becomes the last day of it. |
| `prev_area` | The cells of the previous month arrow in an area. |
| `next_area` | The cells of the next month arrow in an area. |
| `date_at` | The date of the day drawn at a point in an area, if it is within the bounds. |

## Named control and agent

`DatePicker` has no role of its own. Wrap it in a `NamedControl` with the role `Calendar` and a name. The role takes `focus` and `set_value`. An agent `set_value`s a date as `YYYY-MM-DD`. The application takes the request with `Agent::take` and calls `act` with its cursor and selection: the selection and the cursor move to the date, so its month is the one shown. `act` returns `Outcome::Changed` when either moves, `Outcome::Handled` when that date is already selected under the cursor, and `Outcome::Ignored` for text that is not a real date, a date outside the bounds, a disabled picker and any other action. Surrounding spaces are trimmed. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Month | Drawn under its header and weekday row. | `lunatui-widgets/tests/date_picker.rs::a_month_is_drawn_under_its_header_and_weekday_row` |
| `week_start` | A week can start on Monday. | `lunatui-widgets/tests/date_picker.rs::a_week_can_start_on_monday` |
| Month lengths | Month lengths and leap years are respected. | `lunatui-widgets/tests/date_picker.rs::month_lengths_and_leap_years_are_respected` |
| Six-row month | Fills six rows. | `lunatui-widgets/tests/date_picker.rs::a_month_that_needs_six_rows_fills_them` |
| Chosen day | A filled chip. | `lunatui-widgets/tests/date_picker.rs::a_chosen_day_is_a_filled_chip` |
| Range | Filled ends with a band between. | `lunatui-widgets/tests/date_picker.rs::a_range_has_filled_ends_and_a_band_between` |
| Range across rows | Wraps across rows. | `lunatui-widgets/tests/date_picker.rs::a_range_wraps_across_rows` |
| Days outside the bounds | Dimmed. | `lunatui-widgets/tests/date_picker.rs::days_outside_the_bounds_are_dimmed` |
| Month arrows | Dim when the bounds stop navigation. | `lunatui-widgets/tests/date_picker.rs::the_month_arrows_dim_when_the_bounds_stop_navigation` |
| Today and the focused cursor | Today is accented and the focused cursor is underlined. | `lunatui-widgets/tests/date_picker.rs::today_is_accented_and_the_focused_cursor_is_underlined` |
| Disabled | Dims everything and shows no cursor. | `lunatui-widgets/tests/date_picker.rs::disabled_dims_everything_and_shows_no_cursor` |
| Header and weekdays | Styled. | `lunatui-widgets/tests/date_picker.rs::the_header_and_weekdays_are_styled` |
| Bounds | Decide what is allowed and where a date clamps. | `lunatui-widgets/tests/date_picker.rs::bounds_decide_what_is_allowed_and_where_a_date_clamps` |
| `shift_days` | Crosses months and years. | `lunatui-widgets/tests/date_picker.rs::shifting_days_crosses_months_and_years` |
| `shift_months` | Keeps the day when it can. | `lunatui-widgets/tests/date_picker.rs::shifting_months_keeps_the_day_when_it_can` |
| `shift_months` into a shorter month | Uses the last day of it. | `lunatui-widgets/tests/date_picker.rs::shifting_months_uses_the_last_day_of_a_shorter_month` |
| `shift_months` at the ends of the year range | Saturates. | `lunatui-widgets/tests/date_picker.rs::shifting_months_saturates_at_the_ends_of_the_year_range` |
| Arrows | Have hit areas at both ends of the header. | `lunatui-widgets/tests/date_picker.rs::the_arrows_have_hit_areas_at_both_ends_of_the_header` |
| `date_at` | Maps cells to days. | `lunatui-widgets/tests/date_picker.rs::date_at_maps_cells_to_days` |
| `date_at` off the days | Ignores everything that is not a day. | `lunatui-widgets/tests/date_picker.rs::date_at_ignores_everything_that_is_not_a_day` |
| `date_at` with a week start and bounds | Follows both. | `lunatui-widgets/tests/date_picker.rs::date_at_follows_the_week_start_and_the_bounds` |
| Narrow or short area | Clips instead of overflowing. | `lunatui-widgets/tests/date_picker.rs::a_narrow_or_short_area_clips_instead_of_overflowing` |
| Empty area | Draws nothing. | `lunatui-widgets/tests/date_picker.rs::an_empty_area_draws_nothing` |
| Drawing | Stays inside the area. | `lunatui-widgets/tests/date_picker.rs::drawing_stays_inside_the_area` |
| `measure` | Its fixed size. | `lunatui-widgets/tests/date_picker.rs::it_measures_its_fixed_size` |
| Agent selects a date | The selection and cursor move and the picker shows that month. | `lunatui-widgets/tests/agent_act_date_picker.rs::an_agent_selects_a_date_and_the_picker_shows_that_month` |
| Agent selects the selected date | `Outcome::Handled`; text is trimmed. | `lunatui-widgets/tests/agent_act_date_picker.rs::selecting_the_selected_date_again_changes_nothing` |
| Dates that do not exist or lie outside the bounds | `Outcome::Ignored`. | `lunatui-widgets/tests/agent_act_date_picker.rs::dates_that_do_not_exist_or_lie_outside_the_bounds_are_ignored` |
| Bounds | Include their own days. | `lunatui-widgets/tests/agent_act_date_picker.rs::the_bounds_include_their_own_days` |
| Disabled picker, other actions | Ignored. | `lunatui-widgets/tests/agent_act_date_picker.rs::a_disabled_picker_and_other_actions_are_ignored` |

## Related

- [`calendar.md`](calendar.md): a read-only month with event styles.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/date_picker.rs::a_chosen_day_is_a_filled_chip`
- `lunatui-widgets/tests/agent_act_date_picker.rs::an_agent_selects_a_date_and_the_picker_shows_that_month`
