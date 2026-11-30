# Select

A one-row field showing the chosen option, with a drop-down list of every option. The application owns the choice, whether the list is open and which row is active; `SelectState` handles the keys.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Select`, `lunatui_widgets::SelectState` |
| Crate | `lunatui-widgets` |
| Feature | `select` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/select.rs`, `lunatui-widgets/src/input_state.rs` (`SelectState`) |
| Role | `AccessibilityRole::ComboBox`, with the chosen label as its value |
| Agent actions | `focus`, `activate`, `set_value` |
| State | `SelectState` |
| Checked at | 0.1.49 |

## When to use

Use `Select` to pick one option from a short list of fixed labels. For a list the person filters by typing, use `ComboBox`. For a few options always visible, use a radio group. For free text, use `TextInput`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_runtime::Handle;
use lunatui_widgets::{Select, SelectState, Widget, WidgetState};

let options = ["Dark", "Light", "High contrast"];
let mut state = SelectState::new();
state.sync(&options);

// In the event step:
state.handle(&event);

// In the render step:
Select::new(&options, state.chosen())
    .placeholder("Theme")
    .open(state.is_open())
    .active(state.active())
    .state(WidgetState::Focused)
    .render(Rect::new(0, 0, 24, 8), &mut cx);
```

Open the list by `SelectState::open` when a key answers `Outcome::Activated`, with the layer from `Select::layer`. See Input and state.

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | placeholder empty, closed, no active row, six rows, `Normal` state | A field offering the options with one chosen (an index), or the placeholder when `None`. |
| `placeholder` | none | Dim text shown while nothing is chosen. |
| `open` | `false` | Whether the list is drawn below the field. |
| `active` | none | The highlighted row of the open list, as an index into the options. |
| `max_rows` | `6` | The most rows the list may take, at least one. |
| `state` | `WidgetState::Normal` | Focused draws the arrow bold in the accent color; disabled dims everything. |

## Appearance and states

The field is `surface.1` with the chosen label in `text.primary`, or the placeholder dimmed. A chevron (` ▾ ` closed, ` ▴ ` open) in `accent` sits on the right: dimmed unless focused, bold when focused. The open list is `surface.0`. The chosen option carries a `✓`; the active row is filled with `accent`. With no options the list says `No options`. A choice or active row past the last option is ignored. Disabled dims the field, the list and the active row.

## Layout

The field is one row. The open list takes at most `max_rows` rows and no more than the area's height minus one, scrolled to keep the active row (or the chosen one) in view. `measure` returns the field plus the visible rows. Under eight columns the arrow is dropped. Long options are cut to the width. `field_area`, `list_area` and `option_at` give the cells for hit testing; `list_area` is empty while the list is closed.

## Input and state

`SelectState` keeps the chosen index, the active row and the type-ahead. With the list closed, Up and Down change the choice and stop at the ends, typing jumps to the option that starts with what was typed, and Enter, Space or Alt+Down answer `Outcome::Activated` for the application to open the list. With it open, the keys move the active row and wrap, Enter chooses it (`Outcome::Toggled`) and the application closes the list; Esc and a press outside close it through the layer stack, and `sync_layer` reports that once as `Outcome::Dismissed`. Typing ignores case and matches accented letters; a pause starts a new prefix.

| Method | Effect |
|---|---|
| `SelectState::new` | Nothing chosen and the list closed. |
| `sync` | Records the options, for stepping and type-ahead. |
| `set_time` | The current time, for the type-ahead timeout, usually from a `Clock`. |
| `chosen` | The chosen option. |
| `active` | The active row of the open list. |
| `is_open` | Whether the list is open. |
| `open` | Opens the list as the layer from `Select::layer`, with the chosen option active. |
| `close` | Closes the list and gives focus back to the field. |
| `place` | Records the cells the open list drew this frame, from `Select::list_area`. |
| `sync_layer` | Reports `Outcome::Dismissed` once after the stack closed the list. |
| `Select::layer` | The drop-down's non-modal layer over the list, anchored on the field so a press there reaches the select; Esc or a press outside closes it and focus returns to the opener. |
| `Select::step` | The option after (or before) the current one, wrapping around; from `None`, forward gives the first and backward the last. |
| `Select::option_at` | The index of the option on the list row at a point, if any. |
| `Select::field_area` | The row of the field in an area. |
| `Select::list_area` | The cells of the drop-down list in an area, empty while it is closed. |

## Named control and agent

`Select` reports the role `ComboBox`, the chosen label as its value and its disabled state, so wrapping it in a `NamedControl` (or a `Field`) needs only a name. The role takes `focus`, `activate` and `set_value`.

An agent may `set_value` with the exact label of an option. The application takes the request with `Agent::take` and calls `Select::act` with its `Option<usize>`: the text must equal one option's label exactly, case and spaces included. It returns `Outcome::Changed` when the choice moved, `Outcome::Handled` when that option was already chosen, and `Outcome::Ignored` for text that names no option. `Action::Activate` is ignored by `act`: opening the list belongs to the application's layer. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Closed select | Draws the chosen option and a down arrow. | `lunatui-widgets/tests/select.rs::a_closed_select_draws_the_chosen_option_and_a_down_arrow` |
| Nothing chosen | Draws the placeholder, dimmed. | `lunatui-widgets/tests/select.rs::no_choice_draws_the_placeholder_dim` |
| Choice past the last option | Draws the placeholder. | `lunatui-widgets/tests/select.rs::an_out_of_range_choice_draws_the_placeholder` |
| Open list | Lists every option with a check on the chosen one. | `lunatui-widgets/tests/select.rs::an_open_select_lists_every_option_with_a_check_on_the_chosen_one` |
| Active row | Drawn on the accent color. | `lunatui-widgets/tests/select.rs::the_active_row_is_drawn_on_the_accent_color` |
| Active row past the last option | Highlights nothing. | `lunatui-widgets/tests/select.rs::an_out_of_range_active_row_highlights_nothing` |
| Long list | Scrolls to keep the active row in view. | `lunatui-widgets/tests/select.rs::the_list_scrolls_to_keep_the_active_row_in_view` |
| `max_rows(0)` | Still shows one row. | `lunatui-widgets/tests/select.rs::max_rows_of_zero_still_shows_one_row` |
| Open with no options | Says `No options`. | `lunatui-widgets/tests/select.rs::an_open_select_with_no_options_says_so` |
| Long options | Cut to the field and list width. | `lunatui-widgets/tests/select.rs::long_options_are_cut_to_the_field_and_list_width` |
| Under eight columns | The arrow is dropped. | `lunatui-widgets/tests/select.rs::narrow_fields_drop_the_arrow` |
| Disabled | Dims the field and the list. | `lunatui-widgets/tests/select.rs::disabled_dims_the_field_and_the_list` |
| Disabled with an active row | The active row is dimmed too. | `lunatui-widgets/tests/select.rs::disabled_dims_the_active_row_too` |
| Focused | The arrow is bold in the accent color. | `lunatui-widgets/tests/select.rs::focused_draws_the_arrow_bold_in_the_accent_color` |
| `field_area` and `list_area` | They split the area. | `lunatui-widgets/tests/select.rs::field_and_list_areas_split_the_area` |
| `measure` | The field plus the visible rows. | `lunatui-widgets/tests/select.rs::measure_is_the_field_plus_the_visible_rows` |
| Typing on the closed field | Chooses the matching option. | `lunatui-widgets/tests/select.rs::typing_on_the_closed_field_chooses_the_matching_option` |
| Arrows on the closed field | Step and stop at the ends. | `lunatui-widgets/tests/select.rs::arrows_on_the_closed_field_step_and_stop_at_the_ends` |
| Enter, typing and Esc | Enter opens the list, typing moves the active row, Esc closes it through the layer stack. | `lunatui-widgets/tests/select.rs::the_list_opens_on_enter_moves_with_typing_and_esc_closes_it_through_the_stack` |
| Enter in the open list | Chooses the active row. | `lunatui-widgets/tests/select.rs::enter_in_the_open_list_chooses_the_active_row` |
| Zero-sized area | Nothing is drawn. | `lunatui-widgets/tests/select.rs::zero_sized_areas_draw_nothing` |
| Down on a closed field in a mounted app | Opens the list on the chosen option; arrows move the highlight. | `lunatui-widgets/tests/select.rs::down_opens_the_list_on_the_chosen_option_and_arrows_move_the_highlight` |
| Arrows at the ends of the list | Wrap around. | `lunatui-widgets/tests/select.rs::arrows_wrap_around_the_ends_of_the_list` |
| Down with no choice | Starts at the first option, and Up at the last. | `lunatui-widgets/tests/select.rs::from_no_choice_down_starts_at_the_first_option_and_up_at_the_last` |
| Stale choice past the options | Opens with nothing highlighted. | `lunatui-widgets/tests/select.rs::a_stale_choice_past_the_options_opens_with_nothing_highlighted` |
| No options | Arrows do nothing. | `lunatui-widgets/tests/select.rs::arrows_do_nothing_when_there_are_no_options` |
| Enter on the highlighted option | Chooses it and closes the list. | `lunatui-widgets/tests/select.rs::enter_chooses_the_highlighted_option_and_closes_the_list` |
| Escape | Closes the list and keeps the choice. | `lunatui-widgets/tests/select.rs::escape_closes_the_list_and_keeps_the_choice` |
| Typing a prefix | Jumps to the next option with that prefix; repeats cycle through matches. | `lunatui-widgets/tests/select.rs::typing_jumps_to_the_next_option_with_the_prefix_and_repeats_cycle_through_them` |
| A longer prefix, then a pause | A longer prefix narrows the match; a pause starts over. | `lunatui-widgets/tests/select.rs::typing_a_longer_prefix_narrows_the_match_and_a_pause_starts_over` |
| Type-ahead case | Ignores case; a miss keeps the choice. | `lunatui-widgets/tests/select.rs::type_ahead_ignores_case_and_a_miss_keeps_the_choice` |
| Type-ahead accents | Matches accented letters case-insensitively. | `lunatui-widgets/tests/select.rs::type_ahead_matches_accented_letters_case_insensitively` |
| Click on the field | Opens the list; clicking again closes it. | `lunatui-widgets/tests/select.rs::clicking_the_field_opens_the_list_and_clicking_it_again_closes_it` |
| Click on a row | Chooses that option. | `lunatui-widgets/tests/select.rs::clicking_a_row_chooses_that_option` |
| Click outside the list | Closes it without choosing. | `lunatui-widgets/tests/select.rs::clicking_outside_the_list_closes_it_without_choosing` |
| Click where the list would be, while closed | Nothing happens. | `lunatui-widgets/tests/select.rs::clicking_where_the_list_would_be_does_nothing_while_it_is_closed` |
| Click on a scrolled list | Chooses the option drawn under it. | `lunatui-widgets/tests/select.rs::a_click_on_a_scrolled_list_chooses_the_option_drawn_under_it` |
| Zero-width window | Ignores clicks. | `lunatui-widgets/tests/select.rs::a_zero_width_window_ignores_clicks` |
| Agent chooses by label | The choice changes and the field shows it. | `lunatui-widgets/tests/agent_act_select.rs::an_agent_chooses_an_option_by_its_label_and_the_field_shows_it` |
| Agent chooses the chosen option | `Outcome::Handled`; nothing changes. | `lunatui-widgets/tests/agent_act_select.rs::choosing_the_chosen_option_again_changes_nothing` |
| Agent text that is not an exact label | `Outcome::Ignored`; the choice stays. Case, prefixes and trailing spaces do not match. | `lunatui-widgets/tests/agent_act_select.rs::text_that_is_not_an_option_label_is_ignored_and_the_choice_stays` |
| Agent activates a select | Ignored: opening the list belongs to the application's layer. | `lunatui-widgets/tests/agent_act_select.rs::only_set_value_takes_a_select_so_activate_is_ignored` |

## Related

- [`search-box.md`](search-box.md): the matcher `ComboBox` filters with.
- [Named controls and agent actions](../named-controls.md): the `Select` row.
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/select.rs::enter_in_the_open_list_chooses_the_active_row`
- `lunatui-widgets/tests/agent_act_select.rs::an_agent_chooses_an_option_by_its_label_and_the_field_shows_it`
