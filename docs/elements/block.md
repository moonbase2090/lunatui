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
| Checked at | 0.1.49 |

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
Paragraph::new("Ready to send").render(block.inner(area), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | No borders, no titles, no padding | A frame that draws nothing but its style. |
| `bordered` | All four borders | A frame with every border. |
| `borders` | none for `new` | Chooses which edges have a border. |
| `border_style` | `Style::new()` | The style of the border cells. |
| `border_type` | `BorderType::Plain` | The border glyph set: plain, rounded, double or thick. |
| `style` | `Style::new()` | The style applied to every cell of the area before the border is drawn. |
| `padding` | zero | Cells kept free inside the borders. |
| `title` | none | Adds a title at the default position and alignment. |
| `title_top_aligned` | | Adds a top title with its own alignment. |
| `title_at` | | Adds a title with its own position, alignment and style. |
| `title_alignment` | `Alignment::Left` | The alignment of titles that do not set one. |
| `title_position` | `TitlePosition::Top` | The edge of titles that do not set one. |
| `title_style` | `Style::new()` | The style of titles that do not set one. |
| `title_inset` | `0` | Border cells kept between the left corner and left-aligned titles. |
| `control` | none | Registers the block as a `Text` named control when the frame has a hit map. |
| `inner` | | The content rectangle inside borders, titles and padding. |

## Appearance and states

In Cell mode the border is drawn with the glyphs of its `BorderType`, and titles are written over the top or bottom edge. The block has no focus, hover or disabled look of its own.

In Graphite mode, when the frame's sink can place pixels under text and the block has all four borders, the border is one hairline rounded outline through the middle of the border cells, drawn under the cell text. A title is drawn in the proportional font at the same cell position it would take in Cell mode, with the line cut away behind it. The border glyphs and the title cells are not written. Without a sink that can place pixels under text, or with fewer than four borders, the block draws exactly its Cell form. `border_style` colors the outline and `title_style` colors the titles; a color left at its default uses the theme's text color, softened for the outline.

## Layout

`measure` asks for at least two columns and two rows. `inner` removes one cell for each border or title edge, then the padding. A title edge counts as a row even without a border. The pixel form uses the same cells, so `inner` is the same in both modes and the content does not move.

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
| Agent reads the title | The same `Text` control in both modes; none without a title. | `lunatui-widgets/tests/graphite_frames.rs::an_agent_reads_a_blocks_title_whichever_way_it_is_drawn` |

## Related

- [Named controls and agent actions](../named-controls.md)
- [Tabs](tabs.md) and [Accordion](accordion.md), which draw in Graphite mode the same way
- [Graphite mode design](../graphite-mode-design.md)

## Verified by

- `lunatui-widgets/tests/block.rs::bordered_block_styled_snapshot`
- `lunatui-widgets/tests/block_ratatui.rs::plain_bordered_block_matches_ratatui`
- `lunatui-widgets/tests/graphite_frames.rs::a_block_draws_a_hairline_card_under_its_text_with_the_title_cut_into_the_line`
