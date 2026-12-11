# LayoutDebug

A debugging overlay that outlines layout boxes with their sizes, to spot alignment bugs. It draws on top of a finished screen and takes no space.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::LayoutDebug` |
| Crate | `lunatui-widgets` |
| Feature | `layout-debug` (on by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/layout_debug.rs` |
| Role | none |
| Agent actions | none |
| State | none |
| Checked at | 0.1.50 |

## When to use

Use `LayoutDebug` while building a layout, to see which rectangle each region got and how large it is. It draws only outlines and labels, so it does not replace a `Block` or any real widget. Bind `enabled` to a key to turn it on and off without changing the call site.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{LayoutDebug, Widget};

let overlay = LayoutDebug::new()
    .named("nav", Rect::new(0, 0, 12, 4))
    .rect(Rect::new(12, 0, 20, 4))
    .enabled(debug_on);
overlay.render(Rect::new(0, 0, 32, 4), &mut cx);
```

Render it last, after every other widget.

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | enabled, no boxes | An overlay with nothing to draw. |
| `rect` | | Adds one box. |
| `named` | | Adds one box whose label starts with the name. |
| `rects` | | Adds every rectangle of an iterator, in order. |
| `solved` | | Adds the segments of a solved split; spacers are left out. |
| `enabled` | `true` | A disabled overlay draws nothing, and keeps its boxes. |

## Appearance and states

Each box gets a one-cell outline with corner glyphs and a bold `WxH` label in its top edge. A name goes in front of the size, as in `nav 12x3`. Control and zero-width characters are left out of names, and wide characters are measured by display width. Boxes take their color from a cycle of four theme tokens (`Accent`, `Ok`, `Warn`, `Fail`), so neighbors differ. An outline replaces only the glyph of the cells it sits on and keeps the background underneath, and the inside of a box is not touched. A box one cell wide or high draws a line, and a one-by-one box draws a dot.

## Layout

The widget draws only the part of each box that falls inside the render area, and draws nothing for a box outside it. A box with no width or no height draws nothing. The label is shown only when the box is at least two rows high and the label fits between the corners; otherwise it is dropped and the outline stays. `measure` returns a zero size.

## Input and state

None. The widget has no state, handles no input and is cheap to rebuild each frame.

## Named control and agent

`LayoutDebug` has no accessibility role and no agent action. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Outline and label | A box gets corners, edges and a `WxH` label. | `lunatui-widgets/tests/layout_debug.rs::outlines_a_box_and_labels_its_size` |
| Names | Come before the size. | `lunatui-widgets/tests/layout_debug.rs::names_come_before_the_size` |
| Label too long | Dropped, outline stays. | `lunatui-widgets/tests/layout_debug.rs::label_is_dropped_when_it_does_not_fit` |
| Background | Kept under the outline and inside the box. | `lunatui-widgets/tests/layout_debug.rs::outline_keeps_the_background_and_interior` |
| Colors | Neighbors differ, from theme tokens. | `lunatui-widgets/tests/layout_debug.rs::neighbors_get_different_colors_from_theme_tokens` |
| Disabled | Draws nothing and keeps the boxes. | `lunatui-widgets/tests/layout_debug.rs::enabled_switches_the_overlay_and_keeps_the_boxes` |
| Thin boxes | Lines and a dot. | `lunatui-widgets/tests/layout_debug.rs::degenerate_boxes_draw_lines_and_a_dot` |
| Render area | Nothing is drawn outside it. | `lunatui-widgets/tests/layout_debug.rs::nothing_is_drawn_outside_the_render_area` |
| Box past the grid | Does not panic. | `lunatui-widgets/tests/layout_debug.rs::boxes_past_the_grid_edge_do_not_panic` |
| Solved splits | Segments become boxes; spacers do not. | `lunatui-widgets/tests/layout_debug.rs::solved_segments_become_boxes_and_spacers_do_not` |
| `rects` | Adds each in order. | `lunatui-widgets/tests/layout_debug.rs::rects_adds_each_in_order` |
| Default | Enabled and empty. | `lunatui-widgets/tests/layout_debug.rs::default_is_enabled_and_empty` |
| `measure` | Takes no space. | `lunatui-widgets/tests/layout_debug.rs::takes_no_space` |
| Huge boxes | Cost only the visible edges. | `lunatui-widgets/tests/layout_debug.rs::huge_boxes_cost_only_the_visible_edges` |
| Wide names | Sized by display width, never over the border or cut by the area. | `lunatui-widgets/tests/layout_debug.rs::wide_label_never_overwrites_the_border` |
| Control characters | Left out of names. | `lunatui-widgets/tests/layout_debug.rs::control_and_zero_width_characters_are_left_out_of_names` |
| Label room | Boxes two rows high get a label, one row does not. | `lunatui-widgets/tests/layout_debug.rs::two_row_boxes_are_labeled_and_one_row_boxes_are_not` |
| Narrow boxes | Never underflow the label room. | `lunatui-widgets/tests/layout_debug.rs::narrow_boxes_never_underflow_the_label_room` |

## Related

- The README gallery section for `LayoutDebug` shows the overlay on a live screen.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/layout_debug.rs::outlines_a_box_and_labels_its_size`
- `lunatui-widgets/tests/layout_debug.rs::disabled_overlay_draws_nothing`
- `lunatui-widgets/tests/layout_debug.rs::solved_segments_become_boxes_and_spacers_do_not`
