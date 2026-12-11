# PseudoTerminal and TerminalScreen

An embedded terminal view: a borrowed VT screen drawn as ordinary cells, with a local cursor and keyboard and paste encoding for the child when focused. The application owns the child process.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::PseudoTerminal`, `lunatui_widgets::TerminalScreen`, `lunatui_widgets::TerminalCell` |
| Crate | `lunatui-widgets` |
| Feature | `terminal` (off by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/terminal.rs`, `lunatui-widgets/src/terminal/screen.rs` |
| Role | none |
| Agent actions | none |
| State | `TerminalScreen`, fed by the application from the child's output |
| Checked at | 0.1.51 |

## When to use

Use `PseudoTerminal` to run a program in a pane: a shell, an editor, a build. The widget does not start or poll the process. For a read-only stream of structured log lines, use `LogView`. For bytes, use [`hex-viewer.md`](hex-viewer.md). The guide [`docs/embedded-terminal.md`](../embedded-terminal.md) covers the child process side.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_term::PtySize;
use lunatui_widgets::{PseudoTerminal, TerminalScreen, Widget, WidgetState};

let size = PtySize::new(80, 24)?;
let mut screen = TerminalScreen::new(size);
screen.feed(b"hello\r\n");

let view = PseudoTerminal::new(&screen).state(WidgetState::Focused);
view.render(Rect::new(0, 0, 80, 24), &mut cx);

// In the event step, send what the child should receive:
if let Some(bytes) = view.input(&event) {
    child.queue_input(&bytes)?;
}
```

## Construction

`PseudoTerminal`:

| Method | Default | Effect |
|---|---|---|
| `new` | `Normal` | Borrows a screen without owning a process or emulator. |
| `state` | `WidgetState::Normal` | `Focused` shows a local cursor and lets `input` encode events; `Disabled` dims the output. |
| `input` | | Encodes a keyboard or paste event for the child's current modes, or returns `None`. |

`TerminalScreen`:

| Method | Effect |
|---|---|
| `new` | A blank validated screen with bounded scrollback. |
| `feed` | Feeds child output. UTF-8 and escape sequences may span calls. |
| `size` | The current validated dimensions. |
| `resize` | Resizes the emulator after a successful child resize. |
| `cursor` | The cursor column and row, zero based, on the live screen. |
| `cursor_visible` | Whether the child requests a visible cursor. |
| `is_alternate` | Whether the alternate screen is active. |
| `title` | The child's window title, kept local, at most 256 printable characters. |
| `set_scrollback` | Scrolls back that many rows, clamped to the history. Zero returns to live output. |
| `scrollback` | The current history offset. |
| `contents` | The visible text without trailing blanks. |
| `row_text` | One visible row's text, or empty outside the screen. |
| `cell` | Borrows one visible cell, including history when scrolled back. |
| `take_replies` | Takes pending device-status replies to queue back to the child, at most 4096 bytes. |

`TerminalCell` has public fields `text`, `style` and `width`, and is `non_exhaustive`.

## Appearance and states

Cells keep the child's colors and attributes, including italic, underline and inverse. A default foreground is `TextPrimary` and a default background is `Surface0`. With a prepared color profile, child colors are reduced to it without losing attributes. A focused view shows a local cursor filled with `FocusRing`, only when the child wants a visible cursor and the view is not scrolled back. A disabled view is dimmed.

## Layout

The widget draws the part of the screen that fits the area, and fills the rest of the area with the default colors. A wide character cut at the right edge becomes a blank and never overwrites a neighbour. `measure` returns the screen's columns and rows, clamped to the available size. The widget does not resize the screen: the application resizes the child and then calls `resize`, using the area it laid out.

## Input and state

The application polls the child, feeds the bytes to `TerminalScreen::feed`, and queues the bytes from `take_replies` back to the child. `input` returns bytes only when the view is focused; it returns `None` for key releases, mouse and focus events and unsupported keys. The child's application-cursor and bracketed-paste modes decide the encoding, and paste boundaries need the child's bracketed-paste mode. Common xterm navigation, function keys, control bytes and Alt combinations are supported. Mouse reporting, kitty key negotiation and graphics are not.

The screen keeps at most 256 rows of history. Control strings over 4096 bytes are discarded whole, and clipboard and graphics requests have no host effect.

## Named control and agent

`PseudoTerminal` has no accessibility role and no agent action. An application that wants an agent to type exposes that through its own control and uses `input`. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Plain text | Cursor moves, erasure and wrapping are emulated. | `lunatui-widgets/tests/pseudo_terminal.rs::plain_text_cursor_moves_erasure_and_wrapping_are_emulated` |
| Fragmented UTF-8 | Keeps its cells, colors and combining marks. | `lunatui-widgets/tests/pseudo_terminal.rs::fragmented_utf8_sgr_and_combining_marks_keep_their_cells` |
| Alternate screen | Restores main content and cursor. | `lunatui-widgets/tests/pseudo_terminal.rs::alternate_screen_restores_main_content_and_cursor` |
| Scrolling and resizing | Have bounded geometry. | `lunatui-widgets/tests/pseudo_terminal.rs::scrolling_and_resizing_have_bounded_geometry` |
| OSC titles | Local; oversized control strings are discarded. | `lunatui-widgets/tests/pseudo_terminal.rs::osc_titles_are_local_and_oversized_control_strings_are_discarded` |
| Device queries | Produce bounded replies for the child. | `lunatui-widgets/tests/pseudo_terminal.rs::device_queries_produce_bounded_child_replies` |
| Focus | Gates input; disabled output is dim. | `lunatui-widgets/tests/pseudo_terminal.rs::focus_gates_input_and_disabled_output_is_dim` |
| Input modes | Use child cursor modes, control bytes and paste modes. | `lunatui-widgets/tests/pseudo_terminal.rs::input_uses_child_cursor_modes_control_bytes_and_paste_modes` |
| Drawing | Copies text and styles and rewrites every cell of the area. | `lunatui-widgets/tests/pseudo_terminal.rs::drawing_copies_text_and_styles_and_rewrites_every_cell_in_its_area` |
| Wide characters | Blank when cut; never overwrite a neighbour. | `lunatui-widgets/tests/pseudo_terminal.rs::wide_characters_are_blank_when_cut_and_never_overwrite_a_neighbour` |
| Cursor | Local; visible only when focused and not hidden by the child. | `lunatui-widgets/tests/pseudo_terminal.rs::cursor_is_local_visible_only_when_focused_and_hidden_by_child_mode` |
| Malformed bytes | Do not change the view bounds. | `lunatui-widgets/tests/pseudo_terminal.rs::malformed_and_fragmented_bytes_do_not_change_the_view_bounds` |
| Control string limit | Recovers without host effects. | `lunatui-widgets/tests/pseudo_terminal.rs::exact_control_string_limit_and_cancelled_strings_recover_without_host_effects` |
| Navigation and function keys | Use literal xterm sequences. | `lunatui-widgets/tests/pseudo_terminal.rs::navigation_function_and_modified_keys_use_literal_xterm_sequences` |
| Child resize requests | Cannot expand the validated screen. | `lunatui-widgets/tests/pseudo_terminal.rs::history_and_child_resize_requests_cannot_expand_the_validated_screen` |
| Color profile | Downsamples child colors without losing attributes. | `lunatui-widgets/tests/pseudo_terminal.rs::a_prepared_profile_downsamples_child_sgr_colors_without_losing_attributes` |
| Attributes | Italic, underline and inverse are kept. | `lunatui-widgets/tests/pseudo_terminal.rs::rendered_cells_keep_child_italic_underline_and_inverse_attributes` |
| `measure` | The screen size clamped to the space. | `no test yet` |
| Agent types into it | No role or action exists for it. | `no test yet` |

## Related

- [`hex-viewer.md`](hex-viewer.md): bytes.
- [`docs/embedded-terminal.md`](../embedded-terminal.md): the child process side.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/pseudo_terminal.rs::plain_text_cursor_moves_erasure_and_wrapping_are_emulated`
- `lunatui-widgets/tests/pseudo_terminal.rs::focus_gates_input_and_disabled_output_is_dim`
- `lunatui-widgets/tests/pseudo_terminal.rs::input_uses_child_cursor_modes_control_bytes_and_paste_modes`
