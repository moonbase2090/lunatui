# List and ListState

A single-column list over any row source, with a highlight on the focused row, optional icons, marks and a highlight symbol. `ListState` keeps the focused row and the chosen rows for the keyboard.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::List`, `lunatui_widgets::ListState` |
| Crate | `lunatui-widgets` |
| Feature | always on |
| Source | `lunatui-widgets/src/list.rs`, `lunatui-widgets/src/input_state.rs` (`ListState`) |
| Role | `AccessibilityRole::ListItem` for each visible row, when controls are registered |
| Agent actions | `focus`, `select`, `activate` |
| State | `ListState` |
| Checked at | 0.1.49 |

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
| `highlight_style` | `Style::new()` | The style for the focused row. It covers the whole row. |
| `offset` | `0` | The first visible row index. |
| `selected` | none | The focused row. |
| `highlight_symbol` | none | A marker drawn at the left edge of the focused row. Every row reserves its width, so the items stay aligned. |
| `icons` | none | One icon per row, drawn before the item text with one blank cell after it. An icon takes the row's background and keeps its own color and attributes. |
| `marks` | none | An optional mark per row, right-aligned some cells in from the right edge. On a row with a mark, the item text is clipped so it ends before the mark. |
| `controls` | none | Registers each visible row as a named control, named by its first cell, when the frame has a hit map. |
| `row_areas` | | Where each visible row sits in an area, as `(index, rect)` pairs from the first visible row down, for hit testing. Each row is the full width of the area and one cell tall; rows past the end of the source are left out. |

## Appearance and states

Every row of the area is cleared across its full width, and the focused row's highlight style covers the whole row, symbol gutter and mark included. Icons and marks take the row's background but keep their own color and attributes. A shorter second render clears the rows the first one used. With the `graphite-text` feature the rows are also drawn through the Graphite text path.

## Layout

`List` fills the area it is given, one row per source row from `offset`. `measure` returns the available width and as many rows as the source has, up to the available height. An empty area draws nothing. The row text is clipped to the space left after the symbol, the icon and the mark.

## Input and state

`ListState` keeps the focused row and the chosen rows. Up and Down move focus and stop at the ends, Home and End jump to them, and Page Up and Page Down move a page. Space chooses the focused row (`Outcome::Toggled`) and Enter activates it (`Outcome::Activated`). Key releases do nothing. Call `sync` when the rows or the visible height change, and draw with `List::selected(state.focused())`.

| Method | Effect |
|---|---|
| `ListState::new` | No rows yet, choosing one row at a time in a selection mode. |
| `sync` | Records the number of rows and how many fit on screen, keeping focus and choices on rows that still exist. |
| `focused` | The focused row. |
| `focus` | Focuses a row. A row past the end clears the focus. |
| `selection` | The chosen rows. |

## Named control and agent

With `controls(ItemControls::new(first))` and a hit map attached, each visible row is a control with the role `ListItem`, named by its first cell, with id `first + index` and the focused row marked `Selected`. A row with a blank name is left out, rows scrolled out of view are not registered, and rows that share a name make `act` return `ActError::Ambiguous`. The role takes `focus`, `select` and `activate`. An agent's `select` queues a request with the row's id; the application takes it, subtracts `first` and focuses that row, for example with `ListState::focus`. `List` has no `act` of its own. Registering the controls does not change what is drawn. See [named controls](../named-controls.md).

What a person does to a list, and what an agent can do about it:

| Human gesture | Agent action | Result | Test |
|---|---|---|---|
| Click a row | `select` the row by name | The application focuses that row. | `lunatui-widgets/tests/agent_items.rs::an_agent_selects_a_tab_and_a_list_row_by_name` |
| Up, Down, Home, End, Page Up or Page Down | `select` the row the key would reach, by name | The same focused row. Only rows in view are controls, so an agent reaches those. | `lunatui-widgets/tests/input_state.rs::a_list_moves_with_arrows_and_pages_and_stops_at_its_ends`; `lunatui-widgets/tests/agent_items.rs::only_the_rows_scrolled_into_view_are_controls` |
| Enter | `activate` the row by name | The application runs the row's action. | `no test yet` |
| Space, to choose a row in a multiple selection | none yet | A gap: no action chooses or clears a row, and a snapshot does not report which rows are chosen. | `no test yet` |
| Scroll the list | none yet | A gap: `List` takes no scroll action, so rows scrolled out of view cannot be reached. | `no test yet` |
| See the focused row | Read the `Selected` state in a snapshot or query | One row at a time carries it. | `lunatui-widgets/tests/agent_items.rs::an_agent_selects_a_tab_and_a_list_row_by_name` |

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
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
| Registering controls | Does not change what is drawn. | `lunatui-widgets/tests/agent_items.rs::registering_controls_does_not_change_what_is_drawn` |

## Related

- [`table.md`](table.md): several columns, headers and sorting.
- [`tabs.md`](tabs.md): the same `ItemControls` pattern for tabs.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/list.rs::icons_marks_and_the_highlight_symbol_lay_out_each_row`
- `lunatui-widgets/tests/agent_items.rs::an_agent_selects_a_tab_and_a_list_row_by_name`
