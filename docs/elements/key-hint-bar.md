# KeyHintBar

A one-line summary of the commands available in the active keymap: `[chord] Title` for each command, in registration order.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::KeyHintBar` |
| Crate | `lunatui-widgets` |
| Feature | `key-hints` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/key_hint_bar.rs` |
| Role | `AccessibilityRole::Button` for each hint drawn in full, when controls are registered |
| Agent actions | `focus`, `activate` |
| State | none |
| Checked at | 0.1.51 |

## When to use

Use `KeyHintBar` to show the person which keys do what on the current screen or mode, built from the keymap that is active. For a searchable list of commands, use [`command-palette.md`](command-palette.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{KeyHintBar, Widget};

// `keymap` is the application's `lunatui_runtime::keymap::Keymap` for this screen.
let bar = KeyHintBar::new(&keymap).gap(2);
bar.render(Rect::new(0, 23, 80, 1), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | gap of two cells, no controls | Hints from the keymap active for this screen or mode. |
| `gap` | `2` cells | Blank cells between command hints. |
| `controls` | none | Registers each hint drawn in full as a named button, named by the command's title, with the chord shown as its shortcut, when the frame has a hit map. Hint `n` (counting the commands that have a chord) gets the id `first + n`; a clipped hint is left out. |

## Appearance and states

Each hint is `[chord]` in the accent color, one cell, then the command's title in the primary text color. The first chord registered for each command is the one shown, and commands with no chord are left out. Hints are separated by the gap, which never trails.

## Layout

The bar is one row: `measure` returns the available width and one row, and an empty area draws nothing and measures zero. Hints are clipped at the right edge of the area, part by part, and nothing is drawn past it. An empty keymap draws nothing.

## Input and state

`KeyHintBar` takes no events and keeps no state. It shows the keymap the application passes in each frame.

## Named control and agent

With `controls(ItemControls::new(first))` and a hit map attached, each hint drawn in full is a control with the role `Button`, named by the command's title, with the chord it shows as its `shortcut` (for example `Ctrl+S`) and the id `first + n` for the `n`th command that has a chord. A hint the row clips, and a command with no chord, are left out. An agent `activate`s a hint; the application takes the request with `Agent::take`, subtracts `first` from the id, maps it back to its command and runs it. Registering the controls does not change what is drawn. The shortcut is in the snapshot; it is not written to the accessibility export, which the tests here do not check. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Registration order | Draws the current keymap's commands in registration order. | `lunatui-widgets/tests/key_hint_bar.rs::draws_current_keymap_commands_in_registration_order` |
| Clipping | Clips to the area and measures one row. | `lunatui-widgets/tests/key_hint_bar.rs::clips_to_area_and_measures_one_row` |
| `gap` | The gap between hints is configurable and never trails. | `lunatui-widgets/tests/key_hint_bar.rs::the_gap_between_hints_is_configurable_and_never_trails` |
| Gap at the edge | A gap is cut by the area edge. | `lunatui-widgets/tests/key_hint_bar.rs::a_gap_is_cut_by_the_area_edge` |
| Clipped hint | Clipping ends at each part of a hint. | `lunatui-widgets/tests/key_hint_bar.rs::clipping_ends_at_each_part_of_a_hint` |
| Commands without chords | Left out; the first chord is the one shown. | `lunatui-widgets/tests/key_hint_bar.rs::commands_without_chords_are_left_out_and_the_first_chord_is_shown` |
| Empty keymap | Draws nothing. | `lunatui-widgets/tests/key_hint_bar.rs::an_empty_keymap_draws_nothing` |
| Colors | Keys use the accent and titles the primary text color. | `lunatui-widgets/tests/key_hint_bar.rs::keys_use_the_accent_and_titles_the_primary_text_color` |
| Empty areas | Draw nothing and measure zero. | `lunatui-widgets/tests/key_hint_bar.rs::empty_areas_draw_nothing_and_measure_zero` |
| Offset area | Drawing stays inside it. | `lunatui-widgets/tests/key_hint_bar.rs::drawing_stays_inside_an_offset_area` |
| Right edge | Nothing is drawn past it. | `lunatui-widgets/tests/key_hint_bar.rs::nothing_is_drawn_past_the_right_edge_of_the_area` |
| Agent controls | Every hint drawn in full is a button with the chord the row shows. | `lunatui-widgets/tests/agent_hints.rs::every_key_hint_drawn_in_full_is_a_button_with_the_chord_the_row_shows` |
| Clipped hint is not a control | A hint clipped by the row is not a control. | `lunatui-widgets/tests/agent_hints.rs::a_hint_clipped_by_the_row_is_not_a_control` |
| Agent activates a hint | The application runs that command. | `lunatui-widgets/tests/agent_hints.rs::an_agent_activates_a_hint_and_the_app_runs_that_command` |
| Registering the hints | Does not change what is drawn. | `lunatui-widgets/tests/agent_hints.rs::registering_the_hints_does_not_change_what_is_drawn` |
| Snapshot JSON | Carries the shortcut and the mnemonic. | `lunatui-widgets/tests/agent_hints.rs::the_snapshot_json_carries_the_shortcut_and_the_mnemonic` |
| `focus` | The role takes `focus`; an agent can focus a hint. Only `activate` is exercised here. | `no test yet` |
| Accessibility export | The shortcut is left out of it. | `no test yet` |

## Related

- [`command-palette.md`](command-palette.md): a searchable list of commands.
- [`button.md`](button.md): the role the hints register as.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/key_hint_bar.rs::draws_current_keymap_commands_in_registration_order`
- `lunatui-widgets/tests/agent_hints.rs::an_agent_activates_a_hint_and_the_app_runs_that_command`
