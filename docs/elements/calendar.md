# Monthly calendar

One month in the same grid as ratatui's `Monthly`, with event styles, markers and an optional frame, plus the `Date` type it and the date picker use.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Monthly`, `lunatui_widgets::Date`, `lunatui_widgets::WeekStart`, `lunatui_widgets::DateStyle` |
| Crate | `lunatui-widgets` |
| Feature | `calendar` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/calendar.rs` (`Monthly`, `Date`) |
| Role | `Calendar` with `Monthly::control` |
| Agent actions | `focus`, `set_value` |
| State | none; the application keeps a `Date`, which implements `Act` |
| Checked at | 0.1.49 |

## When to use

Use `Monthly` to show a month with highlighted days and event markers. To let the person choose a date by keyboard, use [`date-picker.md`](date-picker.md). `Date` is the date type both use: a Gregorian calendar date with a four-digit year, a month from 1 to 12 and a day that exists in that month.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Date, Monthly, Widget, WidgetState};

let Some(date) = Date::from_ymd(2026, 11, 29) else {
    return;
};
let month = Monthly::new(date, ()).state(WidgetState::Focused);
month.render(Rect::new(0, 0, month.width(), month.height()), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `Monthly::new` | Sunday start, no markers, no explicit styles | A calendar for the month containing the date, with that date as the selected day. The second argument gives event styles. |
| `week_start` | `WeekStart::Sunday` | The first weekday column. |
| `event_markers` | off | Adds a dot in the date gutter for every event sample. |
| `show_surrounding` | blank | Style for days outside this month; without it those cells are blank. |
| `show_weekdays_header` | no header | Header row ` Su Mo Tu We Th Fr Sa` in the given style. |
| `show_month_header` | no header | Centered month name and year in the given style. |
| `default_style` | `Style::new()` | Style for days in this month, before event styles are layered on. |
| `weekend_style` | none | Style for Saturdays and Sundays in this month; event styles are layered on top. |
| `selected_style` | none | Style for the selected day, layered over its event style. It also covers the blank cell on each side of the day, so the day reads as a chip; a side cell that shows an event marker keeps the marker. |
| `block` | none | An optional frame; the grid is drawn in its inner area. |
| `state` | not themed | Turns on token colors for any header or date that has no explicit style. |
| `width` | | Columns used by the day grid, plus the block frame. |
| `height` | | Week rows, plus headers and the block frame. |
| `Date::from_ymd` | | `Some` when the month is 1 to 12 and the day falls in that month. |
| `year` | | The year, which may be negative. |
| `month` | | The month, 1 to 12. |
| `day` | | The day of the month, starting at 1. |
| `month_name` | | The English month name. |

## Appearance and states

Graphite centers weekday labels and day numbers in the seven columns. The selected date has a rounded outline and event markers appear as dots below their dates.

Without `state`, the widget follows ratatui: explicit styles only, and a blank cell for days outside the month unless `show_surrounding` is set. Calling `state` paints headers and dates from theme tokens only where no explicit style is given. `default_style` and the surrounding-day style from `show_surrounding` are explicit, so they are used as given and the state does not dim or recolor those cells. Where tokens apply: the month title uses the accent, the selected day uses the accent (normal) or the focus ring and bold (focused), surrounding days are dimmed, and a disabled calendar is dimmed. `DateStyle` supplies per-date styles: the last matching sample wins, and a sample list also says whether a date has an event.

## Layout

The grid is 21 columns wide (the day grid) plus the frame, and as many week rows as the month needs plus the header rows. `measure` returns that size clamped to the available space. A minimal area stays inside its rectangle.

## Input and state

`Monthly` takes no events and shows one month. The application changes the date it passes in. For keyboard navigation, use [`date-picker.md`](date-picker.md).

## Named control and agent

Call `control(id, name)` to publish the selected date in the snapshot. Send `set_value` with an ISO date and apply the request with `Date::act`. To navigate with page keys, call `shift_months` on the current date. January 31 moves to the last day of February. The same destination can be selected by name and read back from the next frame.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Week counts | Match ratatui. | `lunatui-widgets/tests/calendar.rs::week_counts_match_ratatui` |
| `block` | Padding grows the frame. | `lunatui-widgets/tests/calendar.rs::block_padding_grows_the_frame` |
| February 2015 | Matches ratatui. | `lunatui-widgets/tests/calendar.rs::february_2015_matches_ratatui` |
| Surrounding days in April 2023 | Match ratatui. | `lunatui-widgets/tests/calendar.rs::april_2023_surrounding_days_match_ratatui` |
| December | Rolls into January without a sixth week. | `lunatui-widgets/tests/calendar.rs::december_rolls_into_january_without_a_sixth_week` |
| Minimal area | Stays inside the rectangle. | `lunatui-widgets/tests/calendar.rs::minimal_area_stays_inside_the_rect` |
| Impossible days | `Date::from_ymd` rejects them. | `lunatui-widgets/tests/calendar.rs::rejects_impossible_days` |
| Themed states | Color the selected day. | `lunatui-widgets/tests/calendar.rs::themed_states_color_the_selected_day` |
| Event styles | The last matching event style wins. | `lunatui-widgets/tests/calendar.rs::last_event_style_wins` |
| Monday start | Renders the event dot in the date gutter. | `lunatui-widgets/tests/calendar.rs::monday_start_renders_event_dot_in_date_gutter` |
| Monday start, February | Counts four weeks. | `lunatui-widgets/tests/calendar.rs::monday_start_counts_four_week_february` |
| Monday markers | Skip events on surrounding days. | `lunatui-widgets/tests/calendar.rs::monday_markers_skip_events_on_surrounding_days` |
| `weekend_style` | Colors weekends under event styles. | `lunatui-widgets/tests/calendar.rs::weekend_style_colors_weekends_under_event_styles` |
| `selected_style` | Covers the day and one cell on each side. | `lunatui-widgets/tests/calendar.rs::selected_style_covers_the_day_and_one_cell_on_each_side` |
| Selected chip in the last column | Stays inside the area. | `lunatui-widgets/tests/calendar.rs::selected_chip_stays_inside_the_area_in_the_last_column` |
| Agent sets the date | `Date` implements `Act`: `SetValue` takes `YYYY-MM-DD`; an impossible date is ignored, the same date again is `Handled`. | `lunatui-widgets/tests/agent_act_widgets.rs::an_agent_picks_a_date_and_an_impossible_date_changes_nothing` |

## Related

- [`date-picker.md`](date-picker.md): choose a date or a range.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/calendar.rs::february_2015_matches_ratatui`
- `lunatui-widgets/tests/calendar.rs::selected_style_covers_the_day_and_one_cell_on_each_side`
- `examples/graphite_data_views.rs::log_filter_follow_and_calendar_navigation_match_named_requests`
- `examples/graphite_data_views.rs::data_views_preserve_cells_on_decline_and_rasterize_each_region`
