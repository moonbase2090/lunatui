# Tabs

A horizontal strip of tab titles with one selected, in a plain one-row form or a three-row boxed form, with keyboard state and pointer reordering.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Tabs`, `lunatui_widgets::TabsState`, `lunatui_widgets::TabsDrag`, `lunatui_widgets::TabMove` |
| Crate | `lunatui-widgets` |
| Feature | always on |
| Source | `lunatui-widgets/src/tabs.rs`, `lunatui-widgets/src/input_state.rs` (`TabsState`) |
| Role | `AccessibilityRole::Tab`, one control per visible tab when registered |
| Agent actions | `focus`, `select`, `move` |
| State | `TabsState` for the keyboard, `TabsDrag` for pointer reordering |
| Checked at | 0.1.50 |

## When to use

Use `Tabs` to switch between a few views that share a screen, with the titles always visible. The strip draws titles; the application draws the selected view below it. For many items or items with several columns, use `List` or `Table`. For a menu of commands, use `Menu`. For a path, use `Breadcrumbs`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_runtime::Handle;
use lunatui_widgets::{Tabs, TabsState, Widget};

let titles = ["Inbox", "Drafts", "Sent"];
let mut state = TabsState::new(titles.len());

// In the event step: Left and Right move and wrap, Home and End jump.
state.handle(&event);

// In the render step:
Tabs::new(titles)
    .select(state.selected())
    .render(Rect::new(0, 0, 40, 1), &mut cx);
```

Draw the view for `state.selected()` in the area below the strip.

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | first tab selected, no styles, no indent, plain, no controls | A strip with the titles in order. |
| `select` | `0` | The selected tab index. |
| `style` | `Style::new()` | The style of every unselected title and of the gaps between titles. |
| `highlight_style` | `Style::new()` | The style of the selected title. |
| `indent` | `0` cells | Blank cells before the first tab. |
| `boxed` | plain strip | Draws a three-row strip: a rounded box around the selected title, the titles, and a divider line that the box opens into. `frame` styles the box, `divider` the line. |
| `join_parent_border` | `false` | Treats the first and last column as a parent block's side borders, so the divider ends in `├` and `┤` there. |
| `controls` | none | Registers each visible tab as a named control when the frame has a hit map. |
| `tab_areas` | | Returns where each visible tab sits as `(index, rect)` pairs, for hit testing. |

## Appearance and states

In Graphite mode, when the frame's sink takes pixels, the strip is drawn as one smooth image over its cells: a rounded track behind the tabs, with the selected tab raised in a rounded pill, titles in the proportional font (semibold when selected), and the unselected titles softened. The tabs keep their cell positions, so `tab_areas`, the hit map and the named controls are the same in both modes. A boxed strip draws the same track on its label row and leaves the rows above and below blank. When the sink declines, the strip draws its Cell form below.

A plain strip draws the titles on one row, one blank cell apart, the selected one in `highlight_style`. A boxed strip draws the selected title in a rounded box that opens into the divider line below, with one blank cell of padding on each side of every title and the tabs one cell apart. The strip has no focus, hover or disabled look of its own; the application picks the styles it passes.

## Layout

A plain strip is one row and a boxed strip is three, and `measure` returns the available width and that many rows at most. A title that does not fit is cut at the area's edge, and later tabs are left out. `tab_areas` gives each visible tab's cells: its own title cells in a plain strip, and its slot, which includes the padding and box edges, over the two rows above the divider in a boxed strip.

## Input and state

`TabsState` keeps the selected index for the keyboard. Left and Right move to the next tab and wrap, Home and End jump to the first and last. `Handle::handle` returns a `Change` whose value is `Outcome::Changed` when the selection moved. Call `sync` with the new count when the titles change; the selection stays on a tab that still exists.

| Method | Effect |
|---|---|
| `new` | `count` tabs with the first selected. |
| `sync` | Records the number of tabs and keeps the selection on one that exists. |
| `selected` | The selected index, `0` when there are no tabs. |
| `select` | Selects `index` when it is a tab and does nothing otherwise. |

`TabsDrag` reorders by pointer. Feed it the rectangles from `tab_areas` and the pointer events.

| Method | Effect |
|---|---|
| `new` | A drag that is idle. |
| `press` | Begins a drag when the point is on a tab. Returns whether one began. |
| `drag` | Updates the drop target. Left of the first tab picks the first, right of the last picks the last, the gap between tabs keeps the target, and a row off the strip picks none. |
| `release` | Ends the drag and returns the `TabMove` to apply, if the tab was dropped on another tab. |
| `release_with` | The same, after the application's change guard approves. A refusal keeps the whole gesture. |
| `cancel` | Abandons the drag with no reorder. |
| `is_dragging` | Whether a drag is in progress. |
| `from` | The index of the tab being dragged. |
| `target` | The index the tab would take if released now. |

`TabMove::from_action` gives the move an agent's `Action::Move` asks for, so a drag and an agent produce the same `TabMove`. A press that never leaves its own tab is a click and reorders nothing. `TabMove::apply` moves the title in the application's own list; `TabMove::apply_with` also moves the selection and takes a change guard; `TabMove::selection` gives the new selected index for a move.

## Named control and agent

With `controls(ItemControls::new(first))` and a hit map attached, each visible tab is a control with the role `Tab`, named by its title, with id `first + index`. The selected tab carries the `Selected` state. A blank title is left out, and a tab that is not visible has no control.

An agent finds a tab by role and exact title and may `focus` it, `select` it or `move` it. `select` queues a request with the tab's id; the application takes it with `Agent::take`, subtracts `first` from the id and selects that tab, for example with `TabsState::select`. `Tabs` has no `act` of its own, so the application writes that step. `move` queues `Action::Move(places)`, later when positive and earlier when negative. The application takes the request, subtracts `first` from its id to get the tab's index and calls `TabMove::from_action(index, titles.len(), &request.action)`, which stops at either end and gives `None` for a move that changes nothing. It then applies the `TabMove` as it does for a drag, with `TabMove::apply_with` so the selection follows its tab and a change guard sees the reason `Reorder`. A strip that keeps its order fixed ignores the request. There is no close action: a `Tabs` strip draws no close mark, so closing a tab is the application removing the title from its list. Two tabs with the same title make `act` return `ActError::Ambiguous`.

Registering the controls does not change what is drawn.

Everything a person does to the strip has an agent action:

| Human gesture | Agent action | Result | Test |
|---|---|---|---|
| Click a title | `select` the tab by title | The application selects that tab. | `lunatui-widgets/tests/agent_items.rs::an_agent_selects_a_tab_and_a_list_row_by_name` |
| Left, Right, Home or End | `select` the tab that the key would reach, by title | The same selected index. The keyboard wraps; an agent names the tab it wants. | `lunatui-widgets/tests/input_state.rs::tabs_move_with_left_and_right_and_wrap` |
| Drag a title to another place | `move` by a number of places | The same `TabMove` as the drag, through `TabMove::from_action`. | `lunatui-widgets/tests/graphite_frames.rs::an_agent_reorders_tabs_to_the_same_result_as_a_drag` |
| Press and release on one title | `select` | A click reorders nothing, and so does a move that leaves the tab where it is. | `lunatui-widgets/tests/tabs_drag.rs::a_press_and_release_on_the_same_tab_is_a_click` |
| Move the pointer over a title | none | Hover keeps no state. | `no test yet` |
| See which tab is selected | Read the `Selected` state in a snapshot or query | One tab at a time carries it. | `lunatui-widgets/tests/agent_items.rs::an_agent_selects_a_tab_and_a_list_row_by_name` |
| Close a tab | none | `Tabs` has no close mark, so there is no gesture and no action. | `no test yet` |

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Boxed strip | The box opens into the divider under the selected tab. | `lunatui-widgets/tests/tabs.rs::boxed_tab_opens_into_the_divider` |
| Plain strip | One row, titles one cell apart. | `lunatui-widgets/tests/tabs.rs::plain_tabs_keep_their_one_row_layout` |
| Boxed with a parent border | The divider ends in `├` and `┤`; the rows above leave those columns alone. | `lunatui-widgets/tests/tabs.rs::boxed_tabs_join_a_parent_border_on_the_divider_row_only` |
| Last tab cut by the edge | It gets only the cells that show. | `lunatui-widgets/tests/tabs.rs::boxed_tabs_clip_the_last_tab_at_the_area_edge` |
| Selection moves in a reused buffer | The old box is cleared. | `lunatui-widgets/tests/tabs.rs::boxed_tabs_clear_the_old_box_when_the_selection_moves` |
| Left from the first tab | Wraps to the last. | `lunatui-widgets/tests/input_state.rs::tabs_move_with_left_and_right_and_wrap` |
| Down or Up | Ignored: the strip is horizontal. | `lunatui-widgets/tests/input_state.rs::tabs_move_with_left_and_right_and_wrap` |
| Tabs removed under the selection | `sync` keeps it on a tab that exists. | `lunatui-widgets/tests/input_state.rs::tabs_move_with_left_and_right_and_wrap` |
| Press and release on one tab | A click: no reorder. | `lunatui-widgets/tests/tabs_drag.rs::a_press_and_release_on_the_same_tab_is_a_click` |
| Drag past either end | Picks the end tab. | `lunatui-widgets/tests/tabs_drag.rs::dragging_past_either_end_picks_the_end_tab` |
| Leave the strip and return | The drop is cancelled while off, and resumes on return. | `lunatui-widgets/tests/tabs_drag.rs::leaving_the_strip_cancels_the_drop_and_returning_resumes_it` |
| Reorder | The selection follows its tab. | `lunatui-widgets/tests/tabs_drag.rs::applying_a_move_reorders_and_the_selection_follows_its_tab` |
| Move with an index out of range | Nothing changes. | `lunatui-widgets/tests/tabs_drag.rs::applying_an_out_of_range_move_changes_nothing` |
| Guard refuses navigation or a drop | The key is consumed and the selection stays; a refused drop keeps order, selection and the gesture. | `lunatui-widgets/tests/change_gestures.rs::refusing_a_tab_drop_preserves_order_selection_and_the_pending_gesture` |
| Agent selects a tab by title | The application's selected index becomes that tab's. | `lunatui-widgets/tests/agent_items.rs::an_agent_selects_a_tab_and_a_list_row_by_name` |
| Controls registered | The drawn rows and styles are unchanged. | `lunatui-widgets/tests/agent_items.rs::registering_controls_does_not_change_what_is_drawn` |
| Graphite mode | One image over the strip with the selected tab raised; the cells under it are blank. | `lunatui-widgets/tests/graphite_frames.rs::a_tab_strip_draws_one_smooth_image_with_the_selected_tab_raised` |
| Graphite mode, boxed strip | The track is on the label row and the rows around it stay blank. | `lunatui-widgets/tests/graphite_frames.rs::a_boxed_strip_draws_its_track_on_the_label_row_and_leaves_the_rows_around_it` |
| Pixels not shown | The cells are identical to Cell mode. | `lunatui-widgets/tests/graphite_frames.rs::every_widget_keeps_its_cell_output_when_pixels_are_not_shown` |
| Agent moves a tab | The same `TabMove` as a drag, and the same list and selection. | `lunatui-widgets/tests/graphite_frames.rs::an_agent_reorders_tabs_to_the_same_result_as_a_drag` |
| Move past either end, or by nothing | Stops at the end; no move when the tab would stay. | `lunatui-widgets/tests/graphite_frames.rs::a_tab_move_stops_at_the_ends_and_refuses_what_is_not_a_move` |
| Boxed strip in an area under three rows | Drawn as a plain strip. | `no test yet` |
| `select` past the last tab | No title is highlighted. | `no test yet` |
| Two tabs with one title | `ActError::Ambiguous`. | `no test yet` |

## Related

- [Named controls and agent actions](../named-controls.md): `ItemControls`, `Action::Select` and `request.id - first`.
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/tabs.rs::boxed_tabs_style_the_box_divider_and_labels`
- `lunatui-widgets/tests/tabs_drag.rs::boxed_strips_drag_by_their_slots`
- `lunatui-widgets/tests/change.rs::refused_navigation_consumes_the_key_without_changing_the_selected_tab`
- `lunatui-widgets/tests/graphite_frames.rs::an_agent_reorders_tabs_to_the_same_result_as_a_drag`
