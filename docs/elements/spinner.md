# Spinner

A one-cell animation frame from a pattern or a named preset. The widget is stateless: the application supplies each frame number and schedules the redraws.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Spinner`, `lunatui_widgets::SpinnerPattern`, `lunatui_widgets::SpinnerPreset` |
| Crate | `lunatui-widgets` |
| Feature | always on |
| Source | `lunatui-widgets/src/spinner.rs`, `lunatui-widgets/src/spinner_preset.rs` |
| Role | none |
| Agent actions | none |
| State | none; the application keeps the frame number |
| Checked at | 0.1.50 |

## When to use

Use `Spinner` to show that work is going on when its size is unknown. For work with a known share done, use [`progress-bar.md`](progress-bar.md). For a steady status mark, use [`status-dot.md`](status-dot.md).

## Quick start

```rust,ignore
use std::time::Duration;

use lunatui_core::Rect;
use lunatui_widgets::{Spinner, SpinnerPreset, Widget};

// Step `frame` once per interval:
let interval: Duration = SpinnerPreset::DOTS.interval();
Spinner::new(frame)
    .preset(SpinnerPreset::DOTS)
    .render(Rect::new(0, 0, 1, 1), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | frame given, `BrailleDots` pattern, no preset, no style | A spinner at an animation frame. |
| `pattern` | `SpinnerPattern::BrailleDots` | Selects the glyph cycle and clears any preset. The patterns are `BrailleDots`, `HalfMoon`, `Quadrant`, `BrailleRing`, `Arc` and `Bars`. |
| `preset` | none | Draws a preset instead of the pattern; `pattern` clears it. The application still supplies the frame and steps it once per `SpinnerPreset::interval`. |
| `style` | `Style::new()` | The glyph color. |
| `glyph` | | The frame string the spinner draws, for use inside text such as a table cell. |
| `SpinnerPreset::new` | | A preset with a name, a list of frames and a time between frames in milliseconds. An empty frame list draws nothing; a zero interval is stored as given. |
| `name` | | The preset's name. |
| `frames` | | The frames in cycle order. |
| `interval` | | The time between frames. |

## Appearance and states

A spinner draws one frame in the glyph style. A pattern cycles a fixed list of glyphs: Braille dots, a half moon, a quadrant, a Braille ring, an arc, or rising bars. The built-in presets are `DOTS` (80 ms), `LINE` (120 ms), `ARC` (100 ms), `BOUNCE` (80 ms), `PULSE` (160 ms), `MOON` (200 ms), `RING` (90 ms), `BARS` (110 ms), `QUADRANT` (140 ms) and `HALF_MOON` (180 ms), listed in `SpinnerPreset::ALL`. A shorter preset frame clears the rest of the preset's width, which is its widest frame.

## Layout

A pattern spinner is as wide as its first frame (one cell for most patterns, three for `Bars`) and one row high. A preset spinner is as wide as the preset's widest frame, so a single-column preset stays one cell. `measure` is clamped to the available size, and an empty area draws nothing.

## Input and state

`Spinner` takes no events and keeps no time. The frame number wraps at the number of frames, so any `u32` is valid. Step it once per preset interval, or at a rate you choose for a pattern.

## Named control and agent

`Spinner` has no accessibility role and no agent action. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Patterns | Each pattern renders its target frames. | `lunatui-widgets/tests/chrome.rs::spinner_patterns_render_the_target_frames` |
| Frame wrap | Each pattern's cycle wraps at its frame count. | `lunatui-widgets/tests/chrome.rs::spinner_cycles_wrap_at_each_patterns_frame_count` |
| Basic render | A gauge and a spinner render. | `lunatui-widgets/tests/chrome.rs::gauge_and_spinner_render` |
| `glyph` | Matches the rendered frame and wraps. | `lunatui-widgets/tests/chrome.rs::spinner_glyph_matches_the_rendered_frame_and_wraps` |
| `glyph` for a preset | Matches the preset's frames and handles an empty preset. | `lunatui-widgets/tests/chrome.rs::spinner_glyph_matches_preset_frames_and_handles_empty_presets` |
| Catalog | Lists the named presets. | `lunatui-widgets/tests/spinner_presets.rs::the_catalog_lists_the_named_presets` |
| Built-in presets | Frames and intervals are fixed. | `lunatui-widgets/tests/spinner_presets.rs::built_in_frames_and_intervals_are_fixed` |
| Single-column presets | Stay one cell wide. | `lunatui-widgets/tests/spinner_presets.rs::single_column_presets_stay_one_cell_wide` |
| Shorter preset frame | Clears the previous glyph. | `lunatui-widgets/tests/spinner_presets.rs::a_shorter_preset_frame_clears_the_previous_glyph` |
| `pattern` | Selecting a pattern drops the preset. | `lunatui-widgets/tests/spinner_presets.rs::selecting_a_pattern_drops_the_preset` |
| Default spinner | Still draws one Braille cell. | `lunatui-widgets/tests/spinner_presets.rs::the_default_spinner_still_draws_one_braille_cell` |
| Empty preset | Draws nothing. | `lunatui-widgets/tests/spinner_presets.rs::an_empty_preset_draws_nothing` |
| Agent reads the spinner | No role or action exists for it. | `no test yet` |

## Related

- [`progress-bar.md`](progress-bar.md): known progress.
- [`status-dot.md`](status-dot.md): a steady status mark.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/chrome.rs::spinner_patterns_render_the_target_frames`
- `lunatui-widgets/tests/spinner_presets.rs::built_in_frames_and_intervals_are_fixed`
