# `ui_field`

A profile edit built from real `Field`, text input, switch, button, card and badge widgets.
The virtual clock advances through typing, email validation, notification changes, disabled-field
skipping and a saved confirmation. The example plays a deterministic animation and reads no
keyboard input.

`--snapshot --tick N` prints one frame; add `--ansi` for terminal bytes or use
`--accessibility --tick N` for its value-free control snapshot. `--width`, `--height`,
`--frames` and `--fps` configure the live animation.

Record the GIF and PNG still with `python3 scripts/record-named-controls.py`. Set `AGG` to the
pinned `agg 1.9.0+lunatui.2` used by `scripts/record-showcase.sh`. The recorder verifies the
actual decoded duration, distinct frames and switch transitions, plus the names, roles,
disabled state, focus and value exclusion in all 300 source frames.

# `theme_looks`

A mail client drawn with real `Block`, `List`, `Form`, `Field` and `Button` widgets under one theme
file, so the theme's `[shape]`, `[focus]`, `[density]` and `[controls]` tables can be compared.
Focus moves from the folder list through the three fields to the two buttons, one step a second.

`--theme` takes a bundled id such as `classic` or a path to a TOML file; `themes/` holds four
samples (`soft`, `ledger`, `open`, `ascii`). `--profile 256` or `--profile 16` prepares the colors
for that terminal. `--snapshot --tick N` prints step `N` as text. The example reads no keyboard input.

Real terminal captures of the example at 64×18 cells and 10 frames per second.

- [Classic (default)](../../docs/proof/theme-v2/classic-truecolor.gif)
- [Soft](../../docs/proof/theme-v2/soft-truecolor.gif)
- [Ledger](../../docs/proof/theme-v2/ledger-truecolor.gif)
- [Open](../../docs/proof/theme-v2/open-truecolor.gif)
- [ASCII](../../docs/proof/theme-v2/ascii-truecolor.gif)
- [Ledger in 16 colors](../../docs/proof/theme-v2/ledger-16.gif)
