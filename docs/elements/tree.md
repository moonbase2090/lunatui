# Tree

An outline of branches and leaves with expandable rows, path-based selection and a scroll offset.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Tree`, `lunatui_widgets::TreeState`, `lunatui_widgets::TreeItem`, `lunatui_widgets::TreeRow` |
| Crate | `lunatui-widgets` |
| Feature | `tree` |
| Source | `lunatui-widgets/src/tree.rs` |
| Role | `AccessibilityRole::ListItem` for each drawn row and `AccessibilityRole::Tree` for the tree itself, when controls are registered |
| Agent actions | rows: `focus`, `select`, `activate`, and `toggle` on a branch; the tree: `focus`, `scroll`, `toggle` |
| State | `TreeState` |
| Checked at | 0.1.46 |

## When to use

Use a tree to browse a hierarchy whose branches can stay open independently. Use a [menu](menu.md) when choosing a leaf should issue a command.

## Quick start

```rust,ignore
use lunatui_widgets::{Tree, TreeItem, TreeState, Widget};

// Keep this state between frames.
let mut state = TreeState::new(vec![TreeItem::node("Inbox", vec![TreeItem::leaf("Today")])]);
state.select_first();

// On Right: open the branch. A second Right steps into it.
state.move_right();
Tree::new(&state).render(area, cx);
```

Here and below, `area` is the allocated rectangle and `cx` is the frame's mutable render context.

## Construction

| Method | Default | Effect |
|---|---|---|
| `leaf`, `node` | Enabled, no badge | Create an item with a label and either no children or an ordered child list. |
| `badge`, `disabled` | None, enabled | Add a right-aligned label or exclude the item from selection. |
| `new` | Branches closed, no selection, offset zero | Give the roots to `TreeState`. Pass a reference to that state to construct the `Tree` view. |
| `indent` | 2 cells | Set the indent per level, with a minimum of one. |
| `controls` | none | Registers each drawn row as a named control, named by its label, when the frame has a hit map. A branch row reports whether it is open as its checked state. It draws nothing. |
| `scroll_control` | none | Registers the tree itself as a named control with its scroll position and whether every branch is open. Takes an id that no row uses and a nonblank name. It draws nothing. |
| `style`, `highlight_style` | Theme | Set styles for ordinary rows and for the selection. |

## Appearance and states

Branches have carets and the guides show nesting. Titles clip before the badge. Ordinary text uses `TextPrimary`, the selected row uses bold `Accent`, and disabled text is dim. Redrawing clears stale cells in the area.

## Layout

`measure` returns the available width and one row per visible item up to the available height. An empty tree or empty area measures zero. `visible` returns flattened `TreeRow` records with paths and depths, including rows beyond the viewport. `row_areas` returns only drawn paths and their rectangles. Rendering bounds the requested `offset` and keeps the selection on screen.

## Input and state

Paths are zero-based child indices starting at the roots. Use `items` and `item_at` to look up nodes, including hidden ones. Inspect a node with `label`, `children`, `has_children` and `is_disabled`.

- Map Up and Down to `move_up` and `move_down` for enabled visible rows. Use `select_first` and `select_last` for Home and End.
- Map Right to `move_right` to open a branch or enter it. Map Left to `move_left` to close a branch or select its parent.
- `selected` and `selected_path` identify the current item. For a click, hit-test the rectangles from `row_areas` and `select` the path. To show a hidden item, `reveal` opens its ancestors and selects it.
- `all_open` says whether every enabled branch is open. `act_tree(action, height)` applies an agent's `scroll` or `toggle` to the whole tree drawn in `height` rows: `scroll` moves the view and stops at either end, moving a selection the view would hide to the nearest enabled row in view as Up or Down would, or clearing it when every row in view is disabled; `toggle` opens every branch, or closes them all when every branch is already open.
- Use `is_open`, `open`, `close` and `toggle` for individual branches, or `expand_all` and `collapse_all` for the tree. `set_offset` supplies the desired first visible row.

## Named control and agent

With `controls(ItemControls::new(first))` and a hit map attached, each drawn row is a control with the role `ListItem`, named by its label, with id `first + n` for visible row `n` (find its path with `state.visible()[n].path`), the selected row marked `Selected`, and a branch row reporting whether it is open as its checked state. Pass the row's path and the request's action to `TreeState::act`. A select request selects the row; `activate` opens or closes a branch and selects a leaf; `toggle` opens or closes a branch. With `scroll_control(id, name)`, the tree is a control with the role `Tree` that reports which rows show (`offset`, `visible`, `total`) and whether every branch is open, and takes `scroll` and `toggle`: pass the request's action and the drawn height to `TreeState::act_tree`. Route a focus request to the application's focus handler. Hidden or disabled paths and unsupported actions return `Outcome::Ignored`; selecting the current row returns `Outcome::Handled`. A tree without those calls registers nothing, as before.

What a person does to a tree, and what an agent can do about it:

| Human gesture | Agent action | Result | Test |
|---|---|---|---|
| Click a row, or move with Up, Down, Home or End | `select` the row by name | `act` selects that row. A hidden or disabled row is ignored. | `lunatui-widgets/tests/agent_act_widgets.rs::an_agent_opens_a_tree_branch_then_selects_a_child_that_was_hidden` |
| Open or close a branch, with Right or Left | `activate` or `toggle` the branch by name | `act` opens or closes it; the row's checked state says which, so an agent can read it first. | `lunatui-widgets/tests/agent_act_widgets.rs::an_agent_opens_a_tree_branch_then_selects_a_child_that_was_hidden`; `lunatui-widgets/tests/agent_tree.rs::an_agent_opens_and_closes_one_branch_with_toggle_as_right_and_left_do` |
| Step out to the parent with Left | `select` the parent by name | The parent row is selected. | `no test yet` |
| Open or close every branch | `toggle` the tree by name | Opens every branch, or closes them all when every branch is already open, with the state `expand_all` and `collapse_all` leave. | `lunatui-widgets/tests/agent_tree.rs::an_agent_opens_and_closes_every_branch_as_the_keys_do` |
| Scroll the tree | `scroll` the tree by name | The view moves down when positive and up when negative and stops at either end; rows that come into view are controls. A selection the move would hide goes to the nearest enabled row in view, as Up or Down would take it, and never to a row outside the view. | `lunatui-widgets/tests/agent_tree.rs::an_agent_scrolls_to_rows_that_were_out_of_view`; `lunatui-widgets/tests/agent_tree.rs::scrolling_shows_the_rows_the_keys_would_and_stops_at_both_ends`; `lunatui-widgets/tests/agent_tree.rs::a_selection_the_scroll_would_hide_moves_to_the_nearest_row_in_view`; `lunatui-widgets/tests/agent_tree.rs::a_disabled_boundary_row_never_sends_the_selection_out_of_view` |
| See which row is selected and which branches are open | Read each row's checked state and `Selected` state, and the tree's checked state, in a snapshot | A branch reports open or closed, a leaf reports none, and the tree reports whether every branch is open. | `lunatui-widgets/tests/agent_tree.rs::the_snapshot_reports_which_branches_are_open` |

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Close an ancestor of the selection | Selection moves to the closed branch. | `lunatui-widgets/tests/tree.rs::closing_a_node_moves_a_descendant_selection_to_that_node` |
| Disabled row in a traversal | Up and Down skip it. | `lunatui-widgets/tests/tree.rs::up_and_down_walk_visible_rows_skipping_disabled_ones` |
| Wrong action for the control | A leaf row takes no `toggle`, a row takes no `scroll`, and a tree without `controls` registers nothing. | `lunatui-widgets/tests/agent_tree.rs::wrong_actions_and_an_unreported_tree_are_refused` |
| Reporting controls | Draws nothing. | `lunatui-widgets/tests/agent_tree.rs::reporting_changes_nothing_drawn` |
| More rows than fit | The selected row remains visible. | `lunatui-widgets/tests/tree.rs::the_view_scrolls_so_the_selection_stays_on_screen` |

## Related

- [Named controls and agent actions](../named-controls.md)
- [Accordion](accordion.md) for sections with arbitrary body content

## Verified by

- `lunatui-widgets/tests/tree.rs::row_areas_match_the_rendered_rows_for_hit_testing`
- `lunatui-widgets/tests/agent_act_widgets.rs::an_agent_opens_a_tree_branch_then_selects_a_child_that_was_hidden`
