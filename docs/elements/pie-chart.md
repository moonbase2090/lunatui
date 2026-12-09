# PieChart

A pie or donut of labeled slices with a legend, drawn with sub-cell glyphs or, with `PixelPieChart`, as an antialiased image.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::PieChart`, `lunatui_widgets::PieSlice`, `lunatui_widgets::PieLayout`, `lunatui_widgets::PixelPieChart` |
| Crate | `lunatui-widgets` |
| Feature | `pie-chart` (on by default, because the default feature `pixel-pie-chart` enables it; part of `all-widgets`); `pixel-pie-chart` adds `PixelPieChart` |
| Source | `lunatui-widgets/src/pie_chart.rs`, `lunatui-widgets/src/pie_chart/pixel.rs` |
| Role | `Chart`: inside a `NamedControl` for its data, or registered by the application with its render-mode state |
| Agent actions | `set_chart_render_mode` when registered with its render-mode state; none otherwise |
| State | none; the application owns the slices, the highlight and the reveal |
| Checked at | 0.1.49 |

## When to use

Use `PieChart` for shares of a whole with a handful of slices: disk use by type, requests by status. The reader sees proportions and reads exact numbers from the legend. For many categories, or for comparing values, use [`bar-chart.md`](bar-chart.md). For a trend, use [`chart.md`](chart.md). Use `PixelPieChart` when the terminal can show images and you want smooth edges; it falls back to Braille cells on its own.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{PieChart, PieSlice, Widget};

let chart = PieChart::new([
    PieSlice::new("api", 60.0),
    PieSlice::new("jobs", 40.0),
])
.donut(0.5)
.center("100");
chart.render(Rect::new(0, 0, 30, 10), &mut cx);

// Pointer: which slice is under this cell?
let hit = chart.slice_at(Rect::new(0, 0, 30, 10), column, row);
```

## Construction

`PieChart`:

| Method | Default | Effect |
|---|---|---|
| `new` | `Marker::HalfBlock`, full pie, start at twelve o'clock, fully revealed, legend on, cell aspect `2.0` | A chart of slices. |
| `marker` | `Marker::HalfBlock` | The disc glyphs. `HalfBlock`, `Quadrant` and `Sextant` put up to two slice colors in a cell; `Braille` draws dots in the color of the slice covering most of the cell; `Block` and `Dot` take one sample per cell. |
| `donut` | `0.0` | A hole of this fraction of the radius, clamped from `0.0` to `0.9`. |
| `start_angle` | `0.0` | Degrees clockwise from twelve o'clock where the first slice starts. |
| `reveal` | `1.0` | How much of the circle the slices fill, from `0.0` to `1.0`, for a sweep-in intro. The rest of the ring is a `Surface1` track. |
| `highlight` | none | The slice pulled out from the center. |
| `legend` | `true` | Whether the legend is drawn. |
| `cell_aspect` | `2.0` | How many times taller than wide a cell is, clamped from `0.5` to `4.0`, so the disc is round. |
| `center` | none | Bold text in the middle of a donut. |
| `caption` | none | Dim text under the center text. |
| `state` | `WidgetState::Normal` | The look of the legend and slice colors. |
| `total` | | The sum of the slice values. |
| `percents` | | Whole percentages that add up to 100, or all zero for a zero total. |
| `layout` | | Returns a `PieLayout` with the disc rectangle and the legend rectangle in an area. |
| `slice_at` | | The slice index drawn at a cell, or `None`. |

`PieSlice::new` takes a legend label and a value; negative and NaN values count as zero. `color` fills the slice with a color of your own, and `value` reads it back. `PieLayout` has two public fields, `pie` and `legend`, and is `non_exhaustive`.

`PixelPieChart`:

| Method | Default | Effect |
|---|---|---|
| `new` | pixels on | Owns the pixel rendering of a `PieChart` under a unique, stable `ImageId`. |
| `pixels` | `true` | `false` selects the Braille fallback. |
| `chart` | | The `PieChart` it draws, for layout and hit testing. |
| `set_chart` | | Replaces the chart. Changed inputs invalidate the raster cache. |

## Appearance and states

Slices run clockwise from the start angle. Colors come from the theme: `Accent`, `FocusRing`, `Warn`, `Fail` and `Ok`, then blends of pairs of them, then `TextPrimary`. A color too close to one already chosen, or to `Surface0` or `Surface1`, is skipped, so neighbors stay apart in any theme and the last slice never repeats the first color. A slice `color` replaces its palette color. The legend lists each slice with a swatch, its label and a whole percentage. When focused, the highlighted legend row is bold and marked in the `FocusRing` token. When disabled, slice colors are muted toward `Surface0` and nothing is pulled out. Center text is bold and the caption is dim, and both are cut to the hole.

`PixelPieChart` draws the disc as an antialiased image sized from the terminal's measured cell metrics, and the swatches as circles when the presenter accepts them. It uses Braille cells when metrics are missing, the image is rejected, limits are reached, or the protocol cannot place an image below existing text. Keep one instance per stable image id.

## Layout

The disc is fitted to the area using the cell aspect. The legend goes to the right of the disc, or under it when that leaves a bigger disc, and is centered in the spare room. Its width is the longest label plus seven cells. Long labels are cut and legend rows stop at the area's edge. Without a legend the disc is centered. `measure` covers the disc and the legend. An empty total draws nothing. A full pie shows no center text.

## Input and state

`PieChart` takes no events and keeps no state. The application keeps the slices and the highlight, steps `reveal` for an intro, and uses `slice_at` for hover and clicks; the hit test reads the middle of a cell. `PixelPieChart` keeps only its raster cache.

## Named control and agent

Wrap the pie in `NamedControl::new(id, AccessibilityRole::Chart, &pie).name(...)` and an agent reads it. The control's value is one line per fact: `total:`, `highlight:` with the highlighted slice's label when there is one, then one `slice 0 Rust:` line per slice with its value and its whole percent, the same percent the legend shows. `PixelPieChart` reads the same as the pie it draws. See [named controls](../named-controls.md).

`PieChart::chart_render_mode` overrides the session mode. `PieChart::render_chart` draws the widget and returns the requested, effective, and supported modes. `PixelPieChart` uses the same API. To let an agent read and switch the mode, [register a chart control](../named-controls.md#query-and-change-chart-render-modes); to give one control both the data and the mode, add the widget's `control_value` and `control_range` to that registration.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Full pie | A round disc. | `lunatui-widgets/tests/pie_chart.rs::a_full_pie_fills_a_round_disc` |
| Direction | Slices run clockwise from twelve o'clock. | `lunatui-widgets/tests/pie_chart.rs::slices_run_clockwise_from_twelve_oclock` |
| `start_angle` | Turns the slices. | `lunatui-widgets/tests/pie_chart.rs::the_start_angle_turns_the_slices` |
| Half blocks | Two slices in one cell. | `lunatui-widgets/tests/pie_chart.rs::half_blocks_put_two_slices_in_one_cell` |
| Quadrants | The edge in quarter cells. | `lunatui-widgets/tests/pie_chart.rs::quadrants_draw_the_edge_in_quarter_cells` |
| Sextants and dots | Their own glyphs. | `lunatui-widgets/tests/pie_chart.rs::sextants_and_dots_use_their_own_glyphs` |
| Braille | The disc in dots. | `lunatui-widgets/tests/pie_chart.rs::braille_draws_the_disc_in_dots` |
| Donut | A hole for the center text. | `lunatui-widgets/tests/pie_chart.rs::a_donut_cuts_a_hole_for_the_center_text` |
| Caption | Under the center text; both cut to the hole. | `lunatui-widgets/tests/pie_chart.rs::the_caption_sits_under_the_center_text_and_both_are_cut_to_the_hole` |
| Full pie center text | None. | `lunatui-widgets/tests/pie_chart.rs::a_full_pie_shows_no_center_text` |
| Partial `reveal` | A track for the rest. | `lunatui-widgets/tests/pie_chart.rs::a_partial_reveal_leaves_a_track_for_the_rest` |
| `reveal` | Shrinks every slice in proportion. | `lunatui-widgets/tests/pie_chart.rs::a_reveal_shrinks_every_slice_in_proportion` |
| Empty total | Nothing is drawn. | `lunatui-widgets/tests/pie_chart.rs::nothing_is_drawn_for_an_empty_total` |
| `highlight` | Pulls the slice out. | `lunatui-widgets/tests/pie_chart.rs::the_highlight_pulls_its_slice_out_from_the_center` |
| Highlight past the last slice | Pulls nothing. | `lunatui-widgets/tests/pie_chart.rs::a_highlight_just_past_the_last_slice_pulls_nothing` |
| Disabled | Mutes the slices; pulls nothing. | `lunatui-widgets/tests/pie_chart.rs::a_disabled_chart_mutes_the_slices_and_pulls_nothing` |
| Palette | Skips tokens too close to ones already used. | `lunatui-widgets/tests/pie_chart.rs::slice_colors_skip_tokens_too_close_to_ones_already_used` |
| Last slice | Never repeats the first color. | `lunatui-widgets/tests/pie_chart.rs::the_last_slice_never_repeats_the_first_color` |
| Slice color | Replaces the palette. | `lunatui-widgets/tests/pie_chart.rs::a_slice_color_replaces_the_palette` |
| Legend beside | When that leaves more room. | `lunatui-widgets/tests/pie_chart.rs::the_legend_goes_beside_the_disc_when_that_leaves_more_room` |
| Legend under | When that leaves more room. | `lunatui-widgets/tests/pie_chart.rs::the_legend_goes_under_the_disc_when_that_leaves_more_room` |
| No legend | The disc is centered. | `lunatui-widgets/tests/pie_chart.rs::without_a_legend_the_disc_is_centered` |
| `cell_aspect` | Keeps the disc round and is clamped. | `lunatui-widgets/tests/pie_chart.rs::the_cell_aspect_keeps_the_disc_round_and_is_clamped` |
| Legend rows | Each slice with its share. | `lunatui-widgets/tests/pie_chart.rs::the_legend_lists_each_slice_with_its_share` |
| Focused legend row | Bold and marked. | `lunatui-widgets/tests/pie_chart.rs::the_highlighted_legend_row_is_bold_and_marked_when_focused` |
| Long labels | Cut; rows stop at the area. | `lunatui-widgets/tests/pie_chart.rs::long_labels_are_cut_and_rows_stop_at_the_area` |
| `percents` | Add up to 100. | `lunatui-widgets/tests/pie_chart.rs::percents_add_up_to_one_hundred` |
| `slice_at` | Finds the slice under a cell. | `lunatui-widgets/tests/pie_chart.rs::slice_at_finds_the_slice_under_a_cell` |
| `slice_at` | Reads the middle of the cell. | `lunatui-widgets/tests/pie_chart.rs::slice_at_reads_the_middle_of_the_cell` |
| `measure` | Covers the disc and the legend. | `lunatui-widgets/tests/pie_chart.rs::measure_covers_the_disc_and_the_legend` |
| Settings | Clamp their inputs. | `lunatui-widgets/tests/pie_chart.rs::settings_clamp_their_inputs` |
| Tiny area | Keeps what fits of the legend. | `lunatui-widgets/tests/pie_chart.rs::a_tiny_area_keeps_what_fits_of_the_legend` |
| Pixel edge | Blended; the hole keeps the panel. | `lunatui-widgets/tests/pixel_pie_chart.rs::circular_edge_is_blended_and_hole_preserves_the_panel` |
| Pixel cell aspect | Follows the measured cell. | `lunatui-widgets/tests/pixel_pie_chart.rs::native_circle_uses_the_measured_terminal_cell_aspect` |
| Raster cache | Tracks values, colors and backdrop. | `lunatui-widgets/tests/pixel_pie_chart.rs::raster_cache_tracks_values_colors_and_backdrop_without_caller_revisions` |
| Rejected or excessive targets | Render the same Braille. | `lunatui-widgets/tests/pixel_pie_chart.rs::rejected_missing_or_excessive_targets_render_the_same_braille` |
| `pixels(false)` | Braille, no submission. | `lunatui-widgets/tests/pixel_pie_chart.rs::explicit_pixel_opt_out_renders_braille_without_submission` |
| Native legend | Real circles over each row's background. | `lunatui-widgets/tests/pixel_pie_chart.rs::native_legend_has_real_circles_and_preserves_each_row_background` |
| Late legend rejection | Keeps the native pie and the cell legend. | `lunatui-widgets/tests/pixel_pie_chart.rs::late_legend_rejection_keeps_native_pie_and_the_original_cell_legend` |
| Agent reads the slices | The value gives the total, the highlight and each slice with its percent. | `lunatui-widgets/tests/agent_read_charts.rs::an_agent_reads_a_pie_s_slices_their_shares_and_the_highlight` |
| `PixelPieChart` read by an agent | Reads the same as its pie, and a disabled pie lists `disabled`. | `lunatui-widgets/tests/agent_read_charts.rs::a_pixel_pie_reads_the_same_as_the_pie_it_draws` |

## Related

- [`bar-chart.md`](bar-chart.md): compare values.
- [`chart.md`](chart.md): trends on axes.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/pie_chart.rs::slices_run_clockwise_from_twelve_oclock`
- `lunatui-widgets/tests/pie_chart.rs::percents_add_up_to_one_hundred`
- `lunatui-widgets/tests/pixel_pie_chart.rs::circular_edge_is_blended_and_hole_preserves_the_panel`
