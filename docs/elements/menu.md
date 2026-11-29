# Menu

A command bar with nested panels, keyboard mnemonics and a queue of selected command values.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Menu`, `lunatui_widgets::MenuItem`, `lunatui_widgets::MenuState`, `lunatui_widgets::MenuEvent` |
| Crate | `lunatui-widgets` |
| Feature | `nested-menu` |
| Source | `lunatui-widgets/src/nested_menu.rs` |
| Role | `AccessibilityRole::MenuItem` per registered item |
| Agent actions | `focus`, `select`, `activate` |
| State | `MenuState<T>` |
| Checked at | 0.1.46 |

## When to use

Use a menu to organize commands into groups and dispatch a value when the user chooses a leaf. For a hierarchy the user browses without dismissing it, use a [tree](tree.md).

## Quick start

```rust,ignore
use lunatui_runtime::Handle;
use lunatui_widgets::{Menu, MenuItem, MenuState, Widget};

let mut state = MenuState::new(vec![MenuItem::group("File", vec![
    MenuItem::item("Save", "save").mnemonic('s'),
])]);
state.activate();

// Keep state between events. The application consumes the commands it receives.
state.handle(&event);
let commands: Vec<_> = state.drain_events().collect();
Menu::new(&state).render(area, cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `item`, `group` | Enabled, no mnemonic | Create a leaf with command data or a group with ordered children. |
| `disabled`, `mnemonic` | False, none | Mark an item unavailable or bind its mnemonic character. |
| `new` | Inactive state, empty queue | Construct the state from the top-level items. Construct the view from a reference to that state. |
| `dropdown_width` | 20 cells | Set the width used to position dropdown panels. |
| `mnemonics` | True | Show or hide mnemonic underlines. Key handling belongs to the state. |
| `state` | Normal | Set the bar and panel appearance, including focused or disabled. |
| `controls` | None | Supply the first ID for visible named controls. |

## Appearance and states

The bar and panels use `TextPrimary` on `SurfaceRaised`. The highlighted item is bold in `Accent` in the normal state. Focused selection uses `TextMutedOnFocus` on `FocusFill`. Disabled items use dim `TextMuted`. To disable a command, mark the item itself disabled.

## Layout

Allocate room for the deepest panel you want to show. The bar occupies the top row; the open path determines the dropdowns below it and the nested panels alongside them. `measure` requests the available area, or zero if either dimension is zero. Wide labels clip at cell boundaries. For pointer input, `bar_item_at` returns the top-level index under the pointer.

## Input and state

`items` gives the roots. Each item exposes its `label`, `data`, `children`, `is_group`, `is_disabled` and `mnemonic_key`. Keep the state between frames. `is_active`, `selected_path` and `selected` describe the highlighted path.

- `activate` highlights the first enabled root; `open` highlights a particular enabled root. `push` enters a group's first enabled child; `pop` backs out one level.
- The `Handle` implementation accepts key presses and repeats. Plain arrows call the navigation behavior of `up`, `down`, `left` and `right`. Down from the bar enters a group. Left and Right move along the bar or change panel depth. Escape calls `reset` to dismiss.
- Enter or Space chooses the current item. `select` enters a group or queues a leaf's `MenuEvent::Selected`. Call `reset` after dispatch if the menu should close. `select_with` takes a change context for approval and provenance. Call `drain_events` once to consume queued commands.
- `press_mnemonic` invokes an enabled match or cycles between matches sharing a key. Use `press_mnemonic_with` for a guarded change. A refused command leaves the path and queue intact.

## Named control and agent

Call `controls(ItemControls::new(first))` and render into a context with a hit map. Each exposed label becomes a named `MenuItem`. IDs follow the entire tree in parent-first order and remain stable when a panel closes. Take the queued request with `Agent::take`. Subtract the first ID from the request ID to get its index; `path_of` resolves that index to a path.

For a select request, pass the index to `highlight_with` to highlight the item and expose its ancestors. For activation, pass it to `activate_with` to enter the group or dispatch the leaf. Use an agent-sourced change context when applying the request. Disabled items and their descendants cannot be chosen. An undrawn label is unavailable; identical visible names give an ambiguous name lookup.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Same mnemonic on two commands | Pressing it cycles between the matches without choosing. | `lunatui-widgets/tests/menu_mnemonics.rs::a_shared_mnemonic_moves_between_its_items_without_choosing` |
| Escape after a command was queued | Closing panels preserves queued events. | `lunatui-widgets/tests/nested_menu.rs::reset_closes_nested_levels_without_dropping_queued_actions` |
| Two visible items have the same name | Name-based action is ambiguous. | `lunatui-widgets/tests/agent_menu.rs::panels_that_show_the_same_name_make_act_ambiguous` |
| Agent action refused by the app | The menu keeps its current path and event queue. | `lunatui-widgets/tests/agent_menu.rs::a_refused_agent_action_leaves_the_path_and_the_queue_as_they_were` |

## Related

- [Named controls and agent actions](../named-controls.md)
- [Tabs](tabs.md) for switching views

## Verified by

- `lunatui-widgets/tests/nested_menu.rs::selecting_a_leaf_queues_an_action_until_drained`
- `lunatui-widgets/tests/agent_menu.rs::an_id_names_the_same_item_whichever_panels_are_open`
