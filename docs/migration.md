# Migration notes

Move an existing terminal application to lunatui in small steps. You can keep its event handling and data model while replacing the rendering path, then adopt the runtime and native widgets as needed.

## Render a frame

1. Allocate a `lunatui_core::Grid` and `ClusterTable` for the current terminal size.
2. Create a `RenderCx` with the grid, cluster table, and active theme.
3. Render widgets into their assigned rectangles.
4. Present the frame through `lunatui_term::Encoder` or `Session`.

See `examples/hello_box.rs` and `examples/gallery.rs` for complete programs.

## Adopt native widgets

Use the widgets in `lunatui-widgets` for common terminal UI: `Block`, `Paragraph`, `List`, `Table`, and the interactive widgets in the gallery. Implement `Widget` when an application needs custom drawing. Keep state such as focus, hover, scroll position, and animation in the app or runtime so it survives between frames.

## Add the runtime

Enable the `app` feature to use `lunatui::run()`. The runtime provides scheduling, input dispatch, focus, hit testing, and animation helpers. Existing applications can adopt these pieces independently.

## Check rendering changes

Use `lunatui_test::styled_snapshot(&grid, &clusters)` for readable frame snapshots. Run `cargo test -p lunatui-widgets` after changing widget rendering.
