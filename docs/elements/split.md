# Split

A `SplitTree` divides a rectangle into resizable panes and supplies the divider lines and hit areas.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::SplitTree`, `lunatui_widgets::SplitLayout`, `lunatui_widgets::SplitDrag`, `lunatui_widgets::SplitAxis`, `lunatui_widgets::PaneArea`, `lunatui_widgets::PaneId`, `lunatui_widgets::Divider`, `lunatui_widgets::DividerId`, `lunatui_widgets::SplitSpecError` |
| Crate | `lunatui-widgets` |
| Feature | Always on; `split-keys` adds cell-based resize and divider lookup, `split-persist` adds spec parsing and writing. |
| Source | `lunatui-widgets/src/split.rs`, `lunatui-widgets/src/split/spec.rs` |
| Role | none |
| Agent actions | none |
| State | `SplitTree` owns pane geometry; `SplitDrag` owns the active pointer gesture. |
| Checked at | 0.1.46 |

## When to use

Use a split to show two or more independently drawn panes at once. Use [tabs](tabs.md) when each view should take the whole area in turn.

## Quick start

```rust,ignore
use lunatui_core::Style;
use lunatui_widgets::{Paragraph, SplitAxis, SplitDrag, SplitTree, Widget};

let (mut tree, inbox) = SplitTree::new();
tree.split(inbox, SplitAxis::Horizontal, 500);
let mut drag = SplitDrag::new();
let layout = tree.layout(area);

// On pointer down at (column, row):
drag.press(&tree, &layout, column, row);
// On later pointer motion use drag.drag(&mut tree, column, row).
let layout = tree.layout(area);
if let Some(rect) = layout.rect_of(inbox) {
    Paragraph::new("Inbox").render(rect, cx);
}
layout.render_dividers(Style::new(), drag.active(), Style::new(), cx);
```

Keep the tree and drag state between events. Draw each pane's contents into the rectangle associated with its ID.

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | One pane; no zoom | Create the tree and return its first pane ID. For `SplitDrag`, create an idle gesture. |
| `split` | Caller supplies axis and ratio | Keep the original pane first and insert a new pane second. The ratio is the first pane's share in thousandths, clamped to 0–1000. |
| `set_min` | Zero minimums | Set minimum sizes for the two sides of a divider. |
| `set_ratio`, `ratio` | Ratio supplied at split | Update or read the divider's share. |

## Appearance and states

`render_dividers` draws thin vertical or horizontal lines in the supplied style. Pass an active divider ID and a second style to draw its line heavy. Pane content, titles, focus and backgrounds belong to the application.

## Layout

Call `layout` with the allocated rectangle after changing the tree or resizing the terminal. Horizontal splits put panes side by side; vertical splits stack them. A divider takes one cell along the split axis when space permits. Each nested split divides its own rectangle. A zoomed pane gets the whole area and no divider.

The resulting layout exposes pane and divider rectangles. `pane_at` and `divider_at` hit-test screen coordinates; `rect_of` looks up a visible pane by ID. Pane IDs survive resizes. Divider IDs follow tree order and can change when the tree shape changes.

## Input and state

- `panes` returns pane IDs in tree order. Use `len`, `is_empty` and `contains` to inspect the tree. `close` gives the removed pane's space to its sibling and refuses the last pane.
- `zoom` takes an optional pane ID. `toggle_zoom` switches zoom on or off for a pane; `zoomed` reports the current ID.
- On a pointer press, call `press` with the current layout. On motion, `drag` updates the tree; `drag_with` accepts a change guard. `active` reports the grabbed divider. `release` keeps the new ratio; `cancel` restores the ratio at the press.
- With `split-keys`, find the enclosing divider on the desired axis with `divider_for`, then call `resize` with a signed cell displacement and the layout area.
- With `split-persist`, `to_spec` writes the tree, including zoom and minimum sizes. `from_spec` restores it or returns a `SplitSpecError`.

## Named control and agent

Pane and divider IDs identify layout objects. The split does not publish a named control or accept an agent action. An application can expose a named command such as “Grow details”, resolve the target divider from its current tree, and apply the same resize operation as its keyboard handler.

What a person does to a split, and what an agent can do about it:

| Human gesture | Agent action | Result | Test |
|---|---|---|---|
| Drag a divider to resize two panes | none yet | A gap: the split registers no control. The application can run the same resize behind a named command. | `lunatui-widgets/tests/split.rs::dragging_a_divider_resizes_to_the_exact_cell_under_the_pointer` |
| Resize with the keyboard | none yet | A gap, with the same workaround: the command calls `resize` with the displacement a key would give. | `lunatui-widgets/tests/split_keys.rs::growing_the_first_pane_moves_the_divider_right` |
| Zoom a pane, or leave zoom | none yet | A gap: the application calls `toggle_zoom` behind a named command. | `lunatui-widgets/tests/split.rs::zoom_gives_one_pane_everything_and_hides_the_dividers` |
| Close a pane | none yet | A gap: the application calls `close` behind a named command. | `lunatui-widgets/tests/split.rs::closing_a_pane_gives_its_space_to_its_sibling` |
| See pane sizes and the zoomed pane | none yet | A gap: nothing is published; `panes`, `zoomed` and the layout stay inside the application. | `no test yet` |

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Combined minimum sizes exceed available space | Layout uses the ratio. | `lunatui-widgets/tests/split.rs::minimums_that_cannot_both_fit_fall_back_to_the_ratio` |
| Cancel a drag | The original divider position returns. | `lunatui-widgets/tests/split.rs::cancel_puts_the_split_back` |
| Close the zoomed pane | Zoom ends. | `lunatui-widgets/tests/split_persist.rs::closing_the_zoomed_pane_clears_the_zoom_in_the_spec` |

## Related

- [ScrollView](scroll-view.md) for content larger than its pane
- [Named controls](../named-controls.md)

## Verified by

- `lunatui-widgets/tests/split.rs::dividers_draw_as_lines_and_the_active_one_in_its_own_style`
- `lunatui-widgets/tests/split_keys.rs::growing_the_first_pane_moves_the_divider_right`
- `lunatui-widgets/tests/split_persist.rs::a_restored_tree_lays_out_as_written`
