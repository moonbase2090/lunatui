# lunatui

lunatui is a hyperspeed Rust TUI library being built from scratch, keeping a simple "render widgets into a rectangle" model while fixing its structural costs with a 16-byte packed cell, damage-tracked diffing and a single-write output encoder, plus first-class input, focus, animation, capability and theme layers. It is open source under the [MIT](LICENSE) license.

**Status: v0.1.51 preview** — first usable release on the roadmap (Phase 4 widgets, encoder, runtime, tests). APIs and backends still evolve before 1.0. Start with [Getting started](docs/getting-started.md), the [architecture overview](docs/architecture.md), and the [PRD](docs/PRD.md).

## Performance

Lunatui's own dashboard numbers on one machine (Apple M5 Max, release build), median of five runs of 240 frames at 80×24:

| Size | Median frame | p95 | Allocations per frame | Bytes written per frame |
|---|---|---|---|---|
| 80×24 | 60 µs | 65 µs | ≈39 | 603 |
| 200×60 | 249 µs | 285 µs | ≈69 | 2868 |

Method and limits: [docs/performance.md](docs/performance.md).

## Quick start

Draw a first screen and quit on `q`. The steps and a program under 30 lines are in [Getting started](docs/getting-started.md). To use the library in your own project:

```sh
cargo add lunatui --features app
cargo add lunatui-core lunatui-term lunatui-theme lunatui-widgets
```

Release tags publish the library crates to crates.io. Until the first tagged publish lands, depend on the repository instead:

```toml
lunatui = { git = "https://github.com/moonbase2090/lunatui", features = ["app"] }
```

The commands below run from a checkout of this repository.

From this repository:

```sh
cargo run --example template_minimal
```

Six copy-paste templates (a list, a form, a dashboard, a popover, and a layout skeleton, plus the minimal app) are indexed in [examples/README.md](examples/README.md). `cargo run --example live_dashboard` still runs the longer dashboard demo.

See the [review policy](REVIEW_POLICY.md) for PR classification, proof and merge requirements.

Migration guide: [docs/porting-from-ratatui.md](docs/porting-from-ratatui.md). CI and manual sign-off: [docs/ci.md](docs/ci.md). Examples: [examples/README.md](examples/README.md).

## Disk inventory

`disk` ranks folders and files by allocated space as it scans your home directory.
Panels ease into place while the progress lane stays visible. Totals, folder positions,
and gradient meters update during the scan. Press Enter to open a folder after the scan.
[Install and controls](apps/disk/README.md)

![The disk dashboard opens, scans real files, and navigates into the Developer folder](docs/media/disk-dashboard.gif)

## Tokens dashboard

`tokens` follows a session log on disk. It shows window capacity, live trends
for cached and fresh input, response and reasoning tokens, and recent turns
and session events.

```sh
cargo install --path apps/tokens --locked
tokens
```

To follow a particular JSONL file, pass its path to `tokens` or set
`TOKENS_SESSION_LOG`. Press `q` to quit. [Dashboard options](apps/tokens/README.md).

<img src="docs/media/tokens-dashboard.gif" alt="The tokens dashboard animates live context usage, category trends, and model totals through a compaction event" width="1028">

The recording shows 130×38 terminal output as the dashboard follows real
session events through compaction. Use `tokens --timing` to print median and
p95 widget draw times on exit.

## Memory dashboard

`ram` shows how much memory is in use and which apps hold it: a gradient capacity bar split by app with high and critical markers, a table whose values glide and whose rows change places as apps grow, braille trends, an area chart of the last 20 seconds and a live event log. The screen opens with a staggered reveal. [Install and controls](apps/ram/README.md)

![Terminal recording of the memory dashboard opening and then following a large allocation from nominal to critical](docs/media/ram-dashboard.webp)

## Widget gallery

Still frames and short recordings of real widget output, in the dark theme. Native pixel demos use the real terminal recorder; cell demos use `scripts/record-showcase.sh`.

### Named fields and controls

One `Field` descriptor supports stacked fields and `Form` rows. Rendered controls
register accessible names, roles and disabled state on the pointer hit map;
input values stay out of the export. [Usage and migration](docs/named-controls.md).

<img src="docs/media/named-controls.gif" alt="Profile edits with typing, email validation, a moving switch, disabled field and saved confirmation" width="1028">

Recorded from real widgets with an injected virtual clock. Reproduce with
`python3 scripts/record-named-controls.py`, which also checks every frame's
names, roles, disabled state and value-free export. [Still](docs/media/named-controls.png).

### Charts an agent reads and drives

Inside a `NamedControl`, a chart reports its data as text and its render-mode
state, and a heatmap reports its selected cell. An agent reads them from a
snapshot, picks a heatmap cell with `set_value` and switches a chart's drawing
mode with `set_chart_render_mode`. The application applies each request through
the same calls its keys use. [Named controls](docs/named-controls.md#query-and-change-chart-render-modes).

<img src="docs/media/chart-agent.gif" alt="An agent reads a CPU chart, a request sparkline and an error heatmap, selects two heatmap cells, then switches the CPU chart from dots to Braille; the sparkline keeps its eighths" width="1028">

Recorded from real widgets driven through the agent API, with a virtual clock:
the agent panel prints what the snapshot returned after each request. The
sparkline cannot draw Braille, so it keeps its eighths and reports no effective
mode. Reproduce with `python3 scripts/record-chart-agent.py`, which checks all
300 frames against the agent snapshot (names, roles, actions, render modes,
selected cell, the glyphs each chart draws and the panel text) and the decoded
GIF's pixels. [Still](docs/media/chart-agent.png).

### Floating panels and feedback

An agent moves and resets an inspector, opens and dismisses an anchored popover,
marks a notification read, dismisses a toast and scrolls notification history.
The example renders real widgets after each request. Reproduce the recording with
`cargo run --release -p lunatui --example feedback_agent -- --cast` and replay the
cast with the renderer used for the widget showcase. [Named controls](docs/named-controls.md).

<img src="docs/media/floating-feedback-agent.gif" alt="An inspector moves across a deployment dashboard, a filter popover opens and closes, and notification history changes as messages are read and dismissed" width="775">

### Chart text modes

Octants, diagonal wedges, sextants, and Braille draw the same line with
different cell geometry. Blended eighths tint fractional bar tips, plain
eighths use solid ink, and two-color half blocks let neighboring pie slices
share a cell. The app can request a mode and read which renderer was used.
[Render mode selection and fallbacks](docs/named-controls.md#query-and-change-chart-render-modes).

<img src="docs/media/chart-modes.gif" alt="The same moving line in octants, diagonal wedges, sextants, and Braille, beside blended and plain eighths sparklines and a two-color half-block pie" width="990">

Recorded from a Kitty window running the `chart-modes` preview. Reproduce on
Linux with Kitty, Xvfb, and FFmpeg.

```sh
EXAMPLE=widget_preview FEATURES=color-profiles WIDTH=90 HEIGHT=30 FONT_SIZE=14 \
FPS=18 SECONDS_TO_RECORD=4 scripts/record-pixels.sh \
  --side lunatui --case chart-modes --width 90 --height 30 --frames 144 --fps 18
```

### Step charts

`GraphType::Step` holds each value level until the next point and draws the
outline; `GraphType::StepArea` fills it down to the axis. Both work in the cell
and pixel renderers and with reversed axis bounds.

<img src="docs/media/chart-step.webp" alt="A queue-depth step outline and a replica-count step area that move with the data in the dark theme" width="1028">

Recorded from the real widget with `CASE=chart-step scripts/record-showcase.sh`
(120×36, 240 frames at 30 fps, truecolor, dark). [Still](docs/media/chart-step.png).

### TextArea

A notes editor with line numbers, selection, incremental search and an undoable checklist edit. TextArea also supports Vim and Emacs keymaps and cursor-following scroll. Enable the off-by-default `text-area` feature.

<img src="docs/media/text-area.webp" alt="TextArea in a project editor: select a checklist passage, find editor, then mark the review complete" width="1028">

Screenshot: [notes editor](docs/media/text-area.png). Recorded with `CASE=text-area FRAMES=270 FPS=30 LAST_FRAME_DURATION=3 scripts/record-showcase.sh`: 120×36 cells at 2× scale, 30 fps, 9 seconds, lossless WebP 45,068 bytes. Selection, search and the edit each hold for 3 seconds. The [source cast](docs/media/text-area.cast) contains unchanged terminal output; `python3 scripts/check-text-area-capture.py` checks its replay and the animation timing.

### Embedded terminal

A Rust workspace beside a real child shell. The terminal runs `cargo test` twice, pauses input while the editor has focus, then resumes and prints a result from the child. `PseudoTerminal` draws the parsed screen; `PtyProcess` separately owns the Unix process and controlling terminal. Enable the off-by-default `terminal` widget feature, or try `cargo run --release -p lunatui --features app,color-profiles --example embedded_terminal -- --workspace .`.

<img src="docs/media/terminal.webp" alt="Real child shell running workspace tests beside Rust source, with terminal focus pausing and resuming" width="1028">

Screenshots: [dark truecolor](docs/media/terminal.png), [dark ANSI 16](docs/media/terminal-ansi16.png), [light truecolor](docs/media/terminal-light.png). The [contact sheet](docs/media/terminal-contact.png) shows nine actual video frames. Captured from source at `9280ff9ff05dafb4cd293b813e44b2f07ee9c983`. `scripts/record-terminal.sh` captures 300 frames at 120×36 and 30 fps in a clean Linux VM, then rasterizes the unchanged cast at 2x scale. Both captured `cargo test` commands execute the two real fixture tests. The fixture is prebuilt to keep compiler paths out of the recording. Input focus and final child output are asserted from the captured terminal region. The [source cast](examples/captures/terminal.cast) is committed. See [ownership, bounds and supported input](docs/embedded-terminal.md).

The benchmark fixture compares identical VT bytes and screen allocation with an independent Ratatui buffer adapter. Side-by-side recordings: [80×24 truecolor](docs/media/terminal-80x24-truecolor.mp4), [200×60 truecolor](docs/media/terminal-200x60-truecolor.mp4), [80×24 ANSI 16](docs/media/terminal-80x24-ansi16.mp4), [200×60 ANSI 16](docs/media/terminal-200x60-ansi16.mp4). Reproduce with `CASE=terminal FRAMES=210 FPS=30 scripts/record-widget.sh`, setting `WIDTH`, `HEIGHT` and `PROFILE` as needed. These parity clips use a deterministic CLI byte stream; the workspace clip above runs the actual child process.

### Chart

With image presentation enabled, `Chart` in Auto mode uses native Lumen vectors when the terminal advertises drawing support. It falls back to the available raster or cell renderer. Axes, labels, and legends stay as text in vector mode. Use `.pixels(false)` to draw in cells.

Requests, CPU and memory saturation, and latency scatter compare Braille with the requested mode, which defaults to Auto. Both plots use the same data. Hourly bars use the full plot. The example runs with `cargo run --release -p lunatui --features image-presenter --example pixel_chart`. To open a specific scene and sample, add `-- 0 18`.

<img src="docs/media/chart-vector.gif" alt="Bright shows Braille beside native Lumen vector plots for requests, CPU and memory saturation, and latency scatter, followed by native hourly bars" width="850">

The 12-second GIF shows eight Bright snapshots of the example on macOS at 850×690 pixels. Each scene shows samples 0 and 18. [Bright 0.1.0-preview.6](https://github.com/moonbase2090/lumen/releases/tag/v0.1.0-preview.6).

<img src="docs/media/chart.webp" alt="Matching Braille and native pixel Chart plots, including Saturation CPU and memory, followed by native hourly bars in a real Kitty terminal" width="1028">

Screenshots: [Requests](docs/media/chart.png), [Saturation CPU/memory](docs/media/chart-saturation.png), [Latency scatter](docs/media/chart-scatter.png). Recorded from a clean source tree at `757abcef18301fcbe72dfbd17c1bf57ce1d1ad98` in a fresh Ubuntu arm64 VM, using `EXAMPLE=pixel_chart FEATURES=image-presenter FONT_SIZE=16 SECONDS_TO_RECORD=24 KEYS=3:u,6:Right,9:u,12:Right,15:u,18:Right,21:u scripts/record-pixels.sh`: 100×32 cells, 1301×801 pixels, 30 fps, 24 seconds, lossless WebP 81,152 bytes. Each sample stays on screen for about 3 seconds. All 720 source frames exactly match one of eight inspected states, with no previous plot under new labels. The stills are unmodified video frames at 0, 7.5, and 13 seconds. No compositing or dropped frames.

Charts use `auto` by default. To request a graphics mode, run `cargo run --release -p lunatui --features image-presenter --example pixel_chart -- kitty`. You can also pass `sixel` or `iterm2`. To start at a specific scene and sample, pass both numbers after the mode, as in `-- kitty 3 18`. Press Left to open the hourly bars, `u` to advance the sample, and `q` to exit.

Kitty uses Unicode placeholder cells in supported tmux and pmux panes. In tmux, set `allow-passthrough` to `on`. If iTerm2 asks to allow terminal-initiated display, approve the demo’s image.

| Kitty in tmux | Kitty in pmux |
| --- | --- |
| <img src="docs/media/chart-kitty-tmux.gif" alt="Hourly request bars updating in Kitty through tmux" width="500"> | <img src="docs/media/chart-kitty-pmux.gif" alt="Hourly request bars updating in Prismattyc through pmux" width="500"> |
| **Sixel in xterm** | **iTerm2 inline images** |
| <img src="docs/media/chart-sixel.gif" alt="Hourly request bars updating as Sixel images in xterm" width="500"> | <img src="docs/media/chart-iterm2.gif" alt="Hourly request bars updating as inline images in iTerm2" width="500"> |

### BarChart

Grouped requests, regional latency, build runs, and queue states keep equal-size Cells and antialiased Pixels views of the same data and sample. Labels and values remain terminal text. Pixels are enabled by default with a measured presenter; `.pixels(false)` keeps the original eighth-block renderer. Try `cargo run --release -p lunatui --example pixel_bar_chart`: arrows change scenes, `u` advances the sample, and `b` switches the right pane to cells and back.

<img src="docs/media/barchart.webp" alt="Matching cell and antialiased pixel BarChart scenes in a real Kitty terminal, including grouped requests, regional latency, build runs, queue states, and restoring pixels after a cell toggle" width="1028">

Screenshots: [Requests](docs/media/barchart.png), [Regional latency](docs/media/barchart-latency.png). Recorded from a clean source tree at `1843c3a090394c864cb36252bb2c478278f1bbab` in a fresh Ubuntu arm64 VM, using `EXAMPLE=pixel_bar_chart FEATURES=image-presenter WIDTH=168 HEIGHT=36 FONT_SIZE=16 SECONDS_TO_RECORD=24 KEYS=3:u,6:Right,9:u,12:Right,15:Right,18:b,21:b scripts/record-pixels.sh`: 168×36 cells, 2185×901 pixels, 30 fps, 24 seconds, lossless WebP 43,442 bytes. Eight steps hold for about 3 seconds each; restoring Pixels repeats the earlier Queue state exactly. All 720 source frames and all eight WebP frames match the seven inspected states. The stills are unmodified video frames at 1 and 7 seconds. No compositing or dropped frames.

### StackedBar

`StackedBar` splits one whole into colored parts, each as wide as its share, with
edges that land to an eighth of a cell and a dotted tail for what is left.

<img src="docs/media/stacked-bar.webp" alt="Five memory bars, each split into app, cache, buffers and shared parts that grow and shrink with the data in the dark theme" width="1028">

Recorded from the real widget with `WIDTH=70 HEIGHT=14 CASE=stacked-bar scripts/record-showcase.sh`
(240 frames at 30 fps, truecolor, dark). [Still](docs/media/stacked-bar.png).

### Gauge

The complete deployment board keeps equal-size Cells and antialiased Pixels views of the same rollout stage, with all three cards, seven tasks, event history and status text. The native fill uses the continuous ratio; `.pixels(false)` keeps the original whole-cell or eighth-block renderer. Try `cargo run --release -p lunatui --example pixel_gauge`: arrows change stages, `u` advances the sample, and `b` switches the right pane to cells and back.

<img src="docs/media/gauge.webp" alt="Matching Cells and antialiased Pixels Gauge fills in the complete deployment board, including retiring the native image when cells are selected and restoring it afterward" width="1028">

Screenshot: [Ramp](docs/media/gauge.png). Recorded from a clean source tree at `edff78a97f2d303b2362eb0875e0e43a9c3b9dcf` in a fresh Ubuntu arm64 VM, using `EXAMPLE=pixel_gauge FEATURES=image-presenter WIDTH=200 HEIGHT=44 FONT_SIZE=16 SECONDS_TO_RECORD=24 KEYS=3:Right,6:Right,9:Right,12:Right,15:Right,18:b,21:b scripts/record-pixels.sh`: 200×44 cells, 2601×1101 pixels, 30 fps, 24 seconds, lossless WebP 98,418 bytes. All eight steps hold between 2.5 and 3.5 seconds. All 720 source frames and all eight WebP frames match the seven inspected states; restoring Pixels repeats the earlier Almost frame exactly. Pixel checks confirm native fractional width and image retirement on the cell toggle. The still is the unmodified video frame at 13 seconds. No compositing or dropped frames.

### MarkdownView

A docs reader: a page list beside a scrolling Markdown view, with headings and rules, hanging-indent lists, task items, quotes, code blocks, boxed tables, inline emphasis, code, and underlined links, and a scrollbar sized from the document. The reader moves through three pages.

<img src="docs/media/markdown.webp" alt="MarkdownView widget: a docs reader in the dark theme" width="1028">

Screenshot: [docs/media/markdown.png](docs/media/markdown.png). Recorded with `scripts/record-showcase.sh` (`CASE=markdown`, 120×36 at 2x scale, `FRAMES=218`, dark, lossless animated WebP, about 11 seconds).

### Breadcrumbs

A file browser: descending through six directories changes the file list, sizes, dates, preview, and visited trail at each step, the path bar narrows until its middle collapses to `…` and widens again, the segment under the pointer is underlined, and a click on `Projects` jumps back up the path.

<img src="docs/media/breadcrumbs.webp" alt="Breadcrumbs widget: a path bar over a file browser with per-directory contents, preview, and visited trail in the dark theme" width="1028">

Screenshot: [docs/media/breadcrumbs.png](docs/media/breadcrumbs.png). Recorded with `scripts/record-showcase.sh` (`CASE=breadcrumbs`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 12 seconds).

### Split panes

A four-pane workspace (files, editor, terminal, inspector) whose dividers are dragged with the pointer: the grabbed divider is highlighted and the panes on both sides follow it one cell at a time, then the editor is zoomed to fill the screen and restored.

<img src="docs/media/split.webp" alt="Split panes: dividers dragged and a pane zoomed in the dark theme" width="1028">

Screenshot: [docs/media/split.png](docs/media/split.png). Recorded with `scripts/record-showcase.sh` (`CASE=split`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 12 seconds).

### Canvas

Scope, Globe, System CPU/memory/network, Clock/tree, Flock, and Pings keep equal-size Braille and antialiased pixel views of the same scene and sample. Labels stay as terminal text. Pixels are enabled by default with a measured presenter; `.pixels(false)` retains the original cell renderer. Try `cargo run --release -p lunatui --example pixel_canvas`: arrows change scenes, `u` advances the sample, and `b` switches the right pane to cells and back.

<img src="docs/media/canvas.webp" alt="Matching Braille and antialiased pixel Canvas scenes in a real Kitty terminal, followed by switching the right pane to cells and restoring pixels" width="1028">

Screenshots: [Scope](docs/media/canvas.png), [Clock and tree](docs/media/canvas-clock.png). Recorded from a clean source tree at `2c45e6a1d57b4c0ca5cce5ed89b95ac90e8cdfc7` in a fresh Ubuntu arm64 VM, using `WIDTH=120 HEIGHT=36 FONT_SIZE=16 SECONDS_TO_RECORD=24 EXAMPLE=pixel_canvas FEATURES=image-presenter KEYS=3:Right,6:Right,9:Right,12:Right,15:Right,18:b,21:b scripts/record-pixels.sh`: 120×36 cells, 1561×901 pixels, 30 fps, 24 seconds, lossless WebP 292,106 bytes. Each scene stays on screen for about 3 seconds. All 720 source frames retain graph pixels, including cells-to-pixels restoration. The stills are unmodified video frames at 0 and 10.5 seconds. Coastlines are from Natural Earth, public domain.

### Toast

A timed toast stack over an operations console: boxed toasts stack up in the corner of the pane they belong to, one-row status toasts stack on the bottom rows, and each goes away when its time is up, so a newer message sits above an older one and a status message sits above them all.

<img src="docs/media/toast.webp" alt="Toast stack: pane toasts and status toasts appearing and expiring over an operations console in the dark theme" width="1028">

Screenshot: [docs/media/toast.png](docs/media/toast.png). Recorded with `scripts/record-showcase.sh` (`CASE=toast`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 12 seconds).

### Tab reordering

A release pipelines screen with a boxed tab strip reordered by the pointer. Pressing a tab selects it and lifts it off the strip. While it follows the pointer, the other tabs slide aside and an empty slot marks where it will land. On release it settles into that slot, and the selection stays on it. Three drags run: Builds forward, Deploys to the front, and Logs to the end. Each tab shows live content: a builds table with a running build, deploys with a rollout in progress, and a streaming log.

<img src="docs/media/tabs-drag.webp" alt="TabsDrag: a tab lifted off a boxed strip and dropped into a new position over builds, deploys and logs panes, in the dark theme" width="1028">

Screenshot: [docs/media/tabs-drag.png](docs/media/tabs-drag.png). Recorded with `scripts/record-showcase.sh` (`CASE=tabs-drag`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 12 seconds).

### Trend text for table cells

`braille_trend(values, cells, bounds)` returns a one-line history as Braille text,
two samples per cell, to put in a table cell beside the current value.

<img src="docs/media/braille-trend.webp" alt="A service latency table whose last column draws each service's recent history as a one-line Braille trend that moves with the data in the dark theme" width="1028">

Recorded from the real function with `WIDTH=60 HEIGHT=12 CASE=table-trend scripts/record-showcase.sh`
(240 frames at 30 fps, truecolor, dark). [Still](docs/media/braille-trend.png).

### Table sorting, selection and resizing

A live service inventory whose latencies and error rates update while you work. The cursor walks the services, and slow or failing values are colored by a per-cell style closure. A click on the p95 header sorts slowest first and marks the column `▼`, keeping the cursor on its service. Shift+Down selects a range of four services, listed in the details pane. Dragging the Service divider widens that column while the others keep their widths.

<img src="docs/media/table-upgrades.gif" alt="Table: sorting by p95, a range selection, per-cell colors and a resized column in a live service inventory in the dark theme" width="1028">

Screenshot: [docs/media/table-upgrades.png](docs/media/table-upgrades.png). Recorded with `scripts/record-widget.sh` (`CASE=table-sorted`, 120×36, `FRAMES=250` at 30 fps, truecolor, dark, about 8 seconds plus a 3-second hold, 234 KB).

### Key hint bar

A release console whose bottom line is a `KeyHintBar` built from the keymap of the current mode: browsing shows move, open, search, publish, and quit; typing a search filter swaps it for apply, clear, and cancel; the publish confirmation shows yes, go back, and cancel. The bar redraws from whichever keymap is active, so it never lists a key that does nothing.

<img src="docs/media/key-hints.webp" alt="KeyHintBar: the bottom hint line changing with the keymap while a release console moves between browsing, searching, and confirming, in the dark theme" width="1028">

Screenshot: [docs/media/key-hints.png](docs/media/key-hints.png). Recorded with `scripts/record-showcase.sh` (`CASE=key-hints`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 12 seconds).

### List icons and marks

A pull request list: a status icon before each title, a right-aligned number and area mark on every row, and a highlight symbol on the focused row whose band covers the whole row. The selection walks down the list, the list scrolls to keep it in view, a pull request changes state, and a new one arrives at the top.

<img src="docs/media/list-icons.webp" alt="List: rows with status icons, right-aligned marks, and a highlight symbol over a pull request list in the dark theme" width="1028">

Screenshot: [docs/media/list-icons.png](docs/media/list-icons.png). Recorded with `scripts/record-showcase.sh` (`CASE=list-icons`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 12 seconds).

### Toggle

A settings screen: switches in two groups, each with a one-line description, the focused switch drawn with a bold label and a focus-ring knob, and a live view of the settings file that changes as each switch flips. Focus moves through the switches and each one is toggled in turn, over two passes.

<img src="docs/media/toggle.webp" alt="Toggle: a settings screen with on/off switches flipping while a settings file view updates, in the dark theme" width="1028">

Screenshot: [docs/media/toggle.png](docs/media/toggle.png). Recorded with `scripts/record-showcase.sh` (`CASE=toggle`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 12 seconds).

### Radio group

A preferences screen with three radio groups: a vertical theme list, a horizontal text size row, and an update channel with an option that is not available. The arrow keys step through each group in turn, skipping the disabled option and wrapping around; the focused group's title and option light up, and a preview pane follows every change.

<img src="docs/media/radio-group.webp" alt="RadioGroup: three radio groups stepping through their options with a preview pane following, in the dark theme" width="1028">

Screenshot: [docs/media/radio-group.png](docs/media/radio-group.png). Recorded with `scripts/record-showcase.sh` (`CASE=radio-group`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 12 seconds).

### Form

An account form composed from widgets: a `Form` lays out labelled rows with required markers, hints, and validation messages, and the inputs are the caller's own widgets (text fields, a radio group, a toggle). Fields fill in as focus moves through them, a submit with missing or short values shows messages and jumps focus to the first one, and the messages clear as the fields are corrected.

<img src="docs/media/form.webp" alt="Form: an account form with required markers, hints, and validation messages around text, radio, and toggle inputs, in the dark theme" width="1028">

Screenshot: [docs/media/form.png](docs/media/form.png). Recorded with `scripts/record-showcase.sh` (`CASE=form`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 12 seconds).

### Tooltip

An editor screen with a toolbar, a file tree, source with a warning in the gutter, and a status bar. The pointer rests on Save, Run and Settings, on the gutter warning, and on two status items, and each hint appears after a short delay: under the toolbar buttons, slid left at the right edge, beside the gutter with its message wrapped, and above the status bar where there is no room below. No hint covers what it points at.

<img src="docs/media/tooltip.webp" alt="Tooltip: hints appearing beside toolbar buttons, a gutter warning and status items in an editor screen, in the dark theme" width="1028">

Screenshot: [docs/media/tooltip.png](docs/media/tooltip.png). Recorded with `scripts/record-showcase.sh` (`CASE=tooltip`, 120×36 at 2x scale, `FRAMES=270`, dark, lossless animated WebP, about 9 seconds plus a 2-second hold).

### PieChart

A cluster overview of live traffic: a high-resolution braille pie of requests by region sweeps in with an eased reveal and redraws its shares every frame from live rates. The highlight then steps through each region, pulling its slice out and following it in the legend, the regions table and the detail line, while a braille line chart beside it tracks total requests over the last 40 seconds. Slice colors stay apart from each other in the dark, light, and 16-color palettes.

For antialiased pixels, wrap the chart in `PixelPieChart` and attach the frame's image sink. Pixel support is enabled by default. Use `.pixels(false)` on the widget or `RunOptions` to select Braille explicitly. Kitty, iTerm2 inline images, and Sixel use the shared presenter. Unsupported terminals use Braille. Try `cargo run --release -p lunatui --features image-presenter --example pixel_pie_chart`. Add `-- --compare --hold 96` for two complete cluster views at the same held tick, including the regions table, detail line and trend. The native side renders the pie, legend swatches and trend in pixels. Press `b` to switch its graphs to cells, Space to hide or restore both panes, arrows to change region, and `u` to advance a held tick. See the [widget reference](lunatui-widgets/README.md) for text-layering and resource limits.


<img src="docs/media/pixel-pie-chart.gif" alt="Complete cluster twins in a real Kitty terminal: Braille pie and trend on the left, antialiased pie, legend swatches and trend on the right" width="1028">

Pixel comparison screenshot: [docs/media/pixel-pie-chart.png](docs/media/pixel-pie-chart.png). The 10-second, 10 fps GIF is converted from a real Kitty 0.26.5 terminal capture at 248×44 cells and font size 12; it is 1.4 MiB and 2481×837 pixels. The capture shows seven seconds of live reveal and share redraws, then switches between native and Braille while both charts remain visible. The full-resolution 12 fps WebP from the same capture is also available at [docs/media/pixel-pie-chart.webp](docs/media/pixel-pie-chart.webp). Run `python3 scripts/check-pie-recording.py <capture-dir> --gif docs/media/pixel-pie-chart.gif` to verify live motion and ensure both panels stay visible in every source and GIF frame. The still is a frame from that terminal capture.

<img src="docs/media/pie-chart.webp" alt="PieChart: a braille pie of live request shares by region, with a regions table and a request trend, on a cluster overview screen in the dark theme" width="1028">

Screenshot: [docs/media/pie-chart.png](docs/media/pie-chart.png), plus the [light theme](docs/media/pie-chart-light.png) and the [16-color profile](docs/media/pie-chart-ansi16.png). Recorded with `scripts/record-showcase.sh` (`CASE=pie-chart`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 10 seconds).

### HexViewer

A firmware inspector: the cursor walks the image header byte by byte, a shift-selection takes the four-byte version and then a section name, pages jump into the boot log strings and the vector table, and a mouse-wheel scroll moves the view while the cursor stays put. The viewer draws only the visible rows of a 4 KB image, colors bytes by kind, and the inspector pane reads the values under the cursor.

<img src="docs/media/hex-viewer.webp" alt="HexViewer: a cursor and selection moving through a firmware image in the dark theme" width="1028">

Screenshot: [docs/media/hex-viewer.png](docs/media/hex-viewer.png). Recorded with `scripts/record-showcase.sh` (`CASE=hex-viewer`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 10 seconds).

### Progress bar

A release pipeline with determinate checkout and overall bars, colored compile and test segments, and an indeterminate upload. Both panes share the original stages, notes and log at the same tick. The left uses eighth-block cells; the right uses continuous pixel bands. The recording also shows completion, focused and disabled states, then switches native rendering off and on.

<img src="docs/media/progress-bar.webp" alt="ProgressBar: the complete release pipeline in matching Cells and Pixels panes, with all modes and states" width="1400">

Screenshot: [docs/media/progress-bar.png](docs/media/progress-bar.png). Recorded from a real Kitty window with `scripts/record-pixels.sh` (`EXAMPLE=pixel_progress`, `FEATURES=image-presenter`, 248×44, font size 14, 30 fps, 30 seconds, lossless animated WebP). Each scene holds for about three seconds.

### Accordion

A pipeline settings screen: sections with a caret, a title, and a badge open and close one after another, each body growing and shrinking through a reveal fraction the app raises and lowers every tick. The accordion draws the headers and gives back the body rectangles, so the app fills them with its own content, and the summary pane follows the focused section.

<img src="docs/media/accordion.webp" alt="Accordion: sections opening and closing on a pipeline settings screen in the dark theme" width="1028">

Screenshot: [docs/media/accordion.png](docs/media/accordion.png). Recorded with `scripts/record-showcase.sh` (`CASE=accordion`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 12 seconds).

### Tree

A file browser over the workspace: folders open with a caret turn, guide lines run down through the open ones, and the selection walks the visible rows, stepping into a folder and back out to its parent. The app keeps a `TreeState` across frames — which nodes are open, which one is selected, and where the view starts — and the detail pane follows the selected node.

<img src="docs/media/tree.webp" alt="Tree: a file browser opening folders and moving the selection through the rows in the dark theme" width="1028">

Screenshot: [docs/media/tree.png](docs/media/tree.png). Recorded with `scripts/record-showcase.sh` (`CASE=tree`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 10 seconds).

### Number input

A render queue's export settings: each field is a spin box with minus and plus buttons, a step, a range, and decimals, and the screen nudges them one after another while the estimate beside them follows. One field is typed by hand: the empty text shows in the fail color with a caret, digits arrive one at a time, and the committed value snaps to the field's decimals. The widget draws the field and gives back the rules (`nudge`, `parse`, `accepts`, `format`) and the button cells for the app's own key and mouse handling.

<img src="docs/media/number-input.webp" alt="NumberInput: spin boxes stepping and one field being typed on an export settings screen in the dark theme" width="1028">

Screenshot: [docs/media/number-input.png](docs/media/number-input.png). Recorded with `scripts/record-showcase.sh` (`CASE=number-input`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 10 seconds).

### Slider

A studio mixer: eight channel faders with a focus knob and the value beside each, four range sliders for equalizer bands whose two ends drift independently, and an output level that follows the master and music faders. The track fills with half-cell precision, so a fader moves in smaller steps than the cell grid, and the focused channel sweeps while the others hold their positions.

<img src="docs/media/slider.webp" alt="Slider: channel faders and equalizer range sliders with half-cell positions over a mixer screen in the dark theme" width="1028">

Screenshot: [docs/media/slider.png](docs/media/slider.png). Recorded with `scripts/record-showcase.sh` (`CASE=slider`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 12 seconds).

### Tag input

A journal editor: the tags wrap onto a second row, typing narrows a list of suggestions, a tag that is already there is refused with a message, the arrow keys select the last chip and delete removes it, and the count beside the label follows.

<img src="docs/media/tag-input.webp" alt="TagInput in a journal editor: wrapping tag chips, a suggestion list under the field, a duplicate tag warning, a chip removed, and the tag count updating in the dark theme" width="1028">

Screenshot: [docs/media/tag-input.png](docs/media/tag-input.png). Recorded with `scripts/record-showcase.sh` (`CASE=tag-input`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 10 seconds).

### Notification center

An inbox beside a deploy dashboard: toasts pop up as events arrive and each one lands in the history with an unread mark and a count in the header, the arrow keys move through the list and read what they pass, a dismissed entry drops out, and marking all read turns the header to "All read".

<img src="docs/media/notification-center.webp" alt="NotificationCenter: a notification history growing as toasts arrive, unread marks turning to read as the selection moves, a dismissed entry, and an all-read header in the dark theme" width="1028">

Screenshot: [docs/media/notification-center.png](docs/media/notification-center.png). Recorded with `scripts/record-showcase.sh` (`CASE=notification-center`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 9 seconds).

### Date picker

A trip form with two months side by side: the arrow keys move the cursor a day at a time, a range stretches from the first chosen day with its ends filled and a band between, days outside the allowed dates are dimmed, the cursor crosses into the next month, and the summary line confirms the range.

<img src="docs/media/date-picker.webp" alt="DatePicker: two months side by side with a date range growing across them, filled range ends, dimmed days outside the bounds, and a confirmed summary in the dark theme" width="1028">

Screenshot: [docs/media/date-picker.png](docs/media/date-picker.png). Recorded with `scripts/record-showcase.sh` (`CASE=date-picker`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 7 seconds).

### Combo box

A deployment form with a region field: the drop-down opens, arrows move the highlighted row and scroll the six-row list, typing narrows the thirteen regions with the matched text marked, and the chosen value closes the list back into the field.

<img src="docs/media/combo-box.webp" alt="ComboBox: a deployment form whose region field opens a filtered drop-down list, narrows as text is typed, and settles on the chosen region in the dark theme" width="1028">

Screenshot: [docs/media/combo-box.png](docs/media/combo-box.png). Recorded with `scripts/record-showcase.sh` (`CASE=combo-box`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 9 seconds).

### Select

A release settings form with an environment field: the drop-down opens over the form with a check on the chosen environment, the highlighted row steps down through production and canary and back, and choosing production closes the list and updates the host in the form and the summary.

<img src="docs/media/select.webp" alt="Select: a release settings form whose environment field opens a drop-down list with a check on the chosen environment, steps through the options, and settles on production in the dark theme" width="1028">

Screenshot: [docs/media/select.png](docs/media/select.png). Recorded with `scripts/record-showcase.sh` (`CASE=select`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 8 seconds).

### File picker

An open-files screen: the picker lists a project folder with a path bar, a filter line, size and modified columns and a count, narrows to names containing "re" as the filter is typed, steps down the rows while the list scrolls with a thumb, marks Cargo.toml, README.md and release.tar.gz with checks, and a selection panel and a details panel follow the marks and the active row in the dark theme. The surrounding scene is built from `Block`, `Paragraph` and `StatusBar`.

<img src="docs/media/file-picker.webp" alt="File picker: an open-files screen whose list narrows to names containing re, then steps through a project folder with a scroll thumb, marks three files with checks, and updates a selection panel and a details panel in the dark theme" width="1028">

Screenshot: [docs/media/file-picker.png](docs/media/file-picker.png). Recorded with `scripts/record-showcase.sh` (`CASE=file-picker`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 8 seconds).

### Diff view

A code review: a unified diff of a grid change with hunk headers, two line-number columns, removed and added lines in their own colors, and the changed part of each paired line inverted. It scrolls through both hunks, then switches to the side-by-side layout, where each removed line sits across from the line that replaced it.

<img src="docs/media/diff.webp" alt="DiffView: a code review scrolling a unified diff and then a side-by-side diff with highlighted changes in the dark theme" width="1028">

Screenshot: [docs/media/diff.png](docs/media/diff.png). Recorded with `scripts/record-showcase.sh` (`CASE=diff`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 8 seconds).

### Log view

A service console: log lines stream into a ring buffer and scroll in from the bottom with a level label, a time, and a target column. The level filter then rises to warnings and errors, and a text filter keeps only the lines that mention the database, highlights the match, and scrolls back through the history before returning to follow the newest line.

<img src="docs/media/logs.webp" alt="LogView: a service console following new log lines, then filtering by level and text with a highlighted match in the dark theme" width="1028">

Screenshot: [docs/media/logs.png](docs/media/logs.png). Recorded with `scripts/record-showcase.sh` (`CASE=logs`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 10 seconds).

### Search box

A widget catalog with live filtering: the query is typed one character at a time (and backspaced), the list narrows to the items that contain every term with the matched text highlighted, the count on the right follows, and `n` steps the active match with the details pane following it. The widget draws the field and hands back the rules (`filter` with smart case and match ranges, `step` through the matches, `put_highlighted` for drawing a row with its matches marked) and the clear button's cell for the app's own key and mouse handling.

<img src="docs/media/search-box.webp" alt="SearchBox: a catalog filtered live with highlighted matches and a match count in the dark theme" width="1028">

Screenshot: [docs/media/search-box.png](docs/media/search-box.png). Recorded with `scripts/record-showcase.sh` (`CASE=search-box`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 10 seconds).

### Popover

A deploy console with a toolbar, a table of deploys and an activity log. Filter opens a status list under its button, and unticking queued drops those rows. A click on the table closes it. Sort, at the right edge, opens slid left to stay on screen, and choosing By service re-sorts the table. Columns hides the Version column, and Escape closes it. No popover covers its button.

<img src="docs/media/popover.webp" alt="Popover: filter, sort and column panels opening under toolbar buttons in a deploy console, in the dark theme" width="1028">

Screenshot: [docs/media/popover.png](docs/media/popover.png). Recorded with `scripts/record-showcase.sh` (`CASE=popover`, 120×36 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 8 seconds plus a 2-second hold).

### Code view

A code review screen with a file list, the source with line numbers and gutter marks for changes, an error, a warning and a breakpoint, and a problems pane whose check run keeps moving. The cursor walks down the file and the view scrolls with it. `]e` jumps to the error, `l` scrolls right to the end of its long line, `0` scrolls back, and `]c` jumps to the next change. A small highlighter written against the highlight hook colors keywords, strings, numbers and comments.

<img src="docs/media/code-view.gif" alt="Code view: line numbers, gutter marks and highlighted Rust source in a review screen in the dark theme" width="1028">

Screenshot: [docs/media/code-view.png](docs/media/code-view.png). Recorded with `scripts/record-widget.sh` (`CASE=code-view`, 120×36, `FRAMES=250` at 30 fps, truecolor, dark, about 8 seconds plus a 3-second hold, 243 KB).

### Button

A release console with live checks and a deploy history. Enter presses Run checks and the four checks start. Tab moves focus to Roll back, then Cancel, then back, and skips the disabled Deploy to prod button until the checks pass. A pointer then presses Deploy to prod and the rollout starts. The buttons show the normal, primary and destructive variants and the focused, pressed, disabled, hover, invalid and open states. The pointer rests on Deploy to prod (hover) before it clicks (pressed), Enter on Deploy while the checks run marks it invalid, and Enter on Roll back opens its list of releases (open).

<img src="docs/media/button.gif" alt="Button: focused, hover, pressed, invalid, open, disabled, primary and destructive buttons in a release console in the dark theme" width="1028">

Screenshot: [docs/media/button.png](docs/media/button.png). Recorded with `scripts/record-widget.sh` (`CASE=button`, 120×36, `FRAMES=270` at 30 fps, truecolor, dark, about 9 seconds plus a 2-second hold, 131 KB).

### UI button

The `lunatui-button` crate in a deploy console. The run is scripted, not interactive: focus steps across the five variants (Deploy, Rollback, Promote, Diff, Logs) and then the four option toggles, and the script presses each one as it goes. The size row shows Small, Medium and Large, and the Disabled button is muted text with no fill.

<img src="docs/media/ui-button.gif" alt="lunatui-button: default, destructive, secondary, outline and ghost buttons, three sizes, a disabled button and option toggles in a deploy console in the dark theme" width="1028">

Screenshot: [docs/media/ui-button.png](docs/media/ui-button.png). Recorded from `cargo run --release -p lunatui-button --example ui_button` (120×36, 270 frames at 30 fps, truecolor, dark, about 8 seconds) with the pinned agg.

### UI choice

The `lunatui-choice` crate in a notification preferences screen. The run is scripted, not interactive: focus steps through the checkboxes, a radio group, two switches and the Save button, and flips them as it goes. The summary card follows, `[-]` follows how many events are on, and the badge reads unsaved until Save is pressed. Checked boxes and the on switch use the primary color, focus uses the ring color, `[-]` marks a group with only some choices on, and the text message switch is disabled and dim.

<img src="docs/media/ui-choice.gif" alt="lunatui-choice: checkboxes, a mixed checkbox, a radio group and switches, with a disabled switch, in a notification preferences screen in the dark theme" width="1028">

Screenshot: [docs/media/ui-choice.png](docs/media/ui-choice.png). Recorded from `cargo run --release -p lunatui-choice --example ui_choice` (120×36, 270 frames at 30 fps, truecolor, dark, about 10 seconds) with the pinned agg.

### Checkbox parity

Native `lunatui-choice::Checkbox` on the left and `tui-checkbox` 0.5.3 on the right
render the same preferences and state changes. The group moves through unchecked,
mixed and checked, focus steps down the choices, and the disabled weekly summary
stays fixed. The native preview below is real widget output.

<img src="docs/media/checkbox-80x24-truecolor-dark.gif" alt="Checkbox preferences with moving focus, unchecked, mixed and checked states, and a fixed disabled choice" width="691">

[Screenshot](docs/media/checkbox-80x24-truecolor-dark-lunatui.png),
[80x24 side-by-side recording](docs/media/checkbox-80x24-truecolor-dark-side-by-side.mp4),
[200x60 side-by-side recording](docs/media/checkbox-200x60-truecolor-dark-side-by-side.mp4).
The [recording guide](docs/recording-checkbox.md) reproduces both sizes, light/dark
themes and truecolor/256/16-color profiles with the pinned renderer.

### Node graph

The native node graph routes repository and check inputs into a package and release.
The scripted comparison moves selection, pulses the selected border and publishes
the release. Both implementations use the same nodes, port rows and theme styles.

<img src="docs/media/node-graph-80x24-truecolor-dark.gif" alt="Native node graph with two inputs, package and release, moving selection and routed connections" width="691">

[Screenshot](docs/media/node-graph-80x24-truecolor-dark-lunatui.png),
[80x24 side-by-side](docs/media/node-graph-80x24-truecolor-dark-side-by-side.mp4),
[200x60 side-by-side](docs/media/node-graph-200x60-truecolor-dark-side-by-side.mp4).

The [actual Kitty recording](docs/media/node-graph-kitty.webp) and
[screenshot](docs/media/node-graph-kitty.png) show antialiased geometry, the pixel/cell
toggle and both themes. The [recording guide](docs/recording-node-graph.md) covers the
full size/theme/profile matrix and the timing scope.

### WidgetList parity

Native `WidgetList` on the left and `tui-widget-list` 0.15.3 on the right render the
same activity feed: section headings, messages, progress bars and a bordered alert,
each a different height. The selection steps down the feed, and items at the edges
scroll in and out row by row. The native preview below is real widget output, and
the native frame is about 2.4 times faster at 80x24 and 4.3 times at 200x60 (see the
[recording guide](docs/recording-widget-list.md)).

<img src="docs/media/widget-list-80x24-truecolor-dark.gif" alt="An activity feed list of different-height items with a moving selection and rows scrolling in and out at the edges" width="691">

[Screenshot](docs/media/widget-list-80x24-truecolor-dark-lunatui.png),
[80x24 side-by-side recording](docs/media/widget-list-80x24-truecolor-dark-side-by-side.mp4),
[200x60 side-by-side recording](docs/media/widget-list-200x60-truecolor-dark-side-by-side.mp4).

### LayoutDebug

An operations screen with live numbers: a services list, three stat cards, a load chart and an event log, all placed with `Layout`. At about two seconds the `LayoutDebug` overlay switches on and outlines every box with its `WxH` size, each box in its own theme color. The services column then widens and narrows again and the labels follow the new sizes, and the overlay switches off at the end.

<img src="docs/media/layout-debug-120x36-truecolor-dark.gif" alt="An operations screen with live numbers; a layout debug overlay outlines the services list, stat cards, chart and log with their sizes while the services column resizes" width="1028">

[Screenshot](docs/media/layout-debug-120x36-truecolor-dark.png). Recorded with `scripts/record-showcase.sh` (`CASE=layout-debug`, 120×36, `FRAMES=270`, dark, truecolor), about 9 seconds; the scene is `examples/layout_debug_showcase.rs`.

### UI dialog

The `lunatui-dialog` crate in a project list. The run is scripted, not interactive: a prompt renames a project as its name is typed, an alert dialog asks before deleting it with a danger-colored action, and an alert reports the result. The panel is centered over a dimmed screen with a rounded border; focus uses the ring color and Delete uses the destructive color.

<img src="docs/media/ui-dialog.gif" alt="lunatui-dialog: a rename prompt, a delete confirmation with a destructive action and a deleted alert over a project list in the dark theme" width="1028">

Screenshot: [docs/media/ui-dialog.png](docs/media/ui-dialog.png). Recorded from `cargo run --release -p lunatui-dialog --example ui_dialog` (120×36, 270 frames at 30 fps, truecolor, dark, about 11 seconds).

### UI field

A profile edit moves from name and email entry to saved settings. An incomplete email shows
its validation error, notifications switch on and off, and focus skips the disabled workspace
field before reaching Save. All labels, fields, switch positions and confirmations come from
the widgets.

<img src="docs/media/named-controls.gif" alt="Profile settings with progressive typing, validation, notifications and a saved confirmation in the dark theme" width="1028">

[Still](docs/media/named-controls.png). Recorded with `scripts/record-named-controls.py`
at 120×36, dark theme, using the pinned agg renderer. The script checks the decoded duration,
distinct frames and switch pixels as well as every frame's named controls.

### Mermaid diagrams

A documentation reader shows Mermaid source next to its terminal preview. A deployment flow has a decision, labeled branches and a retry cycle. The preview switches to horizontal layout, then a release sequence with messages, replies, a failure branch and a note. The sequence scrolls to its result and switches to ASCII lines.

<img src="docs/media/mermaid.webp" alt="Mermaid flowchart and sequence diagram previews beside their source in a documentation reader" width="1028">

Screenshot: [docs/media/mermaid.png](docs/media/mermaid.png). Recorded with `scripts/record-mermaid.sh` at 120×36, dark theme, 300 frames at 30 fps and 2× scale.

### Command palette

An editor opens a file and splits its workspace through the command palette. Short queries match characters with gaps, the selected command follows arrow keys, and Enter applies it to the editor. A final query finds no commands; Escape closes the panel and returns focus to the editor. Titles, detail text, shortcut hints and match highlights come from the real widget.

<img src="docs/media/command-palette.webp" alt="Command palette filtering and running commands over a Rust editor in the dark theme" width="1028">

Screenshot: [docs/media/command-palette.png](docs/media/command-palette.png). Recorded with `scripts/record-command-palette.sh` at 120×36, dark theme, 300 frames at 30 fps and 2× scale.

### Dialog

A branch manager with a live activity feed and CI checks that keep moving behind each dialog. Deleting `feature/login` asks for confirmation with focus on Cancel; Tab moves to the red Delete branch button and Enter deletes it, then focus goes back to the branch list. Renaming `feature/search` opens a prompt and the new name is typed into its field. Deleting the protected `main` branch shows an alert. Tab only cycles inside the open dialog.

<img src="docs/media/dialog.gif" alt="Dialog: confirm, prompt and alert dialogs over a live branch manager in the dark theme" width="1028">

Screenshot: [docs/media/dialog.png](docs/media/dialog.png). Recorded with `scripts/record-widget.sh` (`CASE=dialog`, 120×36, `FRAMES=250` at 30 fps, truecolor, dark, about 8 seconds plus a 3-second hold, 227 KB).

### Sparkline

The service board keeps equal-size Cells and antialiased Pixels views of all ten lanes and the selected inspector. CPU, Network, Requests, Errors, Cache and Connections scenes share their data, styles and layout. Labels and statistics remain terminal text. Pixels are enabled by default with a measured presenter; `.pixels(false)` keeps the original eighth-block renderer. Try `cargo run --release -p lunatui --example pixel_sparkline`: arrows select scenes, `u` advances the sample, and `b` switches the right pane to cells and back.

<img src="docs/media/sparkline.webp" alt="Matching Cells and antialiased Pixels Sparkline service boards in a real Kitty terminal, including all ten lanes, the selected inspector, hot error styling, and restoring pixels after a cell toggle" width="1028">

Screenshots: [CPU](docs/media/sparkline.png), [Errors](docs/media/sparkline-errors.png). Recorded from a clean source tree at `489ed9f350a8a7e24f11d4399d0b61f6a9e6e236` after merging current main in a fresh Ubuntu arm64 VM, using `EXAMPLE=pixel_sparkline FEATURES=image-presenter WIDTH=200 HEIGHT=44 FONT_SIZE=16 SECONDS_TO_RECORD=24 KEYS=3:Right,6:Right,9:Right,12:Right,15:Right,18:b,21:b scripts/record-pixels.sh`: 200×44 cells, 2601×1101 pixels, 30 fps, 24 seconds, lossless WebP 108,664 bytes. All eight steps hold for 2.7–3.3 seconds. All 720 source frames and all eight WebP frames match the seven inspected states; restoring Pixels repeats the earlier Connections frame exactly. The stills are unmodified video frames at 1 and 10 seconds. No compositing or dropped frames.

### Paragraph

Two panes of the same text. The left pane wraps with `TextWrap { trim: true }` while its width shrinks and grows, so the lines re-break at spaces. The right pane draws the text without wrapping and scrolls it sideways with the column offset shown under it. Each pane is cleared before every frame because `Paragraph` writes only the cells its text covers.

<img src="docs/media/paragraph.webp" alt="Paragraph widget: wrapped text in a pane that changes width, and unwrapped text scrolling sideways, in the dark theme" width="1028">

Screenshot: [docs/media/paragraph.png](docs/media/paragraph.png), a frame at four seconds. Recorded with `scripts/record-showcase.sh` (`CASE=paragraph`, `HEIGHT=14`, 120×14 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 8 seconds plus a 2-second hold, 1.9 MB).

### LineGauge

Five transfers with a `LineGauge` each, filling at different speeds in the accent, ok, warn, focus and fail colors. The last one stays at one percent to show that any progress above zero draws at least one cell.

<img src="docs/media/line-gauge.webp" alt="LineGauge widget: five transfer lines filling at different speeds, with a small last one showing a single cell, in the dark theme" width="1028">

Screenshot: [docs/media/line-gauge.png](docs/media/line-gauge.png), a frame at four seconds. Recorded with `scripts/record-showcase.sh` (`CASE=line-gauge`, `HEIGHT=14`, 120×14 at 2x scale, `FRAMES=240`, dark, lossless animated WebP, about 8 seconds plus a 2-second hold, 143 KB).

### Effects

A release-pipeline panel drawn with real widgets, then faded in, held and faded out with `lunatui_runtime::effect::Effect`. The panel on the left is native; the panel on the right is ratatui with a small hand-written fade, because ratatui has no effect system. Both produce the same cells at every frame.

<img src="docs/media/effects-80x24-truecolor-dark.gif" alt="A release-pipeline panel fading in, holding, and fading out in the dark theme" width="691">

[Screenshot](docs/media/effects-80x24-truecolor-dark-lunatui.png), [80x24 side-by-side recording](docs/media/effects-80x24-truecolor-dark-side-by-side.mp4), [200x60 side-by-side recording](docs/media/effects-200x60-truecolor-dark-side-by-side.mp4). The [recording guide](docs/recording-effects.md) reproduces both sizes, both themes and all three color profiles with the pinned renderer.

### Heatmap

A live capacity board for eight services across twelve availability zones. The selected cell updates the inspector, a hot shard turns red, and the event log follows its rebalance and recovery. Missing readings remain visible.

<img src="docs/media/heatmap.webp" alt="Heatmap capacity board with labeled services and zones, a selected-cell inspector, and a live rebalance event log" width="1028">

Screenshot: [docs/media/heatmap.png](docs/media/heatmap.png). Recorded with `scripts/record-heatmap.sh` at 120×36, 2x scale, 300 frames at 30 fps, dark truecolor, about 10 seconds. The script checks the incident and recovery states against the actual terminal output.

### Timeline

A release plan for twelve workstreams over a scrollable time axis. The view follows the now marker, zooms out to sixteen days with weekly ticks to check the release date, then returns. The selection moves from a span in progress to a blocked one and on to a milestone, and the inspector and event log follow it.

<img src="docs/media/timeline.webp" alt="Timeline release plan with labeled workstream lanes, colored spans with progress, milestones, a now marker, a selected-item inspector, and a plan event log" width="1028">

Screenshot: [docs/media/timeline.png](docs/media/timeline.png). Recorded with `scripts/record-timeline.sh` at 120×36, 2x scale, 300 frames at 30 fps, dark truecolor, about 10 seconds. The script checks the follow, overview and handoff states against the actual terminal output.

### Color picker

A theme editor for an accent color. Dragging in the square sets saturation and value, Tab moves to the hue bar and the arrow keys turn it, and Tab again reaches the hex entry, where typed digits fill in and Enter applies the color. The preview beside it, the buttons, gauges and link, repaints in the picked color as it changes.

<img src="docs/media/color-picker.webp" alt="Color picker: a saturation and value square, a hue bar and a hex entry beside a live preview of a button, gauges and a link in the picked color" width="1028">

Screenshot: [docs/media/color-picker.png](docs/media/color-picker.png). Recorded with `scripts/record-showcase.sh` (`CASE=color-picker`, 120×36, 2x scale, `FRAMES=250` at 30 fps, dark truecolor, about 8 seconds).

### Calendar

A team schedule: the month beside that day's agenda, colored release, review, on-call, and incident days, today held in a raised cell, and the selection walking from late October into November.

<img src="docs/media/calendar.webp" alt="Calendar widget: a team schedule in the dark theme" width="1028">

Screenshot: [docs/media/calendar.png](docs/media/calendar.png). Recorded with `scripts/record-showcase.sh` (`CASE=calendar`, 120×36 at 2x scale, `FRAMES=300`, dark, lossless animated WebP, about 12 seconds).

### BigText

A cutover board: a live clock, a countdown that reaches zero, and ticking metrics. The selection moves, and the error count turns red while it is hot.

<img src="docs/media/bigtext.webp" alt="BigText widget: a cutover board in the dark theme" width="1028">

Screenshot: [docs/media/bigtext.png](docs/media/bigtext.png). Recorded with `scripts/record-showcase.sh` (`CASE=bigtext`, 120×36 at 2x scale, `FRAMES=330`, dark, lossless animated WebP, about 11 seconds).

### Image

NASA's 1920×1920 Blue Marble Earth, displayed by the `Image` widget through Prismattyc's native image transport. The recording switches between Contain and Cover with real key input in a clean macOS VM. Credit: NASA, PIA18033.

<img src="docs/media/image-native.gif" alt="Image widget: NASA Blue Marble displayed in the Prismattyc native host, switching between Contain and Cover" width="768">

Screenshot: [docs/media/image-native.png](docs/media/image-native.png). Captured from the Prismattyc host framebuffer over VNC; it shows native-resolution widget output, not the Kitty fallback.

### Nested menu

An editor opens File, steps past a disabled Save item, and opens Recent. Selecting `metrics.rs` changes the active buffer; the edit is typed into the document and saved, updating the activity log and source-control status. Every panel, menu, code line, cursor and status row comes from real widgets.

<img src="docs/media/nested-menu.webp" alt="Nested Menu in a project editor: navigate File, skip disabled Save, open a Recent file, edit and save" width="1028">

Screenshot: [Recent submenu over the editor](docs/media/nested-menu.png), taken at 3.8 seconds. Recorded at 120×36 and 2× scale in the dark theme with `CASE=menu-editor FRAMES=300 FPS=30 LAST_FRAME_DURATION=1 MAX_BYTES=2000000 scripts/record-showcase.sh`, as a lossless animated WebP, about 11 seconds.

Widget-parity Lunatui and Ratatui recordings: truecolor dark at [80×24](docs/media/nested-menu-80x24-truecolor-dark-side-by-side.mp4) and [200×60](docs/media/nested-menu-200x60-truecolor-dark-side-by-side.mp4), ANSI16 light at [80×24](docs/media/nested-menu-80x24-ansi16-light-side-by-side.mp4) and [200×60](docs/media/nested-menu-200x60-ansi16-light-side-by-side.mp4). Screenshots: [truecolor dark](docs/media/nested-menu-80x24-truecolor-dark.png) and [ANSI16 light](docs/media/nested-menu-80x24-ansi16-light.png). Reproduce with `CASE=nested-menu WIDTH=80 HEIGHT=24 PROFILE=truecolor THEME=dark FRAMES=180 FPS=30 scripts/record-widget.sh`, changing the size, profile, and theme for each variant.

### Menu mnemonics

A notes editor with a menu bar whose underlined letters choose items. Alt+F opens File, R opens Recent and N opens `notes.md`. Alt+E opens Edit, where C is on both Copy and Cut, so each press moves between them, and P pastes a line into the note. A click on View in the bar opens it, and W turns on word wrap.

<img src="docs/media/menu-mnemonics.gif" alt="Menu mnemonics: underlined letters open File, Recent and Edit and choose items in a notes editor in the dark theme" width="1028">

Screenshot: [docs/media/menu-mnemonics.png](docs/media/menu-mnemonics.png). Recorded with `scripts/record-widget.sh` (`CASE=menu-mnemonics`, 120×36, `FRAMES=250` at 30 fps, truecolor, dark, about 8 seconds plus a 3-second hold, 60 KB).

### Popup and ScrollView

A release console. The build log is a `ScrollView` wider and taller than its pane, scrolled and panned with both scrollbars. A deploy `Popup` opens over a faded backdrop, the choice moves to Deploy, and the dialog is dragged aside. After the confirm, new log lines fill the last page and the services roll to the new build. An alerts `Popup` then opens above its status-bar chip with a scrolling `ScrollView` inside.

<img src="docs/media/popup-scrollview.webp" alt="Popup and ScrollView: a release console in the dark theme" width="1028">

Screenshot: [docs/media/popup-scrollview.png](docs/media/popup-scrollview.png). Recorded with `scripts/record-showcase.sh` (`CASE=popup-scrollview`, 120×36 at 2× scale, 240 frames at 30 fps, dark, lossless animated WebP, about 10 seconds).
