# TextArea

An editable multi-line UTF-8 text area with a cursor, selection, search, bounded undo, bracketed paste and Emacs or Vim keys. Unlike the one-line fields, it edits its own text.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::TextArea`, `lunatui_widgets::TextPosition`, `lunatui_widgets::TextSelection`, `lunatui_widgets::KeymapMode`, `lunatui_widgets::VimMode`, `lunatui_widgets::EditResult` |
| Crate | `lunatui-widgets` |
| Feature | `text-area` (part of `all-widgets`, not a default feature) |
| Source | `lunatui-widgets/src/text_area.rs` |
| Role | none of its own; wrap it in a `NamedControl` with `AccessibilityRole::TextInput`. It reports its text as the control's value |
| Agent actions | `focus`, `set_value` |
| State | the `TextArea` itself holds the text, cursor, selection, search, undo and viewport |
| Checked at | 0.1.48 |

## When to use

Use `TextArea` for text longer than one line that the person edits: notes, a commit message, a config. It handles its own keys. For one line the application edits itself, use [`text-input.md`](text-input.md). For a read-only view of text, use a paragraph or log view.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{EditResult, KeymapMode, TextArea, Widget, WidgetState};

let mut editor = TextArea::new("first\nsecond")
    .line_numbers(true)
    .keymap_mode(KeymapMode::Emacs);
editor.set_widget_state(WidgetState::Focused);

// In the event step:
if editor.handle_event(&event).into_value() == Some(EditResult::DocumentChanged) {
    save(editor.text());
}

// In the render step:
editor.render(Rect::new(0, 0, 40, 10), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | Emacs keys, no line numbers, `Normal` state, cursor at the start | An editor initialized with the text. Line endings are normalized to `\n`. |
| `keymap_mode` | `KeymapMode::Emacs` | Selects the editing keymap. `Vim` starts in Normal mode. |
| `set_keymap_mode` | | Selects the keymap after construction. |
| `active_keymap_mode` | | The current keymap mode. |
| `vim_mode` | | The current Vim submode, `Normal` or `Insert`. |
| `keymap_registry` | | The registry used by the selected mode, for shortcut overlays. |
| `line_numbers` | off | Shows a line-number gutter. |
| `set_widget_state` | `WidgetState::Normal` | Sets the visual interaction state. Disabling drops any paste in progress. |
| `scroll_to` | line 0 | Sets the first visible line. |
| `scroll_to_column` | column 0 | Sets the first visible display column. |
| `text` | | The current document contents. |
| `set_text` | | Replaces the document and clears the edit history. |
| `set_text_with` | | Replaces the document only after the application's policy permits it. Refusal preserves the text, cursor, selection, search, paste and edit history. |
| `cursor` | | The cursor as a line and grapheme position. |
| `selection` | | The directed selection, if its endpoints differ. |
| `search_query` | | The search query, if interactive search is open. |

## Appearance and states

The text is `text.primary` on `surface.0`, or `text.muted` when the editor is disabled. The line-number gutter is `text.muted`. A selection is `text.primary` on the focus fill, and the current search match is `text.strong` on the warn color. The cursor cell takes the focus fill when the editor is focused and the raised surface otherwise, and no cursor is drawn when it is disabled. While search is open, a bar on the last row shows `/` and the query in the accent color on the raised surface. The cursor is kept before a wide glyph that cannot fit. Tabs in the text are expanded to four-column stops when drawn, while the document keeps the literal tab.

## Layout

`measure` returns the available size: the editor fills the area it is given. It scrolls to follow the cursor, vertically by line and horizontally by display column, and `scroll_to` and `scroll_to_column` set the first visible line and column. Columns are display columns: wide characters count two, and a tab moves to the next multiple of four.

## Input and state

`TextArea` takes events itself. Keys it handles in Emacs mode:

| Keys | Effect |
|---|---|
| Printable keys, Enter, Tab, Backspace, Delete | Insert text, a newline or a literal tab, or delete. |
| Arrow keys, Home, End | Move; with Shift, extend the selection. Up and Down keep the display column across short lines. |
| Ctrl+A, Ctrl+E | Move to the start or end of the line. |
| Ctrl+Z, Ctrl+Y | Undo and redo. |
| Ctrl+C, Ctrl+X, Ctrl+V | Copy, cut and paste the yank buffer. |
| Ctrl+S, Ctrl+F | Open incremental search; find the next match. |

In Vim mode, Normal mode moves with `h`, `j`, `k`, `l` or the arrows, `i` enters Insert mode, `a` appends, `/` searches, `n` finds the next match, `x` deletes a character, `u` undoes, Ctrl+R redoes, and Escape returns to Normal mode. In Insert mode, printable input edits the document.

Pasting arrives as bracketed paste events: one undoable edit with newlines normalized. A paste over 256 KiB is rejected and the rest of its chunks are discarded. During search, a paste goes into the query. The undo history holds at most 256 edits and one mebibyte; a change too large for it reports `DocumentChangedWithoutUndo`. A disabled editor ignores input.

| Method | Effect |
|---|---|
| `handle_event` | Handles one terminal event and returns a `Change` carrying an `EditResult`: `Ignored`, `StateChanged` (cursor, selection, mode, search, viewport or paste buffer), `DocumentChanged` (undoable), `DocumentChangedWithoutUndo` or `PasteRejected`. |
| `handle_event_with` | The same with explicit provenance and a policy before any live edit. Refusal changes nothing, including hidden history, search, preferred-column and paste state. |
| `execute_command` | Runs a command registered for the active keymap by id; unknown ids are ignored. |
| `execute_command_with` | The same with explicit provenance and a pre-commit policy. |
| `start_search` | Opens incremental search at the cursor. |
| `accept_search` | Accepts the current match and closes the search input. |
| `cancel_search` | Cancels search and restores the cursor from before it opened. |
| `move_to` | Moves the cursor to a position, optionally extending a directed selection. |
| `undo` | Reverts the most recent undoable change. |
| `redo` | Reapplies the most recently undone change. |

`TextArea` also implements `Handle`: `Outcome::Changed` for any change, `Outcome::Handled` for a rejected paste, and `Outcome::Ignored` otherwise.

## Named control and agent

`TextArea` reports its text as the control's value, but not a role: wrap it in a `NamedControl` with the role `TextInput` and a name, or put it in a `Field`. The role takes `focus` and `set_value`. `TextArea` implements `Act`: an agent's `set_value` replaces the whole document as `set_text` would, with line endings normalized to `\n`, the cursor kept on a character boundary, and selection and edit history dropped. A different value is `Outcome::Changed`. The same text again is `Outcome::Handled` and keeps the history. An action other than `set_value` is `Outcome::Ignored`. Mark the control `secret` to keep the text out of the snapshot. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Multi-line typing | Inserts multi-line text and undoes it as one edit. | `lunatui-widgets/tests/text_area.rs::inserts_multiline_text_and_undoes_as_one_edit` |
| Directed selection | Replaces content and survives recomposition. | `lunatui-widgets/tests/text_area.rs::directed_selection_replaces_content_and_survives_recomposition` |
| Shift movement | Keeps the anchor and replaces the selected range. | `lunatui-widgets/tests/text_area.rs::shift_movement_keeps_anchor_and_replaces_selected_range` |
| Up and Down over short lines | Preserve the display column. | `lunatui-widgets/tests/text_area.rs::vertical_motion_preserves_display_column_across_short_lines` |
| Key repeats | Are processed by the widget. | `lunatui-widgets/tests/text_area.rs::key_repeats_are_processed_by_the_widget` |
| Printable key without associated text | Still inserts. | `lunatui-widgets/tests/text_area.rs::printable_key_without_associated_text_still_inserts` |
| Bracketed paste | Is one undoable edit and normalizes newlines. | `lunatui-widgets/tests/text_area.rs::bracketed_paste_is_one_undoable_edit_and_normalizes_newlines` |
| Bracketed paste during search | Goes into the search query without editing the document. | `lunatui-widgets/tests/text_area.rs::bracketed_paste_enters_search_without_editing_the_document` |
| Paste over the size limit | Is rejected and the rest of its chunks are discarded. | `lunatui-widgets/tests/text_area.rs::rejected_bracketed_paste_discards_the_rest_of_its_chunks` |
| Empty yank | Does not delete a selection. | `lunatui-widgets/tests/text_area.rs::empty_yank_does_not_delete_a_selection` |
| Disabled editor | Ignores input; Vim mode is exposed through `vim_mode`. | `lunatui-widgets/tests/text_area.rs::disabled_editor_ignores_input_and_vim_exposes_mode` |
| Vim insert mode | Routes text and Escape through its registry. | `lunatui-widgets/tests/text_area.rs::vim_insert_mode_routes_text_and_escape_through_its_registry` |
| Emacs search | Finds text, and Escape restores the cursor. | `lunatui-widgets/tests/text_area.rs::emacs_search_finds_text_and_escape_restores_cursor` |
| Search at a multibyte boundary | Is safe from a cursor on one. | `lunatui-widgets/tests/text_area.rs::search_is_safe_from_a_multibyte_cursor_boundary` |
| `keymap_registry` | Lists the commands for the active mode. | `lunatui-widgets/tests/text_area.rs::keymap_registry_lists_commands_for_the_active_mode` |
| Focused and disabled states | Use theme tokens. | `lunatui-widgets/tests/text_area.rs::focused_and_disabled_states_use_theme_tokens` |
| Rendering follows the cursor | Keeps a cursor before an unfittable wide glyph. | `lunatui-widgets/tests/text_area.rs::render_follows_cursor_and_keeps_a_cursor_before_an_unfittable_wide_glyph` |
| Loaded tabs | Expand to four-column stops and the cursor uses the same columns. | `lunatui-widgets/tests/text_area.rs::loaded_tabs_expand_to_four_column_stops_and_cursor_uses_the_same_columns` |
| Tabs after wide text | And partial tabs at the viewport edge keep their columns. | `lunatui-widgets/tests/text_area.rs::tabs_after_wide_text_and_partial_tabs_at_the_viewport_edge_keep_their_columns` |
| Up and Down over tabs | Preserve the expanded tab column. | `lunatui-widgets/tests/text_area.rs::vertical_motion_preserves_the_expanded_tab_column` |
| Typing Tab | Keeps a literal tab and undo, while rendering expands it. | `lunatui-widgets/tests/text_area.rs::typing_tab_preserves_a_literal_tab_and_undo_while_expanding_its_rendering` |
| Selection | Keeps readable text on a dark focus fill. | `lunatui-widgets/tests/text_area.rs::selection_keeps_readable_text_on_a_dark_focus_fill` |
| Agent reads the text | The control is found by name, with the document as its value and `focus` and `set_value` as its actions. | `lunatui-widgets/tests/agent_text_area.rs::an_agent_finds_a_text_area_by_name_and_reads_its_text` |
| Agent sets the value | The document is replaced and the screen shows it. | `lunatui-widgets/tests/agent_text_area.rs::setting_the_value_replaces_the_document_and_the_screen_shows_it` |
| Windows line endings in a value | Become newlines. | `lunatui-widgets/tests/agent_text_area.rs::windows_line_endings_in_a_value_become_newlines` |
| Setting the text it already holds | `Outcome::Handled`; the edit history is kept. | `lunatui-widgets/tests/agent_text_area.rs::setting_the_text_it_already_holds_is_handled_and_keeps_the_edit_history` |
| A new value | Drops the edit history, so undo cannot bring old text back. | `lunatui-widgets/tests/agent_text_area.rs::a_new_value_drops_the_edit_history_so_undo_cannot_bring_old_text_back` |
| Typing after a value | Never lands inside a character of the new text. | `lunatui-widgets/tests/agent_text_area.rs::typing_after_a_value_never_lands_inside_a_character_of_the_new_text` |
| Toggle or select | The text area takes neither; the state ignores them. | `lunatui-widgets/tests/agent_text_area.rs::a_text_area_takes_no_toggle_or_select_and_the_state_ignores_them` |
| Secret text area | Keeps its text out of the snapshot but still takes a value. | `lunatui-widgets/tests/agent_text_area.rs::a_secret_text_area_keeps_its_text_out_of_the_snapshot_but_still_takes_a_value` |
| Registering the control | Does not change what is drawn. | `lunatui-widgets/tests/agent_text_area.rs::registering_the_text_area_does_not_change_what_is_drawn` |
| Vim Normal-mode keys `h`, `j`, `k`, `l`, `a`, `/`, `n`, `x`, `u` and Ctrl+R | Behave as the Input table says. The tests cover Insert-mode text and Escape, not these bindings. | `no test yet` |
| Undo history limits | At most 256 edits and one mebibyte; a change too large for it reports `DocumentChangedWithoutUndo`. | `no test yet` |
| Search match and search bar colors | The current match is `text.strong` on the warn color; the bar shows `/` and the query in the accent color on the raised surface. | `no test yet` |

## Related

- [`text-input.md`](text-input.md): a one-line field the application edits.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/text_area.rs::inserts_multiline_text_and_undoes_as_one_edit`
- `lunatui-widgets/tests/agent_text_area.rs::setting_the_value_replaces_the_document_and_the_screen_shows_it`
