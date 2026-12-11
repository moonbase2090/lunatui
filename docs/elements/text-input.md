# TextInput

A one-line text field that draws a string and a cursor. It holds no state and handles no keys: the application owns the text and the cursor.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::TextInput` |
| Crate | `lunatui-widgets` |
| Feature | always on |
| Source | `lunatui-widgets/src/text_input.rs` |
| Role | `AccessibilityRole::TextInput` |
| Agent actions | `focus`, `set_value` |
| State | none; the application keeps a `String` and a byte cursor |
| Checked at | 0.1.51 |

## When to use

Use `TextInput` to draw a short single-line value when the application already decides what each key does to the text. It draws; it does not edit. For a field that edits, selects and keeps history, use `TextArea`. For a number held to a range, use `NumberInput`. For a filter box, use `SearchBox`. For a value with a label, error and help text, put a `TextInput` in a `Field` from `lunatui-field`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Block, TextInput, Widget};

let input = TextInput::new(value.as_str(), cursor)
    .block(Block::bordered().title("filter"))
    .show_cursor(focused);
input.render(Rect::new(0, 0, 24, 3), &mut cx);
```

`value` is the application's `String` and `cursor` its byte index into it. The application changes both on its own key handling and passes them in again each frame.

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | empty style, cursor glyph `│`, no block, no padding, cursor shown | A field showing `value` with the cursor at byte index `cursor`. |
| `block` | none | Draws a `Block` around the field and keeps the text inside its inner area. |
| `style` | `Style::new()` | The style of the text. |
| `cursor_style` | `Style::new()` | The style of the cursor glyph. |
| `cursor_glyph` | `│` | The grapheme drawn as the cursor, clipped to the space left; a multi-cell grapheme that cannot fit is omitted. |
| `field_style` | none | Fills every cell inside the block before the text. Without it, cells the text does not cover keep what was there. |
| `padding` | `0` cells | Blank cells between the field edge and the text on each side. At most half the field width. |
| `show_cursor` | `true` | Whether the cursor glyph is drawn. Pass `false` for a field that is not focused. |

## Appearance and states

The field has no states of its own. It draws the text in `style` and the cursor in `cursor_style`; the application passes a different `style` or `show_cursor(false)` to show focus or its absence. The cursor glyph is drawn over the cell at the cursor, so it covers the character there instead of pushing the text right.

With `field_style` set, the field's inner cells are filled first, so the whole row has one background. Without it, the cells behind the text keep their earlier contents.

## Layout

With a block, the text lives in the block's inner area; without one, in the area given. The text is drawn on the middle row of that area. When the text is longer than the field, it scrolls so the cursor stays visible: the cursor is the last cell when it sits at or past the right edge, and text to its left is cut. The row is measured by display width, so wide characters count as two cells.

`measure` returns the available width and a height of at most three rows, with or without a block. Give the field an area of the height you want; in a `Form` the field's body is held to the form's `input_rows`.

## Input and state

`TextInput` takes no events. The application keeps the `String` and the cursor, edits them on key presses, and builds a new `TextInput` each frame. The cursor is a byte index into the string and must sit on a character boundary.

## Named control and agent

`TextInput` reports the role `TextInput` and its text as the control's value. Its name never comes from its value. Give it one by putting it in a `Field` with a label, or by wrapping it in a `NamedControl` and calling `name`. See [named controls](../named-controls.md).

An agent finds the control by role and name and may `focus` it or `set_value` it. `set_value` queues a request carrying the new text. The application takes it with `Agent::take` and applies it to its `String` with `Act`, which replaces the whole value. The library does not move the cursor: the application sets it to a byte index that is valid for the new text, usually the end.

The value is in the agent snapshot but not in `write_accessibility_json`. Mark the control `secret` (`Field::secret(true)` or `NamedControl::secret(true)`) to keep it out of the snapshot too.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Cursor at the end of a short value | Drawn in the cell after the last character. | `lunatui-widgets/tests/chrome.rs::text_input_renders_cursor` |
| Cursor after a wide character | Aligned by display width, not by character count. | `lunatui-widgets/tests/chrome.rs::text_input_caret_aligns_after_wide_grapheme` |
| `show_cursor(false)` | The text is drawn without a cursor glyph. | `lunatui-widgets/tests/text_input.rs::hidden_cursor_leaves_the_field_text_untouched` |
| Padding | The text and cursor start that many cells in from the edge. | `lunatui-widgets/tests/text_input.rs::padding_moves_the_text_and_cursor_in_from_the_edge` |
| `field_style` | Fills the inner cells only, not the block border. | `lunatui-widgets/tests/text_input.rs::field_style_fills_the_row_inside_the_border_only` |
| No `field_style` | Cells behind the text keep their contents. | `lunatui-widgets/tests/text_input.rs::field_style_is_off_by_default` |
| Styled block cursor | A one-cell glyph with its own style. | `lunatui-widgets/tests/chrome.rs::text_input_supports_a_styled_block_cursor` |
| Cursor past the end of the value | Drawn at the end, as if it were at the last byte. | `no test yet` |
| Cursor inside a multi-byte character | Drawn at the first cell, over the first character. Keep the cursor on a boundary. | `no test yet` |
| Value longer than the field | Scrolls so the cursor is the last visible cell. | `no test yet` |
| Cursor glyph over text | Covers the character at the cursor; it does not insert. | `no test yet` |
| Agent sets a value | The application's `String` is replaced; the source is `Agent`. | `lunatui-field/tests/agent.rs::an_agent_finds_and_changes_every_control_of_a_form_by_name` |
| Secret value | In neither the snapshot nor the query JSON. | `lunatui-field/tests/agent.rs::a_secret_value_reaches_neither_snapshot_nor_query_json` |

## Related

- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-field/tests/agent.rs::the_snapshot_lists_name_role_value_state_actions_and_layer_of_every_control`
- `lunatui-field/tests/agent.rs::the_accessibility_export_still_carries_no_values`
