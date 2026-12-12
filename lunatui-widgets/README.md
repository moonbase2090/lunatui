# lunatui-widgets

Widgets for lunatui (PRD §8). **v0.1.0** includes the Phase 4 set used by `examples/gallery.rs`.

## API

- [`Widget`](src/widget.rs): `render(&self, area, &mut RenderCx)` and `measure(&self, avail: Size) -> Size`.
- [`RenderCx`](src/render_cx.rs): grid, cluster table, and theme for token-aware drawing. Optional `color-profiles` feature adds `profile` for ANSI16/256 downsampling in `token`.
- `WidgetState` (normal, focused, disabled) sits behind `widget-state`, enabled by the default `pixel-pie-chart` feature. `barchart`, `bigtext`, `calendar`, `canvas`, `chart`, `combo-box`, `file-picker`, `select`, `date-picker`, `notification-center`, `diff-view`, `markdown`, `nested-menu`, `popup`, `scroll-view`, `sparkline`, and `radio`, `form`, `accordion`, `hex-viewer`, `log-view`, `number-input`, `pie-chart`, `progress`, `search-box`, `slider`, `tag-input`, `toast`, and `toggle` forward it. `line-gauge` reserves the same feature. `all-widgets` turns on every widget in one go; new widget features are added to it, so test setups do not need to list each widget.
- `KeyHintBar` is behind the `key-hints` feature. Construct it from the keymap active for the current screen or mode; it renders the first chord registered for each command.
- `TextArea` is available behind the off-by-default `text-area` feature. It owns a UTF-8 document, grapheme cursor, directed selection, bounded undo/redo, search, and Emacs/Vim input handling. Loaded and typed tabs remain literal tabs in the document and render to the next four-column stop. Cursor movement, scrolling and selection use those same expanded columns. Enable it with `lunatui-widgets = { version = "0.1.51", features = ["text-area"] }`.
- [`Size`](https://github.com/moonbase2090/lunatui/blob/main/lunatui-core/src/size.rs) lives in `lunatui-core` and is re-exported here.
- The default `graphite-text` feature draws and measures `PixelCx` text with the fonts bundled in `lunatui-fonts`; see `graphite::BundledText`. It adds about 5 MB to a binary that draws text. To build without the fonts, depend on `lunatui-widgets` with `default-features = false` and list the features you use without `graphite-text`; the component crates do not turn it back on.
- In Graphite mode, `Sparkline` draws a lane of rounded bars on a hairline, and `List` draws proportional rows with a rounded selection and a focus bar. When the frame cannot show pixels both draw exactly their Cell mode cells. The `activity_monitor` example uses them:

  ![An activity monitor in Graphite mode, real output of the `activity_monitor` example](../docs/media/graphite-activity-monitor.gif)
- The default-off `symbol-font-fallback` feature adds host-owned font selection and pixel measurement to the `graphite` bridge. It also enables `graphite-render` and is included in `all-widgets`. See [host-provided symbol fonts](../docs/symbol-font-fallback.md).

## Widgets (v0.1.0)

`Block`, `Paragraph`, `List`, `Table`, `Tabs`, `Gauge`, `Scrollbar`, `Spinner`, `StatusBar`, `TextInput`, `Overlay`, `StatusDot`, and `Lightcycle`.

`Gauge` uses the default `pixel-gauge` feature for a continuous antialiased fill through a measured image presenter. `.pixels(false)` keeps its original whole-cell or `sub_cell(true)` eighth-block output. The image covers only the middle inner row; borders, labels and other rows stay in cells. Fill, partial-cell and track backgrounds keep their cell styles, and DIM halves the foreground. Unknown required colors, other attributes, excessive targets and declined images retain the exact original cells and dirty spans. Native targets are limited to 4096 columns, 4096 pixels per side, one million pixels and 32 million estimated work units. The `pixel_gauge` example shares the complete deployment board in equal Cells/Pixels panes.

`KeyHintBar` is behind `key-hints` and draws the active keymap's shortcuts in registration order.

`BigText` is behind the `bigtext` feature. It draws large letters from an 8×8 bitmap, using full blocks (two columns per pixel), half blocks, quadrants, braille, sextants, or octants. Sextants pad one blank pixel row, and sextants and octants pack as quadrants until `subcell_glyphs` is set. It paints from theme tokens for the current `WidgetState` unless a style is set. Glyph bitmaps for digits, capitals, and `:.-%` sit on a 7×7 grid inside the 8×8 cell: the bottom row and the rightmost column are blank, and the strokes are one pixel. The bitmap remains derived from Press Start 2P by `CodeMan38` under OFL-1.1. The copyright and license notice is in [`assets/fonts/PressStart2P-OFL.txt`](assets/fonts/PressStart2P-OFL.txt). Select it with `BigTextFont::Modified8x8`, the default font. Other printable ASCII is a hollow box. The opt-in `FiveBySeven` clock font draws the digits `0`–`9` and `:`; unsupported non-control characters render a blank 5×7 glyph with the usual two-column inter-glyph gap, while control characters are skipped.

`Monthly` is behind the `calendar` feature. It draws one month in the same 21-column Sunday grid as ratatui, and can color the selected day from theme tokens.

`Chart` is behind the `chart` feature. It plots `Dataset`s of `(x, y)` points as scatter, line, or bar series with braille, half-block, dot, or block markers, draws `Axis` lines with bounds, labels, and titles, and lists named datasets in a legend that is hidden when it would take too much of the plot. Without styles, series cycle through theme tokens and the axes follow the `WidgetState`.

The default `pixel-chart` feature enables antialiased lines, circles, bars, and legend swatches through the runtime image presenter. Existing `Chart::new` calls use measured native pixels automatically; no image identity or revision is needed. `.pixels(false)` selects the original cell renderer, and the runtime's `RunOptions::pixels(false)` disables images globally. Reversed cell backgrounds also select cells because their displayed colors are swapped. The `pixel_chart` example keeps matched Braille and pixel views of Requests, Saturation CPU/memory, and latency scatter, plus native hourly bars, using the same data and layout as the preview scenes.

Missing metrics, unsupported graphics, unresolved colors, oversized workloads, rejected rasters, and unsupported series styles use cells. Normal and DIM colors are supported; per-series background colors or other text attributes use cells. Direct Kitty placements can keep text above plot pixels. Kitty placeholder cells, iTerm2, and Sixel use the cell renderer when an in-plot legend would overlap the image. Automatic rasters are limited to 4096 pixels per side, one million pixels each, four million accepted pixels per frame, 65,536 points, and 32 million estimated primitive-pixel operations. The presenter retains exact decoded pixels by accepted render order and avoids re-uploading unchanged content; the chart still rasterizes each invocation.

`BarChart` is behind the `barchart` feature. It draws bars from `Bar` values, alone or in labeled `BarGroup`s, vertical or horizontal, with eighth-block ends, bar width, bar gap and group gap, labels, and value text. Without a style the bars take theme tokens for the current `WidgetState`.

The default `pixel-barchart` feature draws antialiased fills at native pixel precision through a measured image presenter. Existing constructors use pixels automatically; `.pixels(false)` keeps the original eighth-block renderer. Labels and value text remain terminal text, including spaces and wide characters. Bar backgrounds keep their original cell coverage, and DIM affects only the native foreground. Kitty supports text over the image; iTerm2 and Sixel use cells when text overlaps it. Missing metrics, unresolved colors, unsupported attributes, excessive work, and declined rasters also reproduce the complete cell result. Native targets are limited to 4096 pixels per side, one million pixels, 65,536 source items, one MiB of source text, and 32 million estimated work units. The `pixel_bar_chart` example shares the preview's grouped requests, regional latency, build runs, and queue states in equal-size Cells and Pixels panes.

`MarkdownView` is behind the `markdown` feature. It lays a parsed `lunatui_text::markdown::Document` out at the width it is given and draws headings, wrapped paragraphs with emphasis, code, and links, lists with task markers, block quotes, code blocks, tables, and rules. `scroll` moves it by rows and `content_height` sizes a scrollbar; every cell of the area is rewritten, and `background` keeps a panel color.

`Breadcrumbs` draws a one-row path. A path wider than the area collapses its middle to `…`, keeping the first segment and as many of the last as fit, and `segment_areas` gives each shown segment's cells for `HitMap` hit testing.

`SplitTree` holds nested splits: each divides its area between two panes or further splits at a ratio (in thousandths) with optional minimum sizes, and one pane can be zoomed to fill everything. `layout` returns each pane's cells and each divider's one-cell line for drawing and hit testing, `SplitDrag` turns pointer press, drag, and release on a divider into cell-exact resizing that stops at the minimums (and can cancel), and `SplitLayout::render_dividers` draws the lines. With the `split-keys` feature, `SplitTree::resize(divider, delta, area)` moves a divider by whole cells from the keyboard with the same clamping as a drag, and `divider_for(pane, axis)` finds the nearest enclosing split of an axis for a pane (tmux-style resizing of the focused pane); both do nothing while a pane is zoomed. With the `split-persist` feature, `to_spec` writes the tree as compact text (axis, ratios, minimums, pane ids, the next-id counter and the zoomed pane, for example `split1;3;-;h500:0:0(0,v700:12:12(1,2))`) and `from_spec` reads it back, refusing untrusted text that is too long or deep, repeats a pane id, has a ratio above 1000, zooms an unknown pane or trails off, with a `SplitSpecError`. Both features are off by default.

Run `scripts/record-split.sh` for the keyboard resize and save/restore showcase. It checks that the recorded restore recovers the saved pane geometry. `python3 scripts/check-split-mutants.py` verifies that the tests reject eight changes to resizing and persistence.

`Canvas` is behind the `canvas` feature. It is a free-form drawing surface: a paint closure draws `canvas::Line`, `Rectangle`, `Circle`, and `Points` shapes (or its own `Shape`) in coordinates of your choosing, starts new layers with `Context::layer`, and prints labels with `Context::print`. Lines use braille's 2×4 sub-cell grid by default for fine detail; `Context::marker` switches individual shapes to another marker, such as half blocks or blocks for filled regions. Other markers are sextant, quadrant, and dot. Shapes are clipped to the bounds, every cell of the area is rewritten, and a `background` keeps a panel color.

The default `pixel-canvas` feature enables antialiased native geometry when a measured image presenter is attached. `.pixels(false)` selects the original cell renderer. The paint callback and custom shapes run once per render, including when pixels are rejected; `Painter::resolution` keeps its cell/marker meaning. Native lines and circles use continuous outlines, while block and subcell point markers retain filled pixel footprints. Native layers blend covered pixels in order; explicit cell mode retains whole-cell layer replacement.

Labels remain real terminal text, with their complete visible spans clearing the image behind them, including spaces and wide characters. Kitty supports this text underlay. iTerm2 and Sixel retain cells for visible labels; the six label-rich showcase scenes therefore use native images on Kitty. Unsupported primitive styles, reversed cell backgrounds, missing metrics, rejected requests, and excessive work use the same cell result. Native targets are limited to 4096 pixels per side, one million pixels, 65,536 recorded operations, and 32 million estimated work units. The `pixel_canvas` example preserves equal-size, same-tick Braille and pixel views of Scope, Globe, System, Clock/tree, Flock, and Pings.

`Toggle` is behind the `toggle` feature. It draws an on/off switch (`━━━●` on, `●───` off) with an optional label, a configurable track width, and the widget states: focused uses the focus-ring knob and a bold label, disabled dims it. `Toggle::hit_area` gives the cells a click should reach, so it plugs into `HitMap`.

`RadioGroup` is behind the `radio` feature. It draws a group of options of which at most one is selected (`◉` and `○`), one per row or side by side with a gap, with the focused option in the focus ring color with a bold label, per-option and whole-group disabling, and `option_areas` for hit testing. `RadioGroup::step` moves the selection with the keyboard, wrapping around and skipping disabled options.

`Field`, `Form` and `FieldArea` now live together in `lunatui-field`. The old
`FormField` descriptor is removed. The `form` feature remains a compatibility
feature name; use `lunatui_field::{Field, Form}` for the shared field model.
See the [migration and registration guide](../docs/named-controls.md).

`NamedControl` registers any labeled widget with the active `RenderCx::hit_map`
without adding visual chrome. Names, roles, disabled state, depth and optional
layer identity are queryable on the same map used for pointer routing. An
unlabeled control requires a nonblank `.name()`. Rendering `NamedControl` with a
blank selected name panics in every build profile, even without a hit map.
Explicit names override labels. Input values are not exported.

![Real named Field controls](../docs/media/named-controls.gif)

[Validation still](../docs/media/named-controls.png).

Reproduce this actual-widget recording with `python3 scripts/record-named-controls.py`.


`Tooltip` is behind the `tooltip` feature. It draws a short hint beside an anchor rectangle and never covers it: it opens on its side (below by default), flips to the opposite side and then to the other two when there is no room, slides along the side to stay inside the area, and is not drawn when no side fits. The text wraps at spaces to `max_width`, padding included, and the tooltip is as wide as its widest row; rendering does not allocate. `Tooltip::area` gives the covered cells for `HitMap`. `TooltipState` shows it after the pointer rests on the anchor for a delay (half a second by default), hides it when the pointer leaves, and `dismiss` hides it until the pointer comes back, with time passed in by the caller.

`PieChart` is behind the `pie-chart` feature. It draws a pie or donut of labelled slices with a legend. `HalfBlock` (the default), `Quadrant`, and `Sextant` markers fill each cell with up to two slice colors, and `Braille` draws the disc as dots. A `reveal` fraction sweeps the slices in over a `surface.1` track, `highlight` pulls one slice out, `donut` cuts a hole for `center` text and a `caption`, and `cell_aspect` keeps the disc round. `layout` gives the disc and legend rectangles, `slice_at` maps a cell to its slice, and `percents` rounds the shares so they add up to 100.

`PixelPieChart` is behind the default `pixel-pie-chart` feature, with tiny-skia as a pure Rust rasterizer. Use `.pixels(false)` for an explicit Braille-only instance. The original `PieChart` remains available for Braille/text versions and mirrored comparisons. Wrap a `PieChart` and give it a unique `ImageId`: `PixelPieChart::new(id, chart)`. Attach the runtime frame's image sink to `RenderCx` with the default `image-presenter`. The wrapper owns the raster cache and revisions; `set_chart` updates the specification and `chart()` exposes layout and hit testing. Native legends use antialiased circles beside the existing text. A presenter that declines the optional legend image keeps its accepted native pie and original cell swatches. A declined pie renders the complete Braille fallback.

Pixels require a positively reported protocol and measured cell dimensions. Kitty, iTerm2 inline PNG, and Sixel share the image presenter. Missing metrics, unknown support, tmux, screen, rejected requests, and resource limits select Braille. iTerm2 and Sixel also use Braille for center/caption text or existing text inside the image rectangle. Compose other widgets beside those images: they have no independent text-underlay layer. The raster preserves resolved cell backgrounds; an unresolved terminal-default background also selects Braille. Rasters are limited to one million pixels, 4096 pixels per side, and 32 million slice-pixel samples. Generation exhaustion retains Braille rather than reusing an old revision.


`HexViewer` is behind the `hex-viewer` feature. It shows a byte slice as offset, hex, and ASCII columns, drawing only the visible rows, with a vertical scrollbar when the rows do not fit. `HexViewerState` keeps the cursor, the selection, and the scroll position: moves by byte, row, page, row start and end, and file start and end can extend the selection, and `scroll_up`/`scroll_down` move the view without the cursor. `HexViewer::sync` records the sizes the moves need, `byte_at` maps a mouse cell to a byte in either column, and `fitting_bytes_per_row` picks the widest row for a width.
`ProgressBar` uses default-on `pixel-progress` for continuous native color bands when the frame supports images. `.pixels(false)`, a declined native target, or a build without that feature keeps the exact eighth-block cells. Native bands preserve every segment boundary, including several colors inside one cell, and uniformly dim all colors when disabled. Labels and percentages remain terminal text. The `progress` feature is sufficient for cells. It draws a bar of eighth blocks in three modes: one `ratio` segment, stacked `segment`s in accent, ok, warn, or fail (a cell where two segments meet shows both colors), or an `indeterminate` block that bounces along the track a tick at a time. A label can go before the bar and the percentage after it, the bar fills every row of its area, and `percent` and `track_area` report the numbers and cells.

`Accordion` is behind the `accordion` feature. It stacks collapsible sections: each header has a caret, a title, and a dim badge on the right, and each open section gets a body area for the caller's own content. `layout` gives every header and body rectangle (for drawing and hit testing), a section's `reveal` fraction sets how many body rows show so an open or close can animate, and `step` moves focus through the headers in tab order, wrapping and skipping disabled sections.

`Tree` is behind the `tree` feature. It draws expandable nodes with guide lines, a caret per parent, a dim badge on the right of a row, and the selected row accented. The app keeps a `TreeState` across frames: nodes are addressed by path (the index at each nesting level), a node's children show only while it is open, and `open`, `close`, `toggle`, `expand_all`, and `collapse_all` change that. `move_up` and `move_down` walk the visible rows skipping disabled nodes, `move_right` opens a parent then steps into it, `move_left` closes it or goes to the parent, and `reveal` opens the ancestors of a hidden node and selects it. `visible` gives the flattened rows, `row_areas` gives each drawn row's rectangle for hit testing, and the view scrolls to keep the selection on screen.
`NumberInput` is behind the `number-input` feature. It draws a spin box: a value right-aligned between a minus and a plus button, with an optional prefix and suffix, and the text being typed with a caret while the app is editing. The app owns the value and the text; `nudge` steps the value by whole steps (rounded to the decimals and clamped to the range), `accepts` and `parse` validate typed text, `format` shows a value, and `minus_area`, `plus_area`, and `field_area` give the cells to hit test.

`ColorPicker` is behind the `color-picker` feature. It needs at least six columns and two rows: the last row holds a four-cell swatch, the `#RRGGBB` code and as much of `H`, `S` and `V` as fits, and the rows above hold the saturation and value square, a blank column, a two-column hue bar and one column for the `◂` marking the hue. The square and the bar are drawn with `▀` half blocks, so each cell shows two color samples, and the color is marked with a `●` that is black or white, whichever reads better. `ColorPickerState` holds hue in degrees, saturation and value from zero to one, the focused part and the digits typed so far. `nudge` steps the square by a hundredth or the hue by a degree, `pointer` takes a click or drag position and the area the picker was drawn in, and `square_area`, `hue_area` and `hex_area` give the cells for hit testing. When the widget is focused the focused part is drawn in `focus.ring`; disabled dims everything. A built picker draws without allocating.

`Heatmap` is behind the opt-in `heatmap` feature. It borrows labeled `HeatmapRow` slices of `Option<u64>` readings, draws five semantic color bands, and distinguishes missing data from measured zero. Cells keep fixed dimensions and clip at the widget rectangle. `selected` takes an app-owned `HeatmapCell`; `shape`, `cell_at`, and `cell_area` share the rendering geometry for keyboard bounds, pointer selection, and detail panels. Disabled maps use dimmed foreground swatches. See [data and geometry](../docs/heatmap.md).

`Timeline` is behind the opt-in `timeline` feature. It borrows labeled `TimelineLane` slices of `TimelineItem` spans and milestones, with times as `i64` values in the application's own unit. Spans show progress and one of four semantic statuses; ticks, a now marker and an app-owned `TimelineItemId` selection are optional. The app stores a `TimelineView` and pans, zooms and reveals with it; `x_at`, `time_at`, `item_at` and `bounds` share the rendering geometry. See [data, view and geometry](../docs/timeline.md).

`Slider` is behind the `slider` feature. It draws a one-row slider for a single value or a range, with the filled part of the track ending on a half cell (`━━╸───`), an optional `●` knob on each end, a label, and the value (or `low–high`) after the track. `value_at` turns a click or drag column into a value snapped to the step, `nudge` moves a value by whole steps for the keyboard, and `track_area` and `thumb_areas` give the cells for hit testing.

`DiffView` is behind the `diff-view` feature. `Diff::parse` reads unified diff text (from `diff -u` or `git diff` for one file) into hunks of context, added, and removed lines with old and new line numbers, and `DiffView` draws it with hunk headers, line numbers, and added and removed lines in the ok and fail colors. The unified layout lists removed lines and then added lines; the side-by-side layout pairs a run of removed lines with the added lines that follow it and leaves the shorter side blank. The text between the common start and end of each paired removed and added line is drawn inverted. `scroll` sets the first row, and `rows` and `max_scroll` give an app the numbers for a scrollbar.

`LogView` is behind the `log-view` feature. The app fills a `LogBuffer`, a ring buffer of `LogEntry` values (level, target, message, and an optional time label) that drops the oldest entry when it is full, and the view draws the newest rows with a level-colored label, a dim target column, and the message. It filters by minimum `LogLevel`, target prefix, and a smart-case text query that highlights the match, follows the newest entry by default, and with `follow(false)` and `scroll` leaves a number of matching entries out below the view. `matching` and `max_scroll` report the counts for a scrollbar, and `LogBuffer::counts` gives the totals per level.

`TagInput` is behind the `tag-input` feature. It draws a list of tags as chips (a label and a `×`) that wrap across rows, then a text field for the next tag, which starts a new row when fewer than eight columns are left. The app owns the tags, the typed text, the caret, and which chip is selected; a selected chip is drawn in the accent color and hides the caret. `TagInput::commit` trims the text and adds it unless it is empty or already a tag, `TagInput::step` moves the selection between the chips and the field, `rows` and `measure` give the height needed for a width, and `tag_at`, `remove_at`, and `field_area` give the cells to hit test. When there are more rows than the area has, the last rows are shown so the field stays in view. Drawing allocates nothing.

`NotificationCenter` is behind the `notification-center` feature, which also turns on `toast`. The app keeps a `NotificationLog`, a ring buffer that drops the oldest entry when full, and pushes an entry (kind, message, and a time label it formats) next to each `Toast` it shows, so the message outlives the toast. The widget lists the entries newest first under a header that counts the unread ones ("All read" when none are). Each row has a mark that is filled while unread, a dim time label, the message (bold while unread, dim once read), and a `×` to dismiss it; the mark takes the color of the entry's `ToastKind`. The app owns which row is selected, counted from the newest, and the list scrolls to keep it in view. `NotificationLog` has `dismiss`, `clear`, `mark_read`, `mark_all_read`, and `unread`, and `row_at` and `dismiss_at` give the cells to hit test. Drawing allocates nothing.

`DatePicker` is behind the `date-picker` feature, which also turns on `calendar`. It draws a month grid, always 21 columns by 8 rows so the layout does not jump between months: a header with previous and next arrows, a weekday row, and the days in cells three columns wide. The app owns the cursor (which also picks the month shown), the selection (one date from `selected`, or two ends from `range`, given in either order), the optional `min` and `max` bounds, and an optional `today`. A chosen day or the ends of a range are filled with the accent color and the days between sit on a band; days outside the bounds are dimmed; focused underlines the cursor day. `shift_days`, `shift_months` (a day the new month lacks becomes its last day), and `clamped` move a cursor for arrow and page keys, and `prev_area`, `next_area`, and `date_at` give the cells to hit test.

`Select` is behind the `select` feature. It draws a one-row field showing the chosen option (or a dim placeholder while nothing is chosen) with a down arrow and, while `open`, a drop-down list of every option below the field and over whatever is there, with a check on the chosen one. The app owns the choice, whether the list is open, and the active row; the field is not edited like a text box. `Select::step` moves the active row for the arrow keys with wrap-around, and `SelectState` handles the keys, including type-ahead that jumps to the next option starting with what was typed, ignoring case. The list shows at most `max_rows` rows (six by default), scrolls to keep the active row in view, and says "No options" when there are none. A choice or active row past the last option is ignored. `field_area`, `list_area`, and `option_at` give the cells to hit test, and `layer` gives the drop-down's layer for the app's `LayerStack` (see [Overlays](#overlays)). Drawing allocates nothing.

`FilePicker` is behind the `file-picker` feature. It draws a listing the app provides and does no filesystem access: a path bar that keeps the end of a long path, a filter line, a header, one row per `FileEntry` with a folder marker, a check for marked rows, a size and a modified time, a scroll thumb when the list overflows, and an item and selection count. The app owns the active row, the marked rows and the filter text. The size column drops below 30 columns and the modified column below 50. `step`, `toggle`, `parent` and `matches` are pure helpers for key handling, `FilePickerState` handles the keys, type-ahead included, and `list_area` and `entry_at` are for hit testing.

`ComboBox` is behind the `combo-box` feature, which also turns on `search-box`. It draws a one-row text field with a down arrow and, while `open`, a drop-down list of the options that match what was typed, below the field and over whatever is there. The app owns the text, the caret, whether the list is open, and the active row; matching is `SearchBox::filter` (smart case, every space-separated term), with the matched part of each option highlighted. `matches` returns the filtered options so the app can map the active row back to an option, and `SearchBox::step` moves through them. The list shows at most `max_rows` rows (six by default), scrolls to keep the active row in view, and says "No matches" when nothing fits. `field_area`, `list_area`, and `option_at` give the cells to hit test.

`SearchBox` is behind the `search-box` feature. It draws a one-row search field: a prompt, the query (or a dim placeholder while it is empty), a match count on the right ("No matches" in the fail color), and a clear button once there is text. The app owns the query and the caret; `SearchBox::filter` applies a query to a list of items (every space-separated term must match, ignoring ASCII case unless a term has an uppercase letter) and returns each match with the byte ranges to highlight, `SearchBox::step` moves through the matches with wrap-around, `SearchBox::put_highlighted` draws a row with its ranges marked, and `clear_area` and `query_area` give the cells to hit test.

`Popover` is behind the `popover` feature, which turns on `popup`. It opens a titled, bordered panel beside an anchor rectangle, using the same placement as `Tooltip`: it never covers the anchor, flips and slides to stay inside the area, and is not drawn when no side has room or the area leaves no cell inside the border. It looks like a `Popup` but has no backdrop and does not trap focus. `Popover::area` gives the panel's cells for `HitMap`. `PopoverState` keeps the popover's layer in the app's `LayerStack` (see [Overlays](#overlays)): `toggle` opens it from its anchor and closes it again, `close` closes it, and `sync` reports when the stack closed it on Esc or a press outside it. An untitled popover places and draws without allocating.

`CodeView` is behind the `code-view` feature. It borrows a slice of lines (`&[&str]`, `&[String]`, or anything that is `AsRef<str>`) and draws one per row from the top line, cut at the right edge, with tabs moved to the next `tab_width` stop. The gutter holds a column of `CodeMark` signs when any are given, the line numbers right-aligned and dimmed (numbered from `first_line_number`), and a blank column. The cursor line is drawn on `surface.1` with its number bold in `accent`, or `focus.ring` when focused. A vertical `Scrollbar` takes the right column when the lines overflow. A `CodeHighlight` is called for each visible line and paints byte ranges with styles laid over the line's; a color left as `Color::Default` keeps the line's. `CodeView::sync` gives `CodeViewState` the line count and visible rows so its moves keep the cursor on screen, and `line_at` and `text_area` support hit testing. A built view draws without allocating.

`Button` is behind the `button` feature. It fills the area it is given and centres its label on the middle row, cut to fit when the area is narrow. It measures as the label plus `padding` cells on each side (two by default), one row high. Colors come from theme tokens: `Normal` and `Destructive` buttons rest on `surface.1` with `text.primary` or `fail` text, and `Primary` is filled with `accent`. A focused button is filled with `focus.ring` (`fail` when destructive), a `pressed` one sinks to `surface.0` with its color as text, and a disabled one is dimmed whatever its variant. `style` replaces the theme. `hit_area` gives the cells a click should reach and is empty for a disabled button. `ButtonState` holds whether the button is down: `press` and `release` for Enter or Space, `pointer_down` and `pointer_up` for the pointer, which clicks only when released on the same button, and `cancel` for Escape. A built button draws without allocating.

`Dialog` is behind the `dialog` feature, which turns on `popup`. `Dialog::alert`, `Dialog::confirm`, and `Dialog::prompt` draw a modal dialog as a centred `Popup`: the screen behind fades, the message wraps inside the panel, a prompt adds a one-line field showing the app's text and caret, and the buttons sit right-aligned on the bottom row with confirm last. The focused control is drawn in `focus.ring`, and `destructive(true)` draws the confirm button in `fail`. `DialogState` holds whether a dialog is open and which control has focus. `open` pushes a modal layer onto the app's `LayerStack` (see [Overlays](#overlays)) and names the control to give focus back to, `next` and `previous` cycle only through the dialog's own controls, `activate` and `click` answer it, and `sync` reports a dialog that Esc cancelled through the stack. `area` and `control_at` support hit testing, and a built dialog draws without allocating.

`ToastStack` is behind the `toast` feature. It holds timed messages and takes the time from the caller (a `Duration`, such as a virtual clock's `now`), so expiry is deterministic. A toast is scoped to a pane (a boxed message in the pane's bottom-right corner, newest nearest the corner) or to the status rows (one line each, right aligned). `placements` returns each shown toast's cells and layer for `HitMap`, `render` draws them with theme colors for the kind, and `layer` gives a layer over the shown toasts for the app's `LayerStack` that Esc and outside presses leave alone (see [Overlays](#overlays)).

`Sparkline` is behind the `sparkline` feature. It draws one column per sample with the eight block steps, matches ratatui when given an explicit style, and otherwise paints from theme tokens for the current `WidgetState`.

The default `pixel-sparkline` feature adds antialiased fills at native pixel precision. `.pixels(false)` retains the original cell path. Row colors, per-sample styles, the minimum baseline, direction and missing samples keep their existing meaning. `NINE_LEVELS` uses raw-value geometry; coarser and custom block glyphs retain their rendered row shapes. Unsupported rendered glyphs, attributes, unresolved colors, missing metrics and declined rasters leave the complete original cell result. Native RGB fills support focused bold and DIM; DIM halves the foreground only. Palette-dependent bold uses cells.

Sparkline preserves both sample-reading passes and their order, including a callback panic's partial cell output. It finishes all sample callbacks before querying the image sink, reads final cell styles, and removes only verified generated ink after image acceptance. Unused columns and block borders stay outside the image. No image sink or `.pixels(false)` adds no recording allocation; an attached unsupported sink may allocate a bounded column record before support is known. Native targets are limited to 4096 pixels per side, one million pixels, 65,536 logical cells and 32 million estimated work units. The `pixel_sparkline` example shares the service-board scenes with equal-size Cells/Pixels views, including all ten lanes and the selected inspector.

## Keyboard input

A widget state handles its own keys through `lunatui_runtime::Handle`: `state.handle(&event)` returns an `Outcome` (`Ignored`, `Handled`, `Changed`, `Activated(row)`, `Toggled(row)` or `Dismissed`), so an app loop passes events on instead of rewriting arrows, type-ahead and Esc. Drawing stays immediate-mode: build the widget from the state each frame.

| State | Keys | Draw with |
|---|---|---|
| `ListState` | Up, Down, Home, End, Page Up, Page Down (stops at the ends); Space chooses, Enter activates | `List::selected(state.focused())` |
| `TabsState` | Left, Right (wraps), Home, End | `Tabs::select(state.selected())` |
| `RadioState` | arrows move to the next enabled option and select it (wraps); Space selects | `group.select(state.selected()).focus(state.focused())` |
| `SelectState` | closed: Up, Down and typing change the choice, Enter, Space or Alt+Down ask to open; open: arrows and typing move the active row, Enter chooses | `Select::new(options, state.chosen()).open(state.is_open()).active(state.active())` |
| `FilePickerState` | as `ListState`, plus typing jumps to a name and Space marks | `FilePicker::new(path, entries).active(state.focused()).marked(state.marked())` |

`FocusManager` is a `Handle` too: Tab, Shift+Tab and the arrows move between regions. `lunatui_field::FormState` moves between a `Form`'s fields with Tab and Shift+Tab, skipping disabled fields and wrapping, and leaves the arrows to the focused control; draw with `Form::focus(state.focused())`. Each state's `sync` records its items (and visible rows) after they change.

The pieces are shared, not copied per widget: `RovingFocus` (one step function with wrap or stop and disabled items skipped), `Typeahead` (one query buffer whose timeout runs on the time the app passes in, usually a `Clock`, so tests are exact), `Selection` (single or multiple) and `Dismissal` (an overlay's layer in the app's `LayerStack`, so Esc has one path). `SelectState` and `FilePickerState` take the time with `set_time`.

## Overlays

Dialogs, popovers, select drop-downs, command palettes and toasts open as layers in one `lunatui_runtime::LayerStack` that the app owns. The stack is the only place that turns Esc and pointer presses into dismissals:

- `LayerStack::handle(&event, &mut focus)` closes the top layer that Esc dismisses, and for a press it closes a popover or drop-down the press is outside of. A press outside a modal layer such as a dialog or the palette is dropped, and the modal stays open. Toasts ignore both.
- Layers close top first, and a closed layer gives focus back to the control that opened it on the next `FocusManager::sync`.
- `LayerStack::focus_entries` keeps Tab inside the topmost modal, and `LayerStack::z` gives each layer's `HitMap` regions a `z` above the ones below. Hit test a delivered press with `LayerStack::pick`, which never picks a region under an open modal, even when the press lands in a toast above it.

Each overlay keeps a `LayerSlot` (or a state that holds one, such as `DialogState` and `PopoverState`) and calls its `sync` after `handle` to learn that it closed. A layer's `anchor`, such as a drop-down's field, takes presses instead of closing the layer, so the field can close the list itself.

```rust,ignore
match layers.handle(&event, &mut focus) {
    LayerEvent::Consumed => return,
    LayerEvent::Dismissed { deliver, .. } => {
        if let Some(closed) = dialog.sync(&layers) { /* cancelled */ }
        popover.sync(&layers);
        if !deliver { return; }
    }
    LayerEvent::Pass => {}
}
// Handle the event as usual; for a press, `layers.pick(&hit_map, column, row)`.
```

`Popup` is behind the `popup` feature. It draws a titled, bordered panel over an `Overlay` backdrop, centred, at a point, or anchored beside a rectangle, and `PopupState` tracks dragging and moving. Content cells drawn without colors take the panel's.

`ScrollView` is behind the `scroll-view` feature. It draws a widget into an offscreen grid of the content size and copies the visible part, with automatic, always, or hidden scrollbars on each axis. `ScrollViewState` keeps the offset and pages once `ScrollView::sync` has recorded the sizes.

`SpinnerPreset` is a catalog of named cycles on the existing `Spinner`: dots, line, arc, bounce, pulse, moon, ring, bars, quadrant, and half-moon. Each preset has its own frames and the interval between them. `Spinner::preset` selects one. The default spinner still draws Braille dots, and the caller still supplies the frame index.

`Image`, `ImageSource`, and `ImageFit` are behind the `image` feature. `ImageSource::rgba8` accepts validated immutable RGBA8 data; `ImageSource::decode` is also available with `image-decode`, for PNG, JPEG, GIF, and WebP. The widget draws a half-block fallback with alpha composited over the `surface.0` theme token. A focused image gets a rounded `focus.ring` border; a disabled image is dimmed over the surface. `ImageFit::Contain`, `Cover`, `Stretch`, and `Native` share pixel-space geometry from `lunatui-image`. To use the default runtime image presenter, override `App::render_frame` and pass its image sink to `RenderCx::image_sink`. Give each image a stable nonzero `ImageId`; increment its generation whenever source pixels change. Kitty, iTerm2 inline PNG, and Sixel are selected from positive capability reports; unsupported paths retain half blocks. Prismattyc-native presentation remains separate.

`Lightcycle::new(elapsed)` draws an eight-way Braille sub-cell trail for the supplied elapsed time. It does not own a clock; the application supplies each frame's time and schedules redraws.

`Menu`, `MenuItem`, `MenuState`, and `MenuEvent` are behind the opt-in `nested-menu` feature. Build a recursive item tree, keep `MenuState` in the application, forward key presses to its navigation methods, and drain selected actions after rendering:

```rust
# #[cfg(feature = "nested-menu")]
# {
use lunatui_widgets::{MenuEvent, MenuItem, MenuState};

let mut state = MenuState::new(vec![
    MenuItem::group("File", vec![
        MenuItem::item("Open", "open"),
        MenuItem::group("Recent", vec![
            MenuItem::item("notes.txt", "open-recent"),
        ]),
    ]),
]);

state.activate();
state.down();
state.down();
state.right();
state.select();
assert!(matches!(
    state.drain_events().collect::<Vec<_>>().as_slice(),
    [MenuEvent::Selected { value: "open-recent", .. }]
));
# }
```

Render with `Menu::new(&state)` and provide a `WidgetState` for token-based styling. The feature enables Graphite token support; applications choose their own key bindings and event loop.

Items take keyboard mnemonics with `MenuItem::mnemonic`. `Menu` underlines the first matching letter of each enabled item's label in the bar and the dropdowns; `Menu::mnemonics(false)` hides the underlines. `MenuState::press_mnemonic` looks the key up without regard to case in the deepest open dropdown, then in the bar. One match is chosen as `select` would choose it, so a group opens and a leaf queues its action. When several items share the key, each press moves to the next of them. `Menu::bar_item_at` finds the top-level item under a click, and `MenuState::open` highlights it. Items without a mnemonic draw as before.

`Table` sorts, selects ranges and resizes columns through `TableState`. `sort` orders the rows by one column's text, comparing numbers by value and other text without regard to case, and keeps the cursor on the same source row; draw with `Table::new(state.view(&source), columns).state(&state)`, which shows the rows in that order and applies the cursor, the selected range (`selection_style`), a `▲` or `▼` marker after the sorted column's title, and column widths set with `set_column_width` or a divider drag (`start_resize`, `drag_resize`, `end_resize` with `Table::divider_at`). `Table::column_at` finds a clicked column, `Table::sync` or `data_rows` with `TableState::fit` keeps the cursor on screen, and a closure `Fn(row, column) -> Style` styles single cells. Over a source that answers `RowSource::cell`, as `VecSource` and `SliceSource` do, a built table draws without allocating.

Snapshot tests use `lunatui_test::styled_snapshot`. See [Getting started](../docs/getting-started.md).

## Mermaid diagrams

The off-by-default `mermaid` feature adds `MermaidDiagram::parse`, `MermaidView`, `MermaidGlyphs` and a line-numbered `MermaidError`. Parsing builds the layout once. A view borrows that layout, clips to its area and clamps scrolling to the diagram edges. Text preserves whole graphemes, including combining marks and joined emoji.

```rust,ignore
let diagram = MermaidDiagram::parse("flowchart LR\n A[Build] --> B{Checks pass?}")?;
MermaidView::new(&diagram).scroll(x, y).render(area, cx);
```

Supported flowchart syntax is `flowchart` or `graph`, `TD`/`TB`/`BT`/`LR`/`RL`, rectangle `[text]`, round `(text)`, stadium `([text])`, diamond `{text}` and circle `((text))` nodes. Edges include `-->`, `---`, `-.->` and `==>`, chains and `|label|` or `-- label -->` text. `%%` starts a comment outside quoted labels. `<br>` and `<br/>` break a label into lines. Styling, class, link-style and click lines are ignored; they do not execute actions. Subgraphs and other unsupported syntax return errors.

Sequence diagrams support `participant`/`actor`, `as` aliases, `->>`/`-->>`/`->`/`-->`/`-x`/`--x`/`-)`/`--)`, `Note left of`/`right of`/`over`, `autonumber`, `loop`, `alt`/`else`, `opt` and `end`. Activation marks and other diagram types return errors. Source is limited to 64 KiB, 256 nodes/links or participants/messages, 512 notes/frame markers, eight nested frames, eight lines and 100 columns per label, and one million cells for the complete layout. Layout-size errors use line 1; syntax errors name the source line.

Colors use the theme's surfaces, text, accent, border, warning and failure tokens. `.state(WidgetState::Disabled)` dims output, `.background(style)` sets the base style, and `.glyphs(MermaidGlyphs::Ascii)` switches line and arrow glyphs while preserving labels. Terminal diagrams use cell-based shapes; they do not reproduce browser SVG geometry or Mermaid CSS.

Run `cargo run --release -p lunatui --features color-profiles --example widget_preview -- --side lunatui --case mermaid --width 120 --height 36 --frames 300 --fps 30 --theme dark` for the source/preview reader. `scripts/record-mermaid.sh` captures and checks its states. `python3 scripts/check-mermaid-mutants.py` verifies parser, layout and drawing regressions against twelve mutations. The benchmark reference paints two fixed diagrams using Ratatui's buffer; it has no general parser or layout, so the case is `Documented` and its timings are not performance parity claims.

## Command palette

The opt-in `command-palette` feature adds `CommandPalette` and `PaletteEntry`. The app owns the query, byte caret and selected match position, and handles keyboard input. `matches` matches query characters in order with gaps, ignores whitespace and uses smart ASCII case. Entries keep their original order, with no ranking. Only titles match; detail text and shortcuts are display hints. Matching ranges cover whole graphemes.

```rust,ignore
let entries = [
    PaletteEntry::new("Open file").shortcut("Ctrl+O"),
    PaletteEntry::new("Split pane right").detail("editor layout"),
];
let palette = CommandPalette::new(query, caret, &entries).selected(selected);
let hits = palette.matches();
// Up/Down: selected = SearchBox::step(selected, hits.len(), forward);
// Enter: dispatch the command represented by entries[hits[selected?].index].
// Mouse: palette.entry_at(screen, column, row) returns a match position.
palette.render(screen, cx);
```

Map `lunatui_runtime::keymap::Command::title()` to entry titles and its first chord's `to_string()` to shortcut hints. On Enter use the returned entry index to dispatch that command's `id()`. A changed query should reset selection. The palette clips itself to its area, scrolls the query to keep the caret visible, clamps byte carets to grapheme boundaries and fits its selected row into `max_rows`. Enter belongs to the app. `layer` gives the palette's modal layer for the app's `LayerStack`, which handles Esc and gives focus back (see [Overlays](#overlays)).

`cargo run --release -p lunatui --features color-profiles --example widget_preview -- --side lunatui --case command-palette --width 120 --height 36 --frames 300 --fps 30 --theme dark` renders a scripted editor that executes Open file and Split pane right, then cancels a query with no matches. `scripts/record-command-palette.sh` captures and checks those states. `python3 scripts/check-command-palette-mutants.py` checks matching, scrolling, hit testing and Unicode behavior against mutations.

## Node graphs

`GraphNode`, `NodeConnection`, `NodeGraph` and `NodeGraphView` are available with
the default features. Build a validated DAG once, then draw its view with application-owned
selection and scroll state. Connections use zero-based interior rows as ports;
routes avoid node boxes. Labels preserve Unicode graphemes, and `node_at` maps
terminal cells back to nodes after scrolling. Colors come from the active theme.

```rust
# #[cfg(feature = "node-graph")] {
use lunatui_core::Size;
use lunatui_widgets::{GraphNode, NodeConnection, NodeGraph};
let nodes = [GraphNode::new("Source", Size::new(16, 4)),
             GraphNode::new("Build", Size::new(16, 4)).body("24 checks passed")];
let edges = [NodeConnection::new(0, 0, 1, 0)];
let graph = NodeGraph::new(&nodes, &edges)?;
let view = graph.view().selected(Some(1)).scroll(0, 0);
# }
# Ok::<(), Box<dyn core::error::Error>>(())
```

`pixel-node-graph` adds antialiased geometry on supported image sinks with measured
cell sizes and text underlay. Other targets retain the same cell layout. Both
features are enabled by default and part of `all-widgets`. A cell-only build uses
`--no-default-features --features node-graph`. See the [comparison and recording guide](../docs/recording-node-graph.md).

### Approve changes before they commit

Widget input returns `Change<T>` with a reason, source, and cancellation decision. A `ChangeContext` guard can refuse Escape, an outside press, or an external edit before state changes. Canceled events remain consumed, and their results expose no accepted payload.

![An editor refuses a dialog close and an external edit, then accepts them after permission is granted](../docs/media/change-guard.gif)

Run `cargo run -p lunatui --example change_guard`. See [Refuse a widget change](../docs/canceling-changes.md) for policies and migration from the previous outcomes. Regenerate the recording with `python3 scripts/record-change-guard.py` using the pinned recorder described by the script.
