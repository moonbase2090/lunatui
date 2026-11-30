# Badge and Kbd

A one-line label with a space of padding on each side, in a tone and a fill look and with an optional state marker, plus `Kbd`, a key or chord drawn as raised chips.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_badge::Badge`, `lunatui_badge::Look`, `lunatui_badge::Marker`, `lunatui_badge::Kbd` |
| Crate | `lunatui-badge` |
| Feature | always on; `graphite-text` (a default feature) draws pills and keycaps as pixels in Graphite mode |
| Source | `lunatui-badge/src/lib.rs` |
| Role | none |
| Agent actions | none |
| State | none |
| Checked at | 0.1.49 |

## When to use

Use `Badge` for a short status or count beside a name, in a tone that says what it means. For a one-cell mark with no text, use [`status-dot.md`](status-dot.md). Use `Kbd` to show a shortcut in help text. For the keys available now, use [`key-hint-bar.md`](key-hint-bar.md).

## Quick start

```rust,ignore
use lunatui_badge::{Badge, Kbd, Look, Marker};
use lunatui_core::Rect;
use lunatui_ui_tokens::Tone;
use lunatui_widgets::Widget;

Badge::new("failed")
    .tone(Tone::Danger)
    .look(Look::Subtle)
    .marker(Marker::Bang)
    .render(Rect::new(0, 0, 12, 1), &mut cx);

Kbd::new(&["Ctrl", "K"]).render(Rect::new(0, 1, 12, 1), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `Badge::new` | neutral tone, filled look, no marker | A badge with this text, padded by a space on each side. |
| `tone` | `Tone::Neutral` | Sets the tone: `Neutral`, `Primary`, `Success`, `Warning` or `Danger`. |
| `look` | `Look::Filled` | Sets how the badge is filled: `Filled` is the tone color as the background with bold text, `Subtle` is the raised surface with the tone color as text. |
| `marker` | none | Draws a `Marker` before the text: `Dot` (`●`), `Ring` (`○`), `Diamond` (`◆`), `Cross` (`×`), `Square` (`■`) or `Bang` (`!`). |
| `Marker::glyph` | | The glyph drawn for the marker in cells. |
| `Kbd::new` | | Chips for the keys, in order, such as `["Ctrl", "K"]`. |

## Appearance and states

A filled badge is the tone's fill as the background with bold text; a neutral filled badge is the background-surface color. A subtle badge is bold text on the card surface, in the tone's color, or the foreground color when neutral. In Graphite mode (the `graphite-text` feature, on by default) a badge is drawn as a rounded pill over the same cells, with the marker as a shape and proportional text centered; a subtle pill is a tint of its tone. Where pixels are declined, the cells are exactly the cell mode's. A `Kbd` chip is a bold key on the card surface with a gap between chips, and keycaps in Graphite mode.

## Layout

A badge is its text plus a space on each side, and the marker with a space before the text when set; `measure` returns that width on one row, clamped to the available size, and a narrow area clips it. A `Kbd` is each key plus two cells of padding, with one cell between chips, and stops at the area edge.

## Input and state

`Badge` and `Kbd` take no events and keep no state.

## Named control and agent

`Badge` and `Kbd` have no accessibility role and no agent action. Put the same text in a labelled control if an agent needs it. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Badge | Pads and measures its label. | `lunatui-badge/tests/badge.rs::badge_pads_and_measures_its_label` |
| Filled and subtle | The filled badge uses the tone fill; the subtle badge uses the tone as text on the card surface. | `lunatui-badge/tests/badge.rs::filled_badge_uses_the_tone_fill` |
| Narrow area | A badge clips to it. | `lunatui-badge/tests/badge.rs::badge_clips_to_a_narrow_area` |
| `Kbd` | Draws one chip per key. | `lunatui-badge/tests/badge.rs::kbd_draws_one_chip_per_key` |
| `Kbd` at the edge | Stops at the area edge. | `lunatui-badge/tests/badge.rs::kbd_stops_at_the_area_edge` |
| Cell markers | The marker glyph and measure are part of the badge in cells. | `lunatui-badge/tests/graphite.rs::the_cell_marker_glyph_and_measure_include_the_marker` |
| Graphite pill | A badge covers its cells with a pill in the tone fill. | `lunatui-badge/tests/graphite.rs::a_graphite_badge_covers_its_cells_with_a_pill_in_the_tone_fill` |
| Graphite subtle pill | A subtle badge tints its pill with the tone. | `lunatui-badge/tests/graphite.rs::a_subtle_badge_tints_its_pill_with_the_tone` |
| Graphite markers | Each marker draws its own shape. | `lunatui-badge/tests/graphite.rs::each_marker_draws_its_own_shape` |
| Declined pixels | Leave exactly the cell mode's cells. | `lunatui-badge/tests/graphite.rs::declined_pixels_leave_exactly_the_cell_mode_cells` |
| Graphite keycaps | Sit in their chips with the gap between them. | `lunatui-badge/tests/graphite.rs::graphite_keycaps_sit_in_their_chips_with_the_gap_between_them` |
| Agent reads a badge | No role or action exists for it. | `no test yet` |

## Related

- [`status-dot.md`](status-dot.md): a mark with no text.
- [`key-hint-bar.md`](key-hint-bar.md): the keys available now.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-badge/tests/badge.rs::filled_badge_uses_the_tone_fill`
- `lunatui-badge/tests/badge.rs::kbd_draws_one_chip_per_key`
