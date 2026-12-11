# RadioGroup

A group of options of which at most one is selected, drawn `◉ Selected` and `○ Other`, with keyboard state and agent support.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::RadioGroup`, `lunatui_widgets::RadioFlow`, `lunatui_widgets::RadioState` |
| Crate | `lunatui-widgets` |
| Feature | `radio` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/radio_group.rs`, `lunatui-widgets/src/input_state.rs` (`RadioState`) |
| Role | none for the group; each option is a `RadioButton` control |
| Agent actions | `focus`, `select` per option |
| State | `RadioState` |
| Checked at | 0.1.51 |

## When to use

Use `RadioGroup` for one choice among a few options that should all stay visible. For the design-system look on a chosen surface, use [`radio.md`](radio.md), which wraps this group. For a long list, use [`select.md`](select.md). For independent yes or no choices, use [`checkbox.md`](checkbox.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_runtime::Handle;
use lunatui_widgets::{RadioGroup, RadioState, Widget};

let group = RadioGroup::new(["Daily", "Weekly", "Monthly"]);
state.sync(&group);

// In the event step: arrows move and select, Space selects the focused option.
state.handle(&event);

// In the render step:
group
    .select(state.selected())
    .focus(state.focused())
    .render(Rect::new(0, 0, 20, 3), &mut cx);
```

## Construction

`controls(ItemControls::new(first_id))` registers each visible option at its own hit rectangle.

| Method | Default | Effect |
|---|---|---|
| `new` | nothing selected, vertical, no gap, `Normal` state | A group with the given option labels. |
| `select` | none | The selected option. An index past the last option selects nothing. |
| `focus` | none | The option that has input focus. |
| `disabled_options` | none | Options that cannot be chosen and are drawn dimmed. |
| `flow` | `RadioFlow::Vertical` | One option per row, or side by side with `Horizontal`. |
| `gap` | `0` | Blank rows or cells between options. |
| `state` | `WidgetState::Normal` | The state of the whole group; a disabled group dims every option. |
| `style` | none | Draws every option in the given `Style` instead of theme tokens. |
| `controls` | none | Registers a named control for every visible option. |
| `register_option` | | Registers one option in a custom renderer. |
| `len` | | The number of options. |
| `is_empty` | | Whether the group has no options. |
| `is_enabled` | | Whether an index is an option that can be focused and selected: it exists, and neither it nor the whole group is disabled. |

## Appearance and states

Graphite draws an outlined circle, a filled dot on the selected option and a proportional label inside each option’s hit rectangle. A declined pixel submission preserves the cell rendering.

Each option is `◉` (selected) or `○` followed by one cell and its label. The selected glyph is the accent color. The focused option is drawn with the focus ring glyph and a bold label, unless it is disabled. A disabled option, or every option in a disabled group, is dimmed and loses focus. An explicit `style` is used for every option as given. It replaces the theme colors and also the dim and bold attributes, so the focused and disabled looks do not apply.

## Layout

One option per row (`Vertical`) with `gap` blank rows between, or side by side (`Horizontal`) with `gap` blank cells. Options that do not fit are left out and labels are clipped; the last option cut off by the edge covers only the cells that show. Wide labels count by display width. `measure` returns the bounding box of the options. Nothing is drawn outside the area or for an empty area.

## Input and state

`RadioState` keeps the selected and focused option. Call `sync` with the group each frame. The arrow keys move focus to the next enabled option, wrap around the ends and select it; from nothing focused, Up starts at the last option. Space selects the focused option without moving. With one enabled option the arrows stay on it, and with none they do nothing. A disabled group counts as having no enabled option for `RadioState` (after `sync`). `RadioState` handles key events only. For the pointer, the application hit-tests a click against `option_areas` and calls `select` on the option it lands in; the click tests below do this in a test application. A click on an option's glyph, the blank cell or the label chooses it, and a click beside it or on a gap row chooses nothing.

| Method | Effect |
|---|---|
| `RadioState::new` | Nothing selected. |
| `sync` | Records the group's options and which are disabled; drops a selection that is gone or disabled. |
| `selected` | The selected option. |
| `focused` | The focused option. |
| `select` | Selects and focuses an index when it is an enabled option. |
| `step` | On the group: the option after (or before) one, wrapping around and skipping options listed in `disabled_options`; `None` when none can be chosen that way. A disabled group has no enabled options. |
| `option_areas` | Where each option sits when rendered into an area, as `(index, rect)` pairs, for hit testing. A rect covers the glyph, one blank cell and the label. |

## Named control and agent

Pass `ItemControls::new(first_id)` to `controls` to register the visible options by name. Custom option renderers can call `register_option(index, rect, cx)` with the same bounds. The per-option role is `RadioButton`. Apply `focus` to the focused index and pass `select` to `RadioGroup::act`. Read `Selected` and `Disabled` from the next snapshot.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Options | Stack one per row with the selected one filled. | `lunatui-widgets/tests/radio_group.rs::options_stack_one_per_row_with_the_selected_one_filled` |
| Gap | Leaves blank rows between options. | `lunatui-widgets/tests/radio_group.rs::a_gap_leaves_blank_rows_between_options` |
| Horizontal flow | Options sit side by side separated by the gap. | `lunatui-widgets/tests/radio_group.rs::horizontal_options_sit_side_by_side_separated_by_the_gap` |
| Selection past the last option | Selects nothing. | `lunatui-widgets/tests/radio_group.rs::a_selection_past_the_last_option_selects_nothing` |
| Options that do not fit | Left out; labels are clipped. | `lunatui-widgets/tests/radio_group.rs::options_that_do_not_fit_are_left_out_and_labels_are_clipped` |
| Wide labels | Count by display width. | `lunatui-widgets/tests/radio_group.rs::wide_labels_count_by_display_width` |
| `len` and `is_empty` | Count the options. | `lunatui-widgets/tests/radio_group.rs::len_and_is_empty_count_the_options` |
| Colors | Follow selection, focus and the theme. | `lunatui-widgets/tests/radio_group.rs::colors_follow_selection_focus_and_the_theme` |
| Focused and selected | Shows the focus ring. | `lunatui-widgets/tests/radio_group.rs::a_focused_selected_option_shows_the_focus_ring` |
| Disabled options and groups | Dimmed and lose focus. | `lunatui-widgets/tests/radio_group.rs::disabled_options_and_groups_are_dimmed_and_lose_focus` |
| Explicit `style` | Replaces the theme colors and the state's dim and bold attributes. | `lunatui-widgets/tests/radio_group.rs::an_explicit_style_replaces_the_theme_colors` |
| Outside the area | Nothing is drawn. | `lunatui-widgets/tests/radio_group.rs::nothing_is_drawn_outside_the_area` |
| Empty area | Draws nothing. | `lunatui-widgets/tests/radio_group.rs::empty_areas_draw_nothing` |
| `measure` | The bounding box of the options. | `lunatui-widgets/tests/radio_group.rs::measure_is_the_bounding_box_of_the_options` |
| Down and Up | Move the choice and wrap around the ends. | `lunatui-widgets/tests/radio_group.rs::down_and_up_move_the_choice_and_wrap_around_the_ends` |
| Right and Left | Move like Down and Up. | `lunatui-widgets/tests/radio_group.rs::right_and_left_move_the_choice_like_down_and_up` |
| Up from nothing focused | Starts at the last option. | `lunatui-widgets/tests/radio_group.rs::up_from_nothing_focused_starts_at_the_last_option` |
| Focus past the last option | Restarts from the ends. | `lunatui-widgets/tests/radio_group.rs::a_focus_past_the_last_option_restarts_from_the_ends` |
| Space | Chooses the focused option without moving. | `lunatui-widgets/tests/radio_group.rs::space_chooses_the_focused_option_without_moving` |
| Arrows and disabled options | Skip them in both directions. | `lunatui-widgets/tests/radio_group.rs::arrows_skip_disabled_options_in_both_directions` |
| One enabled option | The arrows stay on it. | `lunatui-widgets/tests/radio_group.rs::with_one_enabled_option_the_arrows_stay_on_it` |
| No option can be chosen | The arrows do nothing. | `lunatui-widgets/tests/radio_group.rs::arrows_do_nothing_when_no_option_can_be_chosen` |
| Click on the glyph, the blank or the label | Chooses that option. | `lunatui-widgets/tests/radio_group.rs::a_click_on_the_glyph_the_blank_or_the_label_chooses_that_option` |
| Click beside an option | Chooses nothing. | `lunatui-widgets/tests/radio_group.rs::a_click_beside_an_option_chooses_nothing` |
| Gap rows | Do not take clicks. | `lunatui-widgets/tests/radio_group.rs::rows_left_blank_by_the_gap_do_not_take_clicks` |
| Side-by-side options | Take clicks on their own cells only. | `lunatui-widgets/tests/radio_group.rs::side_by_side_options_take_clicks_on_their_own_cells_only` |
| Option cut off by the edge | Takes clicks only where it shows. | `lunatui-widgets/tests/radio_group.rs::an_option_cut_off_by_the_edge_takes_clicks_only_where_it_shows` |
| Click on a disabled option | Chooses nothing. | `lunatui-widgets/tests/radio_group.rs::clicking_a_disabled_option_chooses_nothing` |
| Window with no room | Ignores clicks. | `lunatui-widgets/tests/radio_group.rs::a_window_with_no_room_ignores_clicks` |
| Agent chooses an option | The choice moves and the filled glyph follows. | `lunatui-widgets/tests/agent_act_radio.rs::an_agent_chooses_an_option_and_the_filled_glyph_moves` |
| Agent chooses the chosen option | `Outcome::Handled`; nothing changes. | `lunatui-widgets/tests/agent_act_radio.rs::choosing_the_chosen_option_again_changes_nothing` |
| Agent chooses a disabled option | Refused; the choice stays. | `lunatui-widgets/tests/agent_act_radio.rs::a_disabled_option_cannot_be_chosen_by_an_agent` |
| Missing option or another action | `Outcome::Ignored`. | `lunatui-widgets/tests/agent_act_radio.rs::a_missing_option_and_other_actions_are_ignored` |

## Related

- [`radio.md`](radio.md): the design-system group on a surface.
- [`select.md`](select.md): a drop-down for a long list.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/radio_group.rs::options_stack_one_per_row_with_the_selected_one_filled`
- `lunatui-widgets/tests/agent_act_radio.rs::an_agent_chooses_an_option_and_the_filled_glyph_moves`
- `examples/graphite_form_controls.rs::keyboard_and_named_actions_edit_the_same_task`
- `lunatui-widgets/tests/graphite_widgets.rs::graphite_radio_moves_the_dot_between_option_hit_areas`
