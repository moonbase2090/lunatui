# Block

A frame with optional borders, titles and padding, drawn around content the application draws inside it.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Block`, `lunatui_widgets::Alignment`, `lunatui_widgets::TitlePosition` |
| Crate | `lunatui-widgets` |
| Feature | always on |
| Source | `lunatui-widgets/src/block.rs` |
| Role | `AccessibilityRole::Text` when registered with `control` |
| Agent actions | none |
| State | none |
| Checked at | 0.1.51 |

## When to use

Use `Block` to put a border and a title around a region, or to inset content with padding. It draws the frame only; the application draws the content in `inner(area)`. For a tab strip, use [`Tabs`](tabs.md). For collapsible sections, use [`Accordion`](accordion.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Block, BorderType, Paragraph, Widget};

let block = Block::bordered()
    .border_type(BorderType::Rounded)
    .title("Deploy");
let area = Rect::new(0, 0, 40, 8);
block.render(area, &mut cx);
Paragraph::new("Ready to send").render(block.inner_for(area, cx.theme()), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | No borders, no titles, no padding | A frame that draws nothing but its style. |
| `bordered` | All four borders | A frame with every border. |
| `borders` | none for `new` | Chooses which edges have a border. |
| `border_style` | `Style::new()` | The style of the border cells. |
| `border_type` | the theme's `[shape]`, starting from `BorderType::Plain` | The border glyph set: plain, rounded, double or thick. Setting it makes the block ignore the theme's `shape.border` and `shape.radius`. |
| `style` | `Style::new()` | The style applied to every cell of the area before the border is drawn. |
| `padding` | the theme's `[density]` padding in `inner_for`, zero in `inner` | Cells kept free inside the borders. Setting it makes `inner_for` ignore the theme. |
| `focused` | `false` | Draws the block in the theme's `[focus]` style. |
| `title` | none | Adds a title at the default position and alignment. |
| `title_top_aligned` | | Adds a top title with its own alignment. |
| `title_at` | | Adds a title with its own position, alignment and style. |
| `title_alignment` | `Alignment::Left` | The alignment of titles that do not set one. |
| `title_position` | `TitlePosition::Top` | The edge of titles that do not set one. |
| `title_style` | `Style::new()` | The style of titles that do not set one. |
| `title_inset` | `0` | Border cells kept between the left corner and left-aligned titles. |
| `control` | none | Registers the block as a `Text` named control when the frame has a hit map. |
| `inner` | | The content rectangle inside borders, titles and padding, ignoring the theme. |
| `inner_for` | | The content rectangle for a theme: like `inner`, with the theme's `density.pad_x` and `density.pad_y` when the block has no `padding` of its own. |

## Appearance and states

In Cell mode the border is drawn with the glyphs of its `BorderType`, and titles are written over the top or bottom edge. The block has no hover or disabled look of its own.

The theme's look (see [Theme file format](../theme-format.md)) changes the Cell form. With no look tables, which is the `classic` preset and every older theme file, the block draws as described above.

| Theme setting | Effect on the block |
|---|---|
| `shape.border` | `thin`, `thick` or `double` lines; `none` leaves the border cells blank, so the content does not move. |
| `shape.radius` | `rounded` gives thin borders `╭╮╰╯` corners; `square` gives `┌┐└┘`. Thick and double lines have no rounded form. |
| `shape.glyphs = "ascii"` | `+`, `-` and `\|`, even with an explicit `border_type`. |
| `focus.style` on a `focused` block | `outline`: the border in the focus color. `thick`: a bold thick border in the focus color. `glow`: as `outline`, bold, with the border cells tinted `focus.glow` percent toward the focus color in truecolor. `underline`: a `━` bottom edge in the focus color. `bracket`: `[` and `]` on the side borders at the middle row. `bar`: a `▌` left edge. ASCII uses `=` and `\|`. |
| `focus.color` | The token for focus marks; `focus.ring` when unset. |
| `contrast = "high"` | A focused block without a `focus.style` is drawn `thick`. |

A `focused` block under the classic look draws the same as an unfocused one. In Graphite mode the hairline outline replaces the border glyphs, so `[shape]` and `[focus]` apply only to the Cell form.

In Graphite mode, when the frame's sink can place pixels under text and the block has all four borders, the border is one hairline rounded outline through the middle of the border cells, drawn under the cell text. A title is drawn in the proportional font at the same cell position it would take in Cell mode, with the line cut away behind it. The border glyphs and the title cells are not written. Without a sink that can place pixels under text, or with fewer than four borders, the block draws exactly its Cell form. `border_style` colors the outline and `title_style` colors the titles; a color left at its default uses the theme's text color, softened for the outline.

## Layout

`measure` asks for at least two columns and two rows. `inner` removes one cell for each border or title edge, then the padding. `inner_for` does the same with the theme's `[density]` padding when the block has none of its own: `compact` 0, `comfortable` one column on each side, `spacious` two columns and one row; `pad_x` and `pad_y` override the scale. A title edge counts as a row even without a border. The pixel form uses the same cells, so `inner` is the same in both modes and the content does not move.

## Input and state

`Block` takes no input and keeps no state. Draw it, then draw the content in `inner(area)`.

## Named control and agent

With `control(id)` and a hit map attached, the block registers one control with the role `Text`. Its name and its value are the first title that is not blank, so an agent reads the title. A block with no title registers nothing. The control takes no action. It is the same control in Cell and Graphite mode.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Title longer than the band | It is cut at the band's end. | `lunatui-widgets/tests/block.rs::long_title_is_clipped_to_title_band` |
| Title inset | Border cells stay before a left-aligned title. | `lunatui-widgets/tests/block.rs::title_inset_keeps_border_cells_before_a_left_title` |
| Top and bottom titles | Each sits on its own edge. | `lunatui-widgets/tests/block.rs::bottom_title_sits_on_the_bottom_border_next_to_a_top_title` |
| Same border and title as a reference renderer | The cells match. | `lunatui-widgets/tests/block_ratatui.rs::titled_block_matches_ratatui` |
| Graphite mode with all borders | One image under the text, no border glyphs, the line cut behind the title. | `lunatui-widgets/tests/graphite_frames.rs::a_block_draws_a_hairline_card_under_its_text_with_the_title_cut_into_the_line` |
| Sink cannot place pixels under text, or fewer than four borders | The Cell form is drawn. | `lunatui-widgets/tests/graphite_frames.rs::a_block_whose_sink_cannot_put_pixels_under_text_draws_cells` |
| Pixels not shown | The cells are identical to Cell mode. | `lunatui-widgets/tests/graphite_frames.rs::every_widget_keeps_its_cell_output_when_pixels_are_not_shown` |
| No look tables | The same cells as before theme files had a look, in truecolor, 256 and 16 colors. | `lunatui-widgets/tests/theme_look.rs::themes_without_look_tables_draw_as_before` |
| Each border weight and radius | Matches its golden file in three color depths. | `lunatui-widgets/tests/theme_look.rs::every_border_and_radius_matches_its_golden` |
| Explicit `border_type` with a theme shape | The explicit type wins; ASCII still applies. | `lunatui-widgets/tests/theme_look.rs::an_explicit_border_type_wins_over_the_shape_but_not_over_ascii` |
| Each focus style | Marks only the focused block and matches its golden file. | `lunatui-widgets/tests/theme_look.rs::focus_styles_mark_only_the_focused_block` |
| Glow in 256 or 16 colors | No tint; the bold border in the focus color is the mark. | `lunatui-widgets/tests/theme_look.rs::glow_tints_the_border_in_truecolor_only` |
| Density padding, and an explicit padding | `inner_for` insets by the theme; an explicit padding wins. | `lunatui-widgets/tests/theme_look.rs::density_changes_padding_and_list_rows` |
| Agent reads the title | The same `Text` control in both modes; none without a title. | `lunatui-widgets/tests/graphite_frames.rs::an_agent_reads_a_blocks_title_whichever_way_it_is_drawn` |

## Related

- [Theme file format](../theme-format.md)
- [Named controls and agent actions](../named-controls.md)
- [Tabs](tabs.md) and [Accordion](accordion.md), which draw in Graphite mode the same way
- [Graphite mode design](../graphite-mode-design.md)

## Verified by

- `lunatui-widgets/tests/block.rs::bordered_block_styled_snapshot`
- `lunatui-widgets/tests/theme_look.rs::themes_without_look_tables_draw_as_before`
- `lunatui-widgets/tests/theme_look.rs::every_border_and_radius_matches_its_golden`
- `lunatui-widgets/tests/theme_look.rs::every_focus_style_matches_its_golden`
- `lunatui-widgets/tests/theme_look.rs::every_density_matches_its_golden`
- `lunatui-widgets/tests/block_ratatui.rs::plain_bordered_block_matches_ratatui`
- `lunatui-widgets/tests/graphite_frames.rs::a_block_draws_a_hairline_card_under_its_text_with_the_title_cut_into_the_line`
