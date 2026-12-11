# List and ListState

A single-column list over any row source, with a highlight on the focused row, optional icons, marks and a highlight symbol. `ListState` keeps the focused row and the chosen rows for the keyboard.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::List`, `lunatui_widgets::ListState` |
| Crate | `lunatui-widgets` |
| Feature | always on |
| Source | `lunatui-widgets/src/list.rs`, `lunatui-widgets/src/input_state.rs` (`ListState`) |
| Role | `AccessibilityRole::ListItem` for each visible row, and `AccessibilityRole::List` for the list itself, when controls are registered |
| Agent actions | rows: `focus`, `select`, `activate`, and `toggle` when the list reports chosen rows; the list: `focus`, `scroll` |
| State | `ListState` |
| Checked at | 0.1.51 |

## When to use

Use `List` for one column of text rows the person moves through and picks from: a file list, a log of choices. For several columns, headers and sorting, use [`table.md`](table.md). For a handful of options that should all show, use [`radio-group.md`](radio-group.md). `List` reads rows from a `RowSource`, so only the visible rows are asked for.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_runtime::{Handle, SelectionMode};
use lunatui_text::source::VecSource;
use lunatui_widgets::{List, ListState, Widget};

let source = VecSource::from_rows(vec![vec!["Inbox".to_owned()], vec!["Drafts".to_owned()]]);
let mut state = ListState::new(SelectionMode::Single);
state.sync(2, 8);

// In the event step:
state.handle(&event);

// In the render step:
List::new(source)
    .selected(state.focused())
    .render(Rect::new(0, 0, 20, 8), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | no styles, offset 0, nothing focused | Wraps a row source. |
| `style` | `Style::new()` | The default row style. |
| `highlight_style` | the theme's `controls.selection`, else `Style::new()` | The style for the focused row. It covers the whole row. Setting it makes the list ignore `controls.selection`. |
| `offset` | `0` | The first visible row index. |
| `selected` | none | The focused row. |
| `highlight_symbol` | none, or the theme's marker | A marker drawn at the left edge of the focused row. Every row reserves its width, so the items stay aligned. Without it, the theme's `focus.marker` (or `▌` for `selection = "marker"`) is drawn in the focus color with one blank cell after it. |
| `icons` | none | One icon per row, drawn before the item text with one blank cell after it. An icon takes the row's background and keeps its own color and attributes. |
| `marks` | none | An optional mark per row, right-aligned some cells in from the right edge. On a row with a mark, the item text is clipped so it ends before the mark. |
| `controls` | none | Registers each visible row as a named control, named by its first cell, when the frame has a hit map. |
| `chosen` | none | Reports each visible row's chosen state to an agent and lets it choose or clear the row. Pass the chosen rows of the state's selection. It draws nothing. |
| `scroll_control` | none | Registers the list itself as a named control with its scroll position, so an agent can scroll it. Takes an id that no row uses and a name. It draws nothing. |
| `row_areas` | | Where each visible row sits in an area, as `(index, rect)` pairs from the first visible row down, for hit testing. Each row is the full width of the area and one cell tall; rows past the end of the source are left out. |
| `row_areas_for` | | `row_areas` with the theme's `[density]` row spacing, matching what `render` draws. |
| `visible_items_for` | | How many items fit in the area with the theme's `density.pad_y`. Pass it to `ListState::sync` and use it to clamp `offset`; the named scroll control reports it as the visible count. |

## Appearance and states

Every row of the area is cleared across its full width, and the focused row's highlight style covers the whole row, symbol gutter and mark included. Icons and marks take the row's background but keep their own color and attributes. A shorter second render clears the rows the first one used. With the `graphite-text` feature the rows are also drawn through the Graphite text path.

The theme's look (see [Theme file format](../theme-format.md)) applies when the list does not set its own style. With no look tables, which is the `classic` preset and every older theme file, the list draws as described above.

| Theme setting | Effect |
|---|---|
| `controls.selection = "fill"` | The focused row is `text.primary` on `surface.1`. |
| `controls.selection = "reverse"` | The focused row is the row style in reverse video. `contrast = "high"` picks this when `selection` is unset. |
| `controls.selection = "marker"` | No fill; a `▌` marker (`>` in ASCII) in the focus color. |
| `focus.marker` | The marker glyph, one cell wide; a non-ASCII marker becomes `>` with `shape.glyphs = "ascii"`. |
| `density.pad_x` | Item text starts this many cells after the gutter. |
| `density.pad_y` | Blank rows after each item: one for `spacious`. |

## Layout

`List` fills the area it is given, one row per source row from `offset`, followed by the theme's `density.pad_y` blank rows. `measure` returns the available width and as many rows as the source has, up to the available height. An empty area draws nothing. The row text is clipped to the space left after the symbol, the icon and the mark.

## Input and state

`ListState` keeps the focused row and the chosen rows. Up and Down move focus and stop at the ends, Home and End jump to them, and Page Up and Page Down move a page. Space chooses the focused row (`Outcome::Toggled`) and Enter activates it (`Outcome::Activated`). Key releases do nothing. Call `sync` when the rows or the visible height change, and draw with `List::selected(state.focused())`.

| Method | Effect |
|---|---|
| `ListState::new` | No rows yet, choosing one row at a time in a selection mode. |
| `sync` | Records the number of rows and how many fit on screen, keeping focus and choices on rows that still exist. |
| `focused` | The focused row. |
| `focus` | Focuses a row. A row past the end clears the focus. |
| `selection` | The chosen rows. |
| `act` | Applies an agent's action to a row: `select` and `focus` focus it, `activate` focuses it and answers `Outcome::Activated`, and `toggle` focuses it and chooses or clears it as Space does, answering `Outcome::Toggled`. A row that does not exist and any other action are ignored. |

## Named control and agent

With `controls(ItemControls::new(first))` and a hit map attached, each visible row is a control with the role `ListItem`, named by its first cell, with id `first + index` and the focused row marked `Selected`. A row with a blank name is left out, rows scrolled out of view are not registered, and rows that share a name make `act` return `ActError::Ambiguous`. The role takes `focus`, `select` and `activate`. An agent's request carries the row's id; the application takes it, subtracts `first` and passes the row and the action to `ListState::act`. `List` has no `act` of its own. Registering the controls does not change what is drawn. See [named controls](../named-controls.md).

With `chosen(state.selection().chosen())`, each registered row also reports whether it is chosen, as its checked state, and takes `toggle`. With `scroll_control(id, name)`, the list is a control with the role `List`, named `name`, that reports which rows show (`offset`, `visible`, `total`) and takes `scroll`. The application builds a `ScrollPosition` from its first visible row, applies the request to it and keeps the new offset. A list without those two calls registers what it did before.

What a person does to a list, and what an agent can do about it:

| Human gesture | Agent action | Result | Test |
|---|---|---|---|
| Click a row | `select` the row by name | The application focuses that row. | `lunatui-widgets/tests/agent_items.rs::an_agent_selects_a_tab_and_a_list_row_by_name` |
| Up, Down, Home, End, Page Up or Page Down | `select` the row the key would reach, by name | The same focused row. Only rows in view are controls, so an agent first scrolls to reach the others. | `lunatui-widgets/tests/input_state.rs::a_list_moves_with_arrows_and_pages_and_stops_at_its_ends`; `lunatui-widgets/tests/agent_items.rs::only_the_rows_scrolled_into_view_are_controls` |
| Enter | `activate` the row by name | `act` focuses the row and answers `Outcome::Activated`. | `lunatui-widgets/tests/agent_list.rs::the_state_answers_each_action_as_the_keyboard_would` |
| Space, to choose or clear a row | `toggle` the row by name | The same focused row and chosen rows as the keys leave, and the same picture. | `lunatui-widgets/tests/agent_list.rs::an_agent_chooses_and_clears_a_row_with_the_state_space_leaves` |
| Scroll the list | `scroll` the list by name | The view moves down when positive and up when negative, and stops at either end; rows that come into view are controls. | `lunatui-widgets/tests/agent_list.rs::an_agent_scrolls_to_rows_that_were_out_of_view` |
| See which rows are chosen | Read each row's checked state in a snapshot | Each row reports chosen or not. | `lunatui-widgets/tests/agent_list.rs::the_snapshot_reports_which_rows_are_chosen` |
| See the focused row | Read the `Selected` state in a snapshot or query | One row at a time carries it. | `lunatui-widgets/tests/agent_items.rs::an_agent_selects_a_tab_and_a_list_row_by_name` |

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| No look tables | The same cells as before theme files had a look, in truecolor, 256 and 16 colors. | `lunatui-widgets/tests/theme_look.rs::themes_without_look_tables_draw_as_before` |
| Theme marker, ASCII marker, and the classic look | A gutter with the marker on the focused row; `>` in ASCII; no gutter in classic. | `lunatui-widgets/tests/theme_look.rs::selection_marker_sits_in_a_gutter_on_the_selected_row` |
| Spacious density | One blank row after each item; `row_areas_for` matches. | `lunatui-widgets/tests/theme_look.rs::density_changes_padding_and_list_rows` |
| Padded rows and the scroll control | With `pad_y = 1` a five-row list at the end shows three items, and the named control reports offset 17, three visible, of 20. | `lunatui-widgets/tests/theme_look.rs::the_scroll_control_counts_items_not_padded_rows` |
| Row layout | Icons, marks and the highlight symbol lay out each row. | `lunatui-widgets/tests/list.rs::icons_marks_and_the_highlight_symbol_lay_out_each_row` |
| Long item text | Stops before its mark. | `lunatui-widgets/tests/list.rs::long_item_text_stops_before_its_mark` |
| Plain list | Still draws text from the left edge. | `lunatui-widgets/tests/list.rs::a_plain_list_still_draws_text_from_the_left_edge` |
| Shorter second render | Clears rows from the previous frame. | `lunatui-widgets/tests/list.rs::a_shorter_second_render_clears_rows_from_the_previous_frame` |
| Keyboard | A list moves with arrows and pages and stops at its ends. | `lunatui-widgets/tests/input_state.rs::a_list_moves_with_arrows_and_pages_and_stops_at_its_ends` |
| Space and Enter | Space chooses rows and Enter activates the focused one. | `lunatui-widgets/tests/input_state.rs::space_chooses_rows_and_enter_activates_the_focused_one` |
| Key releases | Do nothing to a list. | `lunatui-widgets/tests/input_state.rs::key_releases_do_nothing_to_a_list` |
| Agent selects a row | By name, with the chosen row marked selected. | `lunatui-widgets/tests/agent_items.rs::an_agent_selects_a_tab_and_a_list_row_by_name` |
| Rows that share a name | `ActError::Ambiguous`; a blank row has no name. | `lunatui-widgets/tests/agent_items.rs::rows_that_share_a_name_are_ambiguous_and_a_blank_row_has_no_name` |
| Rows scrolled out of view | Are not controls. | `lunatui-widgets/tests/agent_items.rs::only_the_rows_scrolled_into_view_are_controls` |
| Scrolling past either end | The view stops at the first and the last full view. | `lunatui-widgets/tests/agent_list.rs::scrolling_stops_at_both_ends` |
| List without `chosen` and `scroll_control` | No `toggle` and no list control. | `lunatui-widgets/tests/agent_list.rs::a_list_that_does_not_report_chosen_rows_takes_no_toggle_and_no_scroll` |
| Wrong action for the control | A row takes no `scroll`, and the list takes no `toggle`. | `lunatui-widgets/tests/agent_list.rs::a_row_takes_no_scroll_and_the_list_takes_no_toggle` |
| Reporting chosen rows and the scroll control | Draws nothing, and a click on a row still picks the row. | `lunatui-widgets/tests/agent_list.rs::reporting_chosen_rows_and_the_scroll_control_changes_nothing_drawn_or_picked` |
| Registering controls | Does not change what is drawn. | `lunatui-widgets/tests/agent_items.rs::registering_controls_does_not_change_what_is_drawn` |

## Related

- [Theme file format](../theme-format.md)
- [`table.md`](table.md): several columns, headers and sorting.
- [`tabs.md`](tabs.md): the same `ItemControls` pattern for tabs.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/theme_look.rs::every_selection_style_and_marker_matches_its_golden`
- `lunatui-widgets/tests/list.rs::icons_marks_and_the_highlight_symbol_lay_out_each_row`
- `lunatui-widgets/tests/agent_items.rs::an_agent_selects_a_tab_and_a_list_row_by_name`
