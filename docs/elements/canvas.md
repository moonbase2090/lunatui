# Canvas

A free-form drawing surface: shapes and text placed by coordinates, drawn with sub-cell markers or antialiased pixels.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Canvas`, `lunatui_widgets::canvas::Context`, `lunatui_widgets::canvas::Painter`, `lunatui_widgets::canvas::Shape`, `lunatui_widgets::canvas::Points`, `lunatui_widgets::canvas::Line`, `lunatui_widgets::canvas::Rectangle`, `lunatui_widgets::canvas::Circle` |
| Crate | `lunatui-widgets` |
| Feature | `canvas` (on by default, because the default feature `pixel-canvas` enables it; part of `all-widgets`); `pixel-canvas` adds native pixels |
| Source | `lunatui-widgets/src/canvas.rs` |
| Role | `Chart` when registered by the application |
| Agent actions | `SetChartRenderMode` when registered by the application |
| State | none; the paint closure runs on every render |
| Checked at | 0.1.50 |

## When to use

Use `Canvas` for a drawing that is not a chart: a map, a diagram, a clock face, a custom gauge. You decide coordinates and shapes. For data with axes and a legend, use [`chart.md`](chart.md). For shares of a whole, use [`pie-chart.md`](pie-chart.md). For graphs of nodes, use `NodeGraph`.

## Quick start

```rust,ignore
use lunatui_core::{Rect, Style};
use lunatui_widgets::canvas::Line;
use lunatui_widgets::{Canvas, Marker, Widget};

Canvas::new(|ctx| {
    ctx.draw(&Line { x1: 0.0, y1: 0.0, x2: 1.0, y2: 1.0, style: Style::new() });
})
.x_bounds([0.0, 1.0])
.y_bounds([0.0, 1.0])
.marker(Marker::Block)
.render(Rect::new(0, 0, 4, 2), &mut cx);
```

This draws `  ██` over `██  `.

## Construction

`Canvas`:

| Method | Default | Effect |
|---|---|---|
| `new` | bounds `0.0` to `1.0` on both axes, `Marker::Braille`, pixels on, `Normal` | A canvas that calls the closure on every render. |
| `x_bounds` | `[0.0, 1.0]` | The range of `x` the canvas shows. A zero-width range draws nothing; a reversed range flips the axis. |
| `y_bounds` | `[0.0, 1.0]` | The same for `y`. |
| `marker` | `Marker::Braille` | The glyphs the drawing is made of: `Dot`, `Block`, `HalfBlock`, `Quadrant`, `Sextant` or `Braille`. |
| `pixels` | `true` | Uses native pixels when a measured image target is available. `false` keeps the cell drawing. |
| `background` | cells reset to the default style | The style the area is reset to before anything is drawn. |
| `state` | `WidgetState::Normal` | The theme look for drawing with no explicit style. |

`Context` is what the closure receives:

| Method | Effect |
|---|---|
| `draw` | Draws a `Shape` into the current layer. |
| `marker` | Sets the marker for the shapes drawn next. Use a block marker for fills, then switch back to braille for outlines. |
| `layer` | Starts a new layer. A cell a later layer draws in replaces what an earlier layer drew there. |
| `print` | Prints text with its first cell at `(x, y)`, over every layer. |
| `x_bounds` | The `x` range the canvas shows. |
| `y_bounds` | The `y` range the canvas shows. |

`Painter` is what a `Shape` receives: `point` plots a point, `line` plots a straight line clipped to the bounds, and `resolution` returns the dots across and down, which depends on the marker. The built-in shapes are `Points` (a slice of coordinates and a style), `Line`, `Rectangle` (an outline, lower-left corner and extents) and `Circle` (an outline, radius in canvas units). Implement `Shape` for your own type to draw through the `Painter`.

## Appearance and states

A shape uses the style you give it. A drawing with no color takes the text color of the theme; an explicit style wins. `Disabled` dims everything. Per point, the last style drawn in a cell wins. A later layer replaces whole cells, while native pixels composite the pixels each shape covers, in drawing order. Labels are drawn over every layer and keep the background.

With native pixels, outlines are smooth and circles are continuous curves; block markers keep their point-fill footprints. The cell result is used instead, from the same callback and without calling it again, when styles are unsupported, limits are reached, the image is rejected, metrics are missing, or the protocol cannot put an image below a visible label.

## Layout

The canvas fills the area it is given and rewrites every cell of it. `measure` takes all the available space. Points outside the bounds are dropped and lines are clipped. A non-finite coordinate is skipped. Labels are placed by their first cell, clipped at the area's edge, dropped outside the bounds, and stop at the area edge even in a wider grid.

## Input and state

`Canvas` takes no events and keeps no state. The closure runs on every render, so it must be cheap to run and borrow what it draws from the application's state. For interaction, the application maps pointer cells back to coordinates itself.

## Named control and agent

`Canvas::chart_render_mode` overrides the session mode. `Canvas::render_chart` draws the widget and returns the requested, effective, and supported modes. To expose the setting to agents, [register a chart control](../named-controls.md#query-and-change-chart-render-modes).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Block lines | Run cell by cell. | `lunatui-widgets/tests/canvas.rs::block_lines_run_cell_by_cell` |
| Braille lines | Keep one dot per major tick when reversed. | `lunatui-widgets/tests/canvas.rs::braille_lines_keep_one_dot_per_major_tick_when_reversed` |
| Each marker | Has its own grain. | `lunatui-widgets/tests/canvas.rs::each_marker_has_its_own_grain` |
| Braille points | One dot each. | `lunatui-widgets/tests/canvas.rs::braille_points_set_one_dot_each` |
| Quadrant and half-block points | Draw their glyphs. | `lunatui-widgets/tests/canvas.rs::quadrant_and_half_block_points` |
| Sextant points | Draw their glyphs. | `lunatui-widgets/tests/canvas.rs::sextant_points_and_combinations` |
| Rectangles and circles | Outlines. | `lunatui-widgets/tests/canvas.rs::rectangles_circles_and_points` |
| Layers | A later layer replaces the cell it shares. | `lunatui-widgets/tests/canvas.rs::a_later_layer_replaces_the_cell_it_shares` |
| Marker switch | Blocks for fills and braille for lines. | `lunatui-widgets/tests/canvas.rs::context_can_use_blocks_for_fills_and_braille_for_lines` |
| Labels | At their cell, over the drawing. | `lunatui-widgets/tests/canvas.rs::labels_sit_at_their_cell_and_cover_the_drawing` |
| Labels at the edge | Clipped; dropped outside the bounds. | `lunatui-widgets/tests/canvas.rs::labels_are_clipped_at_the_edge_and_dropped_outside_the_bounds` |
| Lines | Clipped to the bounds. | `lunatui-widgets/tests/canvas.rs::lines_are_clipped_to_the_bounds` |
| Reversed or empty bounds | Flip, or draw nothing. | `lunatui-widgets/tests/canvas.rs::reversed_bounds_flip_and_empty_bounds_draw_nothing` |
| Non-finite coordinates | Skipped. | `lunatui-widgets/tests/canvas.rs::non_finite_coordinates_are_skipped` |
| Big circles | Stay unbroken. | `lunatui-widgets/tests/canvas.rs::big_circles_stay_unbroken` |
| Unstyled drawing | Uses the text color; explicit styles win. | `lunatui-widgets/tests/canvas.rs::unstyled_drawing_uses_the_text_color_and_explicit_styles_win` |
| Per-point styles | The last one in a cell wins. | `lunatui-widgets/tests/canvas.rs::styles_are_per_point_and_the_last_one_in_a_cell_wins` |
| Disabled and background | Dims; the background fills every cell. | `lunatui-widgets/tests/canvas.rs::disabled_dims_and_the_background_fills_every_cell` |
| Second render | Nothing remains of the first. | `lunatui-widgets/tests/canvas.rs::a_second_render_leaves_nothing_of_the_first` |
| Tiny areas | No panic. | `lunatui-widgets/tests/canvas.rs::degenerate_areas_do_not_panic` |
| Bounds in the closure | Reported to the paint closure. | `lunatui-widgets/tests/canvas.rs::bounds_are_reported_to_the_paint_closure` |
| Custom shapes | Paint through the painter. | `lunatui-widgets/tests/canvas.rs::custom_shapes_paint_through_the_painter` |
| `measure` | Takes all the room. | `lunatui-widgets/tests/canvas.rs::measure_takes_all_the_room` |
| Reference canvas | Non-braille shapes, small circles, layers and labels match. | `lunatui-widgets/tests/canvas_ratatui.rs::non_braille_shapes_match_the_reference_canvas` |
| Native pixels | Antialiased; the callback and a custom shape run once. | `lunatui-widgets/tests/pixel_canvas.rs::default_canvas_draws_native_aa_and_runs_callback_and_custom_shape_once` |
| Rejected pixels | The complete cell result, with no callback replay. | `lunatui-widgets/tests/pixel_canvas.rs::rejected_submission_uses_the_complete_cell_result_without_callback_replay` |
| Layers in pixels | Keep uncovered earlier pixels; cells replace whole cells. | `lunatui-widgets/tests/pixel_canvas.rs::native_layers_keep_uncovered_earlier_pixels_while_cells_replace_whole_cells` |
| Labels on immediate protocols | Fall back to cells. | `lunatui-widgets/tests/pixel_canvas.rs::immediate_protocols_fall_back_for_visible_labels_including_whitespace` |
| Circles in pixels | Continuous curves. | `lunatui-widgets/tests/pixel_canvas.rs::circles_are_continuous_native_curves_and_negative_radius_preserves_geometry` |
| Operation limit | Accepts the boundary, then falls back without replay. | `lunatui-widgets/tests/pixel_canvas.rs::operation_limit_accepts_the_boundary_then_falls_back_without_replaying` |
| Agent reads the drawing | No role or action exists for it. | `no test yet` |

## Related

- [`chart.md`](chart.md): data on axes.
- [`pie-chart.md`](pie-chart.md): shares of a whole.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/canvas.rs::block_lines_run_cell_by_cell`
- `lunatui-widgets/tests/canvas.rs::a_later_layer_replaces_the_cell_it_shares`
- `lunatui-widgets/tests/pixel_canvas.rs::default_canvas_draws_native_aa_and_runs_callback_and_custom_shape_once`
