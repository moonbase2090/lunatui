# Tree

An outline of branches and leaves with expandable rows, path-based selection and a scroll offset.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Tree`, `lunatui_widgets::TreeState`, `lunatui_widgets::TreeItem`, `lunatui_widgets::TreeRow` |
| Crate | `lunatui-widgets` |
| Feature | `tree` |
| Source | `lunatui-widgets/src/tree.rs` |
| Role | `AccessibilityRole::ListItem` when the app registers a row |
| Agent actions | `focus`, `select`, `activate` |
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
- Use `is_open`, `open`, `close` and `toggle` for individual branches, or `expand_all` and `collapse_all` for the tree. `set_offset` supplies the desired first visible row.

## Named control and agent

Use `row_areas` to register one `NamedControl` with role `ListItem` for each drawn row, using its label, rectangle and disabled state. Keep a mapping from each control ID to its path. After calling `Agent::take` for a queued request, pass the path and action to `TreeState::act`. A select request selects the row. Activate toggles a branch or selects a leaf. Route a focus request to the application's focus handler. Hidden or disabled paths and unsupported actions return `Outcome::Ignored`; selecting the current row returns `Outcome::Handled`. Register the new set of rows after a branch changes.

What a person does to a tree, and what an agent can do about it:

| Human gesture | Agent action | Result | Test |
|---|---|---|---|
| Click a row, or move with Up, Down, Home or End | `select` the row by name | `act` selects that row. A hidden or disabled row is ignored. | `lunatui-widgets/tests/agent_act_widgets.rs::an_agent_opens_a_tree_branch_then_selects_a_child_that_was_hidden` |
| Open or close a branch, with Right or Left | `activate` the branch by name | `act` toggles it. One action opens and closes, so an agent reads the open state first. | `lunatui-widgets/tests/agent_act_widgets.rs::an_agent_opens_a_tree_branch_then_selects_a_child_that_was_hidden` |
| Step out to the parent with Left | `select` the parent by name | The parent row is selected. | `no test yet` |
| Open or close every branch | none yet | A gap: no action expands or collapses the whole tree. | `no test yet` |
| Scroll the tree | none yet | A gap: `Tree` takes no scroll action, and the application registers only the drawn rows, so rows scrolled out cannot be reached. | `no test yet` |
| See which row is selected and which branches are open | Whatever states the application sets on the controls it registers | `Tree` registers nothing itself, so the page cannot promise a reading. | `no test yet` |

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Close an ancestor of the selection | Selection moves to the closed branch. | `lunatui-widgets/tests/tree.rs::closing_a_node_moves_a_descendant_selection_to_that_node` |
| Disabled row in a traversal | Up and Down skip it. | `lunatui-widgets/tests/tree.rs::up_and_down_walk_visible_rows_skipping_disabled_ones` |
| More rows than fit | The selected row remains visible. | `lunatui-widgets/tests/tree.rs::the_view_scrolls_so_the_selection_stays_on_screen` |

## Related

- [Named controls and agent actions](../named-controls.md)
- [Accordion](accordion.md) for sections with arbitrary body content

## Verified by

- `lunatui-widgets/tests/tree.rs::row_areas_match_the_rendered_rows_for_hit_testing`
- `lunatui-widgets/tests/agent_act_widgets.rs::an_agent_opens_a_tree_branch_then_selects_a_child_that_was_hidden`
