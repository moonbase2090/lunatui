# BigText

Large letters drawn from a bitmap font, packed into terminal cells at one of seven pixel sizes.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::BigText`, `lunatui_widgets::BigTextFont`, `lunatui_widgets::PixelSize` |
| Crate | `lunatui-widgets` |
| Feature | `bigtext` |
| Source | `lunatui-widgets/src/big_text.rs`, `lunatui-widgets/src/big_text/graphite.rs` |
| Role | none of its own; wrap it in a `NamedControl` with `AccessibilityRole::Text` |
| Agent actions | none; an agent reads it |
| State | none |
| Checked at | 0.1.50 |

## When to use

Use `BigText` for a number, a clock or a short heading that should be seen from across a room: a timer, a score, a title screen. It draws digits, capital letters and a few marks; it is not a general text renderer. For ordinary text, use [`paragraph.md`](paragraph.md). For a number that a person edits, use [`number-input.md`](number-input.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Alignment, BigText, PixelSize, Widget};

BigText::new("12:30")
    .pixel_size(PixelSize::HalfHeight)
    .alignment(Alignment::Center)
    .render(Rect::new(0, 0, 40, 4), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | `Modified8x8` font, `PixelSize::Full`, left, themed | Large text. Control characters are skipped. |
| `pixel_size` | `PixelSize::Full` | How many cells each font pixel takes. See Layout. |
| `font` | `BigTextFont::Modified8x8` | `Modified8x8` draws digits, capitals and `:.-%`. `FiveBySeven` is a compact clock face for the digits and `:` made of full blocks. |
| `row_styles` | none | A style per bitmap row; the last style repeats for the rows after it. |
| `subcell_glyphs` | `false` | Reports that the terminal font has sextant and octant blocks. Without it, `Sextant` and `Octant` are drawn as `Quadrant`. |
| `style` | none | Paints with this style and turns theme colouring off. |
| `alignment` | `Alignment::Left` | Where the text sits across the area. Overflow is cut on the right. |
| `state` | `WidgetState::Normal` | The theme look used when `style` is not set. |
| `pixels` | `true` | Draws large smooth type in Graphite mode. Set it to `false` to keep the bitmap there too. |
| `row_glyphs` | | Writes the glyphs of one cell row into a buffer and returns the full row width. |

`PixelSize::cells` returns the columns and rows one character takes at that size.

## Appearance and states

Without `style`, the text is the `TextPrimary` token. `Focused` uses `Accent` in bold; `Disabled` uses `TextPrimary` dimmed. Hover, pressed, invalid and open look like normal. With `style`, that style is used exactly as given and `state` has no effect. `row_styles` replace the style per row of the font, which gives a gradient.

In Graphite mode, when the sink takes pixels, the text is drawn as large smooth type (the bundled UI font, semibold) in the rows the bitmap would fill, in the full width of the area. The text is drawn as written, so lowercase letters stay lowercase and every character the font has is drawn. It is one color, the first row's style when `row_styles` are set, and the type shrinks to fit when it is wider than the area. `alignment` places it across the area. A text with nothing visible keeps its cells. The cells under the type are blanked. In Cell mode, or when the sink declines, the bitmap output is unchanged.

`Modified8x8` draws digits, capital letters and `:.-%` on a seven by seven grid. Lowercase letters use the capital bitmap. Other printable ASCII is a hollow box, and anything else is blank. `FiveBySeven` draws only the digits and `:`; every other character is a blank glyph of the standard width.

## Layout

One character takes this many cells:

| `PixelSize` | Columns by rows | Notes |
|---|---|---|
| `Full` | 16 by 8 | Two columns per pixel; pixels are square. |
| `HalfHeight` | 8 by 4 | Two pixels stacked per cell; square. |
| `HalfWidth` | 4 by 8 | Pixels are not square. |
| `Quadrant` | 4 by 4 | A two by two block per cell. |
| `Sextant` | 4 by 3 | Needs `subcell_glyphs(true)`, else it is `Quadrant`. |
| `Octant` | 4 by 2 | Needs `subcell_glyphs(true)`, else it is `Quadrant`. |
| `Braille` | 4 by 2 | Braille dots. |

`FiveBySeven` takes seven rows. A digit takes twelve columns (five pixels of two columns, plus a two-column gap) and `:` takes four, so `23:47` is 52 by 7 cells. `measure` returns the text's columns and rows, clamped to the available size, and `0 x 0` when the area has no width or height. The block is top aligned and drawn from the first row of the area. Horizontal placement follows `alignment` when the text is narrower than the area.

## Input and state

`BigText` takes no events and keeps no state. Build it each frame from the string you want to show.

## Named control and agent

Wrap `BigText` in a `NamedControl` with `AccessibilityRole::Text` and a name; the text is large, not named. The text it draws is the control's `value`, which an agent reads from a snapshot or a query and which the accessibility export never writes. `BigText` takes no action. See [named controls](../named-controls.md).

What a person sees, and what an agent reads:

| Human sees | Agent reads | Result | Test |
|---|---|---|---|
| The large figure | the control's `value` | The value is the text that was drawn. | `lunatui-widgets/tests/agent_read_gauges.rs::an_agent_reads_the_text_big_text_draws_and_has_no_action_to_take` |
| The figure change as the application sets new text | a snapshot or `Subscription` | New text is a change. | `no test yet` |


## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Graphite rows | Smooth type fills the rows the bitmap would use, in the text color, placed by `alignment`. | `lunatui-widgets/tests/graphite_widgets.rs::graphite_big_text_fills_the_rows_the_bitmap_uses_in_the_text_color` |
| Graphite width | Type wider than the area shrinks to fit it. | `lunatui-widgets/tests/graphite_widgets.rs::graphite_big_text_aligns_and_shrinks_to_fit_the_width` |
| Graphite blank | Text with nothing visible keeps its cells. | `lunatui-widgets/tests/graphite_widgets.rs::graphite_big_text_with_nothing_to_show_keeps_the_cells` |
| Cell output | Cell mode, a declining sink and `pixels(false)` draw the bitmap unchanged. | `lunatui-widgets/tests/graphite_widgets.rs::big_text_draws_the_cell_mode_cells_when_pixels_are_not_shown` |
| Pixel sizes | Each size packs the hollow box differently. | `lunatui-widgets/tests/bigtext.rs::pixel_sizes_pack_the_hollow_box` |
| `FiveBySeven` | Measures 52 by 7 for `23:47`; `row_styles` colour its rows. | `lunatui-widgets/tests/bigtext.rs::five_by_seven_clock_font_measures_and_shades_rows` |
| `FiveBySeven` digits | Every digit has its own face. | `lunatui-widgets/tests/bigtext.rs::five_by_seven_draws_every_digit` |
| `FiveBySeven` other characters | Blank glyphs. | `lunatui-widgets/tests/bigtext.rs::five_by_seven_unsupported_characters_are_blank_glyphs` |
| Lowercase | Same bitmap as the capital. | `lunatui-widgets/tests/bigtext.rs::lowercase_uses_the_uppercase_bitmap` |
| Unknown or control characters | No ink; control characters are skipped. | `lunatui-widgets/tests/bigtext.rs::unknown_and_control_characters_do_not_invent_ink` |
| Short buffer in `row_glyphs` | The returned width is the full width. | `lunatui-widgets/tests/bigtext.rs::short_buffer_keeps_the_full_width` |
| `measure` | Follows the cell size and clips to the available size. | `lunatui-widgets/tests/bigtext.rs::measure_follows_the_cell_size_and_clips` |
| Alignment | The first inked column moves with it. | `lunatui-widgets/tests/bigtext.rs::alignment_places_the_first_inked_column` |
| State | Theme tokens until a style is set. | `lunatui-widgets/tests/bigtext.rs::state_picks_theme_tokens_until_a_style_is_set` |
| Empty area | Nothing is drawn. | `lunatui-widgets/tests/bigtext.rs::zero_area_draws_nothing` |
| Look-alike characters | `S`/`5`, `O`/`0` and similar pairs differ. | `lunatui-widgets/tests/bigtext.rs::lookalike_pairs_do_not_share_a_bitmap` |
| Seven pixel grid | Drawn glyphs keep the right column blank. | `lunatui-widgets/tests/bigtext.rs::drawn_glyphs_use_a_seven_pixel_grid` |
| `Sextant` and `Octant` | Quadrant size and glyphs until `subcell_glyphs(true)`. | `lunatui-widgets/tests/bigtext.rs::sextant_and_octant_fall_back_until_the_font_is_reported` |
| Text wider than the area | Cut on the right. | `no test yet` |
| Agent reads the text | No role or action exists for it. | `no test yet` |

## Related

- [`paragraph.md`](paragraph.md): ordinary text.
- [`number-input.md`](number-input.md): an editable number.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/bigtext.rs::pixel_sizes_pack_the_hollow_box`
- `lunatui-widgets/tests/bigtext.rs::measure_follows_the_cell_size_and_clips`
- `lunatui-widgets/tests/bigtext.rs::state_picks_theme_tokens_until_a_style_is_set`
- `lunatui-widgets/tests/graphite_widgets.rs::graphite_big_text_fills_the_rows_the_bitmap_uses_in_the_text_color`
- `lunatui-widgets/tests/graphite_widgets.rs::graphite_big_text_aligns_and_shrinks_to_fit_the_width`
- `lunatui-widgets/tests/graphite_widgets.rs::big_text_draws_the_cell_mode_cells_when_pixels_are_not_shown`
- `lunatui-widgets/tests/agent_read_gauges.rs::an_agent_reads_the_text_big_text_draws_and_has_no_action_to_take`
