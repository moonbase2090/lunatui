# Theme file format

A theme file is TOML or JSON. It sets a palette variant, token colors, and optionally the look: shape, focus, density, elevation, controls and motion. `lunatui_theme::theme_from_toml` and `theme_from_json` load it; `load_bundled` loads the themes that ship with the crate.

Every look setting is optional. An unset setting means "the widget's own default", which is how Lunatui looked before theme files could set these. A file with no look tables, every older theme file, and the bundled `classic` preset all draw exactly as before. The file is resolved once when it is loaded; widgets read the result from `Theme::look`, so the look adds no per-frame work.

## Example

```toml
variant = "dark"          # dark, light or auto
contrast = "normal"       # normal or high

[tokens]
"surface.0" = "#1e1e2e"
"accent" = "#89b4fa"

[shape]
radius = "rounded"        # square, rounded
border = "thin"           # none, thin, thick, double
card = "outline"          # outline, fill, outline+fill
field = "filled"          # outlined, filled, underline
caps = "half"             # round, half, square, ascii
glyphs = "unicode"        # unicode, ascii

[focus]
style = "thick"           # outline, thick, glow, underline, bracket, bar
color = "accent"          # a token name; focus.ring when unset
glow = 20                 # percent, 0 to 100
visible = "keyboard"      # keyboard, always
marker = "▌"              # one single-width character

[density]
scale = "comfortable"     # compact, comfortable, spacious
pad_x = 1                 # 0 to 8, overrides the scale
pad_y = 0
gap = 1

[elevation]
shadow = "halfblock"      # none, halfblock, tonal
tone = "surface.0"        # a token name

[controls]
button = "soft"           # solid, soft, outline, ghost
switch = "track"          # track, pill, check
tabs = "underline"        # underline, pill, boxed
selection = "fill"        # fill, marker, reverse
status = "dot"            # dot, badge, text

[motion]
fast = 80                 # milliseconds, 0 to 1000
base = 160
slow = 240
easing = "ease-out"       # linear, ease-out, ease-in, in-out-cubic
reduced = "auto"          # auto, on, off
```

## Top level

| Key | Values | Meaning |
|---|---|---|
| `variant` | `dark`, `light`, `auto` | The built-in palette the tokens are laid over. `auto` follows the terminal background: the theme starts dark, and `Theme::for_background` rebuilds it for the OSC 11 probe's answer with the same tokens and look. |
| `contrast` | `normal`, `high` | `high` strengthens focus and selection that the file leaves unset: focus is drawn `thick` and `always`, and selection is `reverse`. Explicit settings win. |
| `[tokens]` | token name = `"#RRGGBB"` | Colors for `surface.0`, `surface.1`, `text.primary`, `accent`, `ok`, `warn`, `fail` and `focus.ring`, and with the Graphite token features also `border`, `text.muted`, `text.strong`, `surface.raised`, `border.title`, `hover.outline`, `text.idle`, `focus.fill`, `focus.line`, `text.muted.focus`, `on.danger` and `motion.head`. Optional; unset tokens keep the variant's color. The strict loaders require the first eight. |

A top-level key the format does not define is ignored when its value is plain, as older loaders did, and refused when it is a table, because that is most likely a misspelled section such as `[shap]`.

## Which widgets read what

| Setting | Read by | Effect |
|---|---|---|
| `shape.border`, `shape.radius` | [`Block`](elements/block.md) | Border weight and corners when the block sets no `border_type`. |
| `shape.glyphs` | `Block`, [`List`](elements/list.md), [`Button`](elements/ui-button.md) | `ascii` swaps borders, caps and markers for `+-\|`, `( )`, `>`. |
| `shape.field` | [`Field`](elements/field.md) | How the input rows are marked. |
| `shape.caps` | `Button` | End caps of filled buttons and the brackets of outline buttons. |
| `focus.style`, `focus.color`, `focus.glow` | `Block`, `Field`, `Button` | How the focused control is marked. |
| `focus.marker` | `List` | The marker on the focused row. |
| `density` | `Block::inner_for`, `List`, [`Form`](elements/form.md) | Padding inside blocks, inset and row spacing of lists, rows between form fields. |
| `controls.button` | `Button` | The look of the primary (`Default`) button. |
| `controls.selection` | `List` | The look of the focused row. |
| `motion` | `Look::motion` | Durations, easing and the reduced-motion choice for animations. |
| `shape.card`, `elevation`, `controls.switch`, `controls.tabs`, `controls.status`, `focus.visible` | `Look` accessors | Parsed and resolved for widgets and apps to read; the bundled widgets do not draw them yet. |

A setting the widget's caller makes explicitly wins over the theme: `Block::border_type`, `Block::padding`, `List::highlight_style`, `List::highlight_symbol` and `Form::gap`. ASCII glyphs are the exception: `shape.glyphs = "ascii"` applies to an explicit border type too, because the terminal cannot draw the others.

## Shape

| Key | Values | Unset |
|---|---|---|
| `radius` | `square` `┌┐└┘`, `rounded` `╭╮╰╯` | The widget's own corners. Only thin borders have a rounded form. |
| `border` | `none`, `thin` `─│`, `thick` `━┃`, `double` `═║` | The widget's own weight. `none` keeps the border cells blank so content does not move. |
| `card` | `outline`, `fill`, `outline+fill` | The card's own look. |
| `field` | `outlined`, `filled`, `underline` | The input's own frame. |
| `caps` | `round` (U+E0B6 and U+E0B4, needs a powerline font), `half` `▐ ▌`, `square`, `ascii` `( )` | No caps. |
| `glyphs` | `unicode`, `ascii` | `unicode`. |

## Focus

| Key | Values | Unset |
|---|---|---|
| `style` | `outline`, `thick`, `glow`, `underline`, `bracket`, `bar` | The widget's own focus look. |
| `color` | a token name | `focus.ring`. |
| `glow` | 0 to 100 | 20. Glow mixes RGB colors only; in 256 and 16 colors a bold mark is drawn instead. |
| `visible` | `keyboard`, `always` | The app's choice. With `keyboard`, an app passes focus to a widget's `focused` only after keyboard navigation. |
| `marker` | one single-width character | No marker. A non-ASCII marker becomes `>` with ASCII glyphs. |

## Density

| Key | Values | Unset |
|---|---|---|
| `scale` | `compact` (pad 0, 0, gap 0), `comfortable` (pad 1, 0, gap 1), `spacious` (pad 2, 1, gap 2) | Each widget's own spacing. |
| `pad_x` | 0 to 8 | The scale's horizontal padding. |
| `pad_y` | 0 to 8 | The scale's vertical padding. |
| `gap` | 0 to 8 | The scale's gap. |

## Elevation, controls and motion

`[elevation]` sets `shadow` (`none`, `halfblock` for a `▌` right column and `▀` bottom row, `tonal`) and the `tone` token. `[controls]` sets `button`, `switch`, `tabs`, `selection` and `status`; see the keys in the example. `[motion]` sets the `fast`, `base` and `slow` durations in milliseconds (80, 160 and 240 when unset), `easing`, and `reduced`: `on` and `off` override `LUNATUI_REDUCED_MOTION`, `auto` follows it (`Motion::is_reduced`).

## Errors

The loaders return a `ThemeLoadError` naming the key for:

- an unknown key inside a look table, and an unknown table;
- a keyword that is not one of the listed values (the message lists them);
- a number over its limit (padding and gap 8, glow 100, durations 1000);
- a marker that is not exactly one single-width character;
- a `color` or `tone` that is not a token name.

## Terminals without box drawing

Every glyph the look adds has an ASCII form. A theme file can force it with `glyphs = "ascii"`. An app can choose it for the terminal with `Glyphs::for_term`, which picks ASCII for `linux`, `dumb`, `vt52`, `vt100` and `vt102`, and `Look::with_glyphs`.

## Tests

`lunatui-theme/tests/theme_look.rs` checks every keyword in TOML and JSON, the errors, `auto`, `contrast` and ASCII. The golden files under `lunatui-widgets/tests/golden/theme_look`, `lunatui-field/tests/golden/theme_look` and `lunatui-button/tests/golden/theme_look` show each look in truecolor, 256 and 16 colors; the `classic` files were written from the widgets before they read the look.
