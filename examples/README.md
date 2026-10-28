# lunatui examples

Each example runs from the repository root with one command (PRD M13). The **v0.1.0 preview** is demonstrated by `hello_box`, `gallery`, `demo`, and `live_dashboard`; see [Getting started](../docs/getting-started.md).

| Example | Command | Shows | Last changed |
|---|---|---|---|
| `gallery` | `cargo run --example gallery` | Phase 4 widget gallery: Paragraph/List/Table plus Tabs, Gauge, Scrollbar, Spinner, `StatusBar`, `TextInput`, and `Overlay` modal (PRs 30–33). Piped stdout: `--snapshot` for a text frame (M13 capture in `captures/gallery.cast`). | PR 34 |
| `demo` | `cargo run --example demo --features app` | Hello-world on `lunatui::run()` (PR 23, `app` feature). Interactive `run()` works on Unix and Windows Terminal (PR 27). `--counter` adds clickable/focusable `[ - ]` / `[ + ]` buttons with `HitMap` + `FocusManager` (PR 24). `--motion` (with `--counter`) animates the value with a spring and accent tween (PR 25). Counter mode uses theme tokens; default bundled `prismattyc-dark`; press `t` to toggle prismattyc light/dark (PR 26). Counter UI is framed with `lunatui_widgets::Block` (PR 29); title row still shows `StatusDot` via `RenderCx` (PR 28). `--simd --snapshot` prints runtime SIMD dispatch level and differential harness probe (PR 47), and ASCII log width bench (PR 49). `--encode-bench --snapshot` times 256× `Encoder::encode_diff` on dashboard-like frames (PR 50). Piped stdout: `--snapshot` or release bench (`--width` / `--height`). | PR 50 |
| `image_showcase` | `cargo run --release --example image_showcase --features image-decode -- --width 120 --height 36 --frames 300 --fps 30` | Dark media library: `Image` thumbnails (focused, disabled while importing), a preview that switches between contain and cover, and tone bands, drawn with the `Image` cell fallback. `--snapshot` prints the first frame as text. | Image gallery |
| `bigtext` | `cargo run --example bigtext -- --snapshot` | Three themed readings (normal, focused, disabled) of large half-height text. `--snapshot` prints the frame as text. | bigtext |
| `calendar` | `cargo run --example calendar -- --snapshot` | Three themed months (normal, focused, disabled) for October, with styled event days. `--snapshot` prints the frame as text. | calendar |
| `sparkline` | `cargo run --example sparkline -- --snapshot` | Three themed sparklines (normal, focused, disabled) over a sliding request-rate series. `--snapshot` prints the frame as text. | sparkline |
| `spinner_presets` | `cargo run --example spinner_presets -- --snapshot` | A production deploy board: image, checks, and canary cards, a task list, an event log, and a rollout gauge. `--width`, `--height`, `--frames`, and `--fps` play the screen. `--snapshot` prints the first frame as text. | presets |
| `layout_prototype` | `cargo run --example layout_prototype` | The ADR 0002 closed-form split. A fixed 10 and a fixed 8 stay put when the row grows from 40 to 80, and the two fill panes take the extra cells at weights 1 and 2. Twenty `Fill(1)` panes at width 200 are 10 each, with no solver fallback. | DD-2 |
| `keys` | `cargo run --example keys` | Decoded key, mouse, paste and focus events from a captured byte stream (PR 20). A terminal shows that capture. Piped stdin is decoded instead when it is non-empty. | PR 20 |
| `live_dashboard` | `cargo run --release --example live_dashboard -- --bench --width 200 --height 60 --frames 240` | Dogfood dashboard with a simulated clock, counters, scrolling log and spinner. Interactive mode uses `lunatui_runtime::Scheduler`; headless `--bench` runs fixed frames without pacing and prints p50/p99/max timings at the same size and frame count, including diff, encoding and an in-memory writer. | dogfood item 1a |
| `gradient` | `cargo run --example gradient --features color-profiles` | A hue ramp in four profiles, each step a colored swatch: truecolor, xterm 256, ANSI 16, and black or white. The 16-color row keeps distinct hues. The feature stays off unless this command turns it on. | PR 30 |
| `caps` | `cargo run --example caps` | The probed `Caps` in a box: color, DEC modes 2026 and 2027, keyboard and graphics, the width fallback, and the terminal name (PR 12). On a terminal it runs the 200 ms probe and enables mode 2027 when the terminal reports it reset. Piped stdout uses the environment only. | PR 12 |
| `hello_box` | `cargo run --example hello_box -- --metrics` | A bordered box with text, including CJK, Hangul, an emoji, an accented letter, and a line of ZWJ emoji, VS16 and a flag cluster whose right border stays aligned because each line is measured with `lunatui_core::width` (PR 04–05). The frame uses `lunatui_widgets::Block` on a `lunatui_core::Grid` (PR 29). With `--encode` it emits the frame through `lunatui_term::Encoder` (PR 09). With `--session` it presents that frame through `lunatui_term::Session` in the alternate screen with synchronized output and restores on exit (PR 10, Unix). With `--oracle` it checks the vt100 oracle on the diff between the previous demo frame and this one (PR 11). With `--diff` it diffs two frames with `lunatui_core::diff_runs` and prints the changed runs (PR 08). With `--cells` it prints packed `lunatui_core::Cell` words for sample glyphs (PR 06). With `--metrics` it also shows what drawing the box cost (`write()` calls, bytes, allocations), measured with the bench harness counters. | PR 29 |
| `cell_dump` | `cargo run --example cell_dump` | Sample `Cell` values (blank, box corner, text and a wide lead) as 32-digit hex `u128` words, matching ADR 0001 layout (PR 06). | PR 06 |
| `cell_prototype` | `cargo run --release --example cell_prototype` | The evidence for ADR 0001 (DD-1). It packs dashboard frames into 16-byte prototype cells and compares diff times for the packed struct and rows stored as `u128` words. | DD-1 |

Captures (M13) live in `captures/`. A `.png` shows the final screen, and a `.cast` replays with `asciinema play`. `captures/hello_box.cast` is `cargo run -q --example hello_box`. `captures/hello_box_oracle.cast` is `cargo run -q --example hello_box -- --oracle`. `captures/caps.cast` is `cargo run -q --example caps` with `TERM=xterm-256color`, `COLORTERM=truecolor`, and `TERM_PROGRAM=Apple_Terminal` (not a tty, so the box shows the ambiguous-wide fallback). `captures/gradient.cast` is `cargo run -q --example gradient --features color-profiles`. `captures/layout_prototype.cast` is `cargo run -q --example layout_prototype`. `captures/keys.cast` is `cargo run -q --example keys`. `captures/live_dashboard.cast` is `cargo run -q --example live_dashboard -- --width 80 --height 24 --frames 1` in a pty; `captures/live_dashboard.png` shows the rendered frame. Paired headless bench: `cargo run --release --example live_dashboard -- --bench --width 200 --height 60 --frames 240`.

`captures/demo.cast` is `cargo run -q --example demo --features app -- --counter --snapshot --width 80 --height 24`. `captures/demo.png` is a raster of that snapshot (Menlo on surface.0). `captures/demo_simd.cast` is `cargo run -q --example demo --features app -- --simd --snapshot --width 80 --height 24`. `captures/demo_encode.cast` is `cargo run -q --release --example demo --features app -- --encode-bench --snapshot --width 200 --height 60`. `captures/demo_grid_sink.cast` is `cargo run -q --release --example demo --features app -- --grid-sink --snapshot --width 200 --height 60`. Bench summary: `cargo run -q --release --example demo --features app -- --width 80 --height 24`.

`captures/gallery.cast` is `cargo run -q --example gallery -- --snapshot` (one rendered frame with overlay modal).

`captures/spinner-presets.gif` is `CASE=deploy WIDTH=120 HEIGHT=36 FRAMES=80 FPS=10 PROFILE=truecolor THEME=dark scripts/record-widget.sh`. The still from that clip is `captures/spinner-presets.png`.

![Capture of the hello box example](captures/hello_box.png)

![Capture of the cell dump example](captures/cell_dump.png)

![Capture of the cell prototype example](captures/cell_prototype.png)

![Capture of the live dashboard example](captures/live_dashboard.png)

![Capture of the demo example](captures/demo.png)

![Spinner presets](captures/spinner-presets.gif)

Examples live in this directory and are registered as `[[example]]` targets of the `lunatui` facade crate (`lunatui/Cargo.toml`).

Benchmarks are separate: `cargo xtask bench` prints allocation and write metrics and runs the criterion and gungraun benchmarks in `benches/`.
