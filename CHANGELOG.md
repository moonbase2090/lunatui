# Changelog

All notable changes to lunatui are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
Every PR adds its entry under **Unreleased**.

## [Unreleased]

### Added

- Named controls let agents move or reset a `Popup`, dismiss a `Popover` or toast, and scroll, mark read or dismiss entries in `NotificationCenter`.
- Theme files take six more tables, each optional: `[shape]` (border weight, radius, field and button caps), `[focus]` (how a focused control is marked, its token and glow), `[density]` (row and gutter spacing), `[elevation]`, `[controls]` (button, selection and other control styles) and `[motion]`, plus a top-level `contrast`. `Block`, `List`, `Field`, `Form` and `Button` read them from the prepared theme with no per-frame work; an explicit setting on a widget still wins. `shape.glyphs = "ascii"` swaps every new glyph for an ASCII one, and an app can pick that for the terminal with `Glyphs::for_term` (ASCII for `linux`, `dumb` and the `vt` terminals). A misspelled table or key is refused with the choices. `[elevation]`, `shape.card`, `focus.visible` and the switch, tabs and status styles are parsed and kept for later widgets but draw nothing yet. See `docs/theme-format.md`.
- A bundled `classic` theme is today's look. Theme files without the new tables, and all 29 other bundled themes, draw exactly as before; golden snapshots in truecolor, 256 and 16 colors pin it.
- The `theme_looks` example in `lunatui-field` draws one screen under any bundled theme or theme file, with four sample files.
- `Chart` in Auto mode uses native Lumen vectors when the terminal advertises drawing support. Axes and legends stay as terminal text, with the existing raster and cell renderers available as fallbacks.
- An agent can use every dialog the way a person does. `Dialog`, `AlertDialog` and the design-system `Dialog` take `controls(ItemControls)` and, while open, register the panel as the new `AccessibilityRole::Dialog` (`dialog`, named by the title, its value the kind, taking `focus` and `dismiss`), a prompt's field as a `TextInput` and each button as a `Button`. `DialogState::act` applies the agent's request to one `DialogControl` as the gestures do: `focus` moves focus as Tab does, `activate` on a button answers it as a click does, `dismiss` cancels as Escape does, and `set_value` on the field returns the text for the app to store. A destructive confirm button is marked destructive, so the agent holds an `activate` on it until the application confirms it, and only a confirmed outcome should perform the action. Nothing drawn changes.
- Charts can use Kitty graphics through Unicode placeholders in supported tmux and pmux panes, or use Sixel and iTerm2 inline images where supported. `Auto` uses cells when neither native Lumen vectors nor raster graphics are available for the chart. The `pixel_chart` example accepts `auto`, `kitty`, `sixel` and `iterm2`, and the README shows recordings of each protocol.
- `Caps::protocols.raster` reports Sixel, iTerm2 inline images and confirmed Kitty placeholder support through the new `lunatui_term::RasterCapabilities` type. `ChartCapabilities::raster_mode` returns the terminal's chart raster mode.

### Changed

- `RenderCx::chart_render_state` uses `terminal_raster` as the name of its raster argument.
- `ChartRenderMode::Sixel` documents its fallback: when the terminal reports no Sixel support but does report iTerm2 inline images, the chart raster uses iTerm2 inline images. A test now covers Kitty placeholder cells for image IDs of 2^24 and above, whose top byte travels in a third diacritic.

## [0.1.51] - 2026-12-11

### Added

- New crate `lunatui-motion`: motion on one frame clock. `FrameClock` keeps a fixed 60 fps grid against real elapsed time, so a late frame skips grid slots instead of drifting. `Value` and `Keyed` glide numbers, bar widths and row positions to each new target; a retarget mid-flight keeps both position and speed continuous. `Stagger` schedules items that enter one after another, `BorderDraw` and `Effect::outline` draw a box border in, `Ramp` blends up to eight colors in `OKLab` or `OKLCH` and flows with `cycle`, `Series` scrolls a chart through new samples in sub-sample steps, `Wipe`, `wipe_between` and `crossfade` change screens, and `Grouped` prints count-ups. `Ease` gains thirteen curves (quad, quart, quint, expo, sine, circ, back, elastic, bounce, smoothstep, smootherstep, emphasized). Reduced motion (`LUNATUI_REDUCED_MOTION`) snaps every timing to its end. The new `motion` example tours it; the crate README shows a recording.
- The run loop puts animation frames on that 60 fps grid. Before, each deadline was the previous frame plus 16 ms, about 62.5 fps, so an animation sampled on a 60 fps clock repeated a frame every 25 or so.
- `lunatui-look` (workspace crate, not published) holds the dashboard painters that share one colour ramp: `GradientBar` for parts that each run a gradient, `Spark` for a one-row braille sparkline that can slide between samples, `Area` for a multi-row area chart with a gradient fill, and `fade_rect` and `wipe` helpers for staggered reveals. The painters take the `Ramp` from `lunatui-motion`, and `cycle(&ramp, t, phase)` gives its colour as a `Color`.
- The `ram` app opens with a staggered reveal, glides its numbers and bars, reorders rows where their values cross, drifts a colour ramp through the usage bar and trends, slides its charts between samples, samples memory on a background thread and logs growth, shrink, start and quit events per app. It exits with a message on systems other than macOS and Linux.
- The `ram` table has a rule under its header and the stat strip has dividers between its four values. A change under 0.05 GB reads `0.0 GB` in the trend text instead of `-0.0 GB`.
- `braille_trend(values, cells, bounds)` (feature `sparkline`) returns a history as one line of Braille dots, two samples to a cell, for a table cell or a label, such as the history column of a process table. See `docs/elements/sparkline.md`.
- `StackedBar` (feature `stacked-bar`, on by default and part of `all-widgets`) draws a bar split into parts of any color, each as wide as its share of the whole, with edges that land to an eighth of a cell and a dotted tail for the rest. Inside a `NamedControl` with `AccessibilityRole::Meter` an agent reads the covered percent. See `docs/elements/stacked-bar.md`.
- An agent can do everything to a `Table` that a person can, through `TableControls`. A row takes `toggle`, which extends the range as Shift with a click does; the viewport takes `toggle`, which selects every row or drops the range to the cursor, and reports the cursor row as its range, the selected span in its value and whether every row is selected as its checked state; a header is the new `AccessibilityRole::ColumnHeader` (`column_header`, was `button`) that takes `activate` to sort and `set_value` to set the column width, and reports the width and the sort direction. `TableState::act`, `act_header` and `act_viewport` apply them, and `all_selected` is new.
- `GraphType::Step` and `GraphType::StepArea` draw a step chart: each value held level until the next point, as an outline or filled down to the axis (eighth blocks in cell mode, a rectangle per step in pixel mode). `GraphType` stays `non_exhaustive`, and the chart's text for an agent names the kinds `step` and `step_area`. See `docs/elements/chart.md`.
- The README shows an agent reading and driving charts: a recording of the new `chart_agent` example, in which an agent reads a chart, a sparkline and a heatmap from a snapshot, selects heatmap cells and switches the chart to Braille. `scripts/record-chart-agent.py` records it and checks all 300 frames against the agent snapshot and the decoded GIF's pixels.
- A `NamedControl` around a chart now carries the chart's render-mode state, so an agent can read and switch the mode without the application registering a second control. `Sparkline`, `Chart`, `BarChart`, `PieChart`, `PixelPieChart`, `Canvas` and `Heatmap` implement the new `Widget::render_chart_state` hook, which draws through `render_chart` and returns the requested, effective and supported modes; a `NamedControl` registers them with the chart's data, and a named chart or heatmap lists `set_chart_render_mode` among its actions. `Widget::render_chart_state` returns `None` for any other widget, so other named controls are unchanged. Nothing drawn changes.
- An agent can read every chart and pick a heatmap cell. Inside a `NamedControl`, `Sparkline`, `Chart`, `BarChart`, `PieChart` and `PixelPieChart` report the `AccessibilityRole::Chart` (`chart`) role and their data as the control's value, in the same control as the chart's render-mode state: one `key: value` line per fact, such as `values: 0, 4, -, 8` and `scale: 0..8` for a sparkline, each dataset's points and both axes for a chart, each bar by group for a bar chart, and each slice with its percent for a pie. A sparkline's range is its scale, ending at the latest sample. `Heatmap` reports the new `AccessibilityRole::Heatmap` (`heatmap`), which takes `focus` and `set_value`: its value names the selected cell as `row,column`, its reading, the scale and every row. `Heatmap::select`, `Heatmap::step` (keys, with `input`) and `Heatmap::act` (`SetValue` as `row,column`) move the selection by one path, so keys, a click through `cell_at` and an agent select the same cell. Nothing drawn changes.
- An agent can do everything to a `Menu` that a person can. `Menu::menu_control(id, name)` registers the menu with the new `AccessibilityRole::Menu` (`menu`), whose checked state says whether it is open and whose value is the open path, and which takes the new `Action::Dismiss` (`dismiss`) to close it as Escape does. `MenuState::dismiss_with` applies it and `MenuState::open_path` gives the path. Nothing changes for a menu that does not call `menu_control`, and nothing drawn changes.
- An agent can do everything to a `SplitTree` that a person can. `SplitTree::controls(&layout, SplitControls::new(panes, dividers), name, cx)` registers each pane shown as a control with the new `AccessibilityRole::Pane` (`pane`), whose checked state says whether it is zoomed, whose area is its size, and which takes `toggle` to zoom it or leave zoom and the new `close` to remove it, and with `split-keys` each divider as `AccessibilityRole::Splitter` (`splitter`), whose range is the first pane's share in thousandths and which takes the new `resize`. `Action::Resize(cells)` (`ActionKind::Resize`) and `Action::Close` (`ActionKind::Close`) are new, and a change guard sees them as `Resize` and the new `ChangeReason::Remove`. `SplitTree::act_pane` and `SplitTree::act_divider` apply them as the keys and a drag do. A split that does not call `controls` is unchanged, and nothing drawn changes.
- An agent can do everything to a `Tree` that a person can. `Tree::controls(ItemControls::new(first))` registers each drawn row, a branch row reporting whether it is open and taking `toggle`, and `Tree::scroll_control(id, name)` registers the tree as a control with the new `AccessibilityRole::Tree` (`tree`), which takes `scroll` to reach rows scrolled out of view and `toggle` to open every branch or close them all. `TreeState::act_tree(&action, height)` applies those two, and `TreeState::all_open` reports the whole-tree state. `TreeState::act` also takes `toggle` on a branch. Nothing changes for a tree that uses neither builder, and nothing drawn changes.
- An agent can do everything to a `List` that a person can. `List::scroll_control(id, name)` registers the list as a control with the new `AccessibilityRole::List` (`list`), which takes `Focus` and `Scroll` and reports its `ScrollPosition`, so an agent reaches rows scrolled out of view. `List::chosen(rows)` reports each row's chosen state in the snapshot and gives the row a `Toggle` action, and `ListState::act(row, &action)` applies `Select`, `Focus`, `Activate` and `Toggle` with the state a person's keys would leave. Nothing changes for a list that uses neither builder, and nothing drawn changes.
- An agent can read a `LineGauge`, a `ProgressBar` and a `BigText`. Inside a `NamedControl`, `LineGauge` and `ProgressBar` report their fill as a whole percent in the control's `range` (role `Meter`; a bar with a label is named by it, an indeterminate bar has no reading), and `BigText` reports the text it draws as the control's `value` (role `Text`). `Widget::control_range` is the new hook, with `None` as its default. A `LineGauge` and a `ProgressBar` report the same percent for the same ratio. The three element pages list the human sight and the agent read side by side.
- The site has an Elements page, `site/elements.html`, that lists every page in `docs/elements` with its crate, feature and agent actions, and a name filter. It is generated by `scripts/build-site-elements.py`, so a new element page shows up on the site without editing `site/index.html`. `scripts/check-element-docs.py` fails when the generated page is out of date. The Widgets band now links to it.
- `Tabs`, `Accordion` and `Block` draw in Graphite mode, on by default. When the frame is in Graphite mode and the sink takes pixels, a tab strip is a rounded track with the selected tab raised, an accordion header is a drawn chevron, proportional title and rounded badge, and a block with four borders is a hairline rounded outline under its text with the title cut into the line. Cell output is unchanged, and layout, hit map and named controls are the same in both modes. `Accordion::controls` registers each header as a `Disclosure` control whose `checked` says whether it is open, `Block::control` registers a `Text` control whose name and value are the title, and `TabMove::from_action` turns an agent's `Action::Move` into the move a drag would make. `Block` has an element page.
- An agent can scroll and read state it could not before. `Action::Scroll(rows)` (`ActionKind::Scroll`, `scroll` in a snapshot) moves a scrollable control's view, and `ScrollPosition` implements `Act` so a request can drive it, stopping at either end. Four roles are new: `Text`, `Meter`, `Log` and `Table`; `Log` and `Table` take `Scroll`. `Action::Move(places)` (`ActionKind::Move`, `move`) asks a `Tab` to take another position and reaches a change guard as `Reorder`. `ControlMetadata::range` and `ControlMetadata::scroll` add a bounded reading (`ControlRange`) and a view position (`ScrollPosition`) to the agent snapshot as `range` and `scroll` and to a `Subscription`; the accessibility export still writes neither. `AgentControl` and `ControlValue` carry the two new fields.
- Breaking: `AgentControl` (`lunatui-runtime`) is now `#[non_exhaustive]`, so a new field such as `range` and `scroll` is no longer a breaking change. Outside its crate, a struct literal for it no longer compiles and a pattern that names its fields needs a trailing `..`. The application never builds one: read the controls an `Agent` returns by field.
- Graphite mode for `LineGauge`, `ProgressBar` and `BigText`. With a sink that takes pixels, `LineGauge` draws a rounded line whose fill ends at the exact ratio, `ProgressBar` draws a rounded track with continuous segments, a moving indeterminate block and proportional label and percentage text, and `BigText` draws large smooth type that fills the bitmap's rows and shrinks to fit. Each has `pixels(false)` to keep cells. Cell output is unchanged. The new `graphite_gauges` example writes real-output frames.
- Table, DataTable, LogView and Monthly now render proportional text in Graphite mode. Named controls expose table sorting and scrolling, log filtering and follow mode, and the selected calendar date.
- Graphite mode renders editable form fields, radio buttons and switches with proportional labels. Radio groups can register each option by name for focus, selection and state queries.
- `cargo xtask check` now warns about element documentation issues, including missing widget pages and stale source or test references.

- Three dashboard apps ship in the workspace: `tokens`, which follows a session log and shows the context window, token breakdown, per-turn steps and recent events, with live trends per category; `ram`, a memory dashboard of apps by memory with usage bars, sparklines, a short history chart and per-app events; and `disk`, which scans the home directory in the background and ranks folders and files by allocated space. `ram` runs on macOS and Linux and exits with a message elsewhere. `disk --cell` skips the graphics probe, and `ram --no-machine` leaves the machine class out of the header. The tokens, ram and disk dashboards animate their entry, totals and live charts, and show reduced motion when `LUNATUI_REDUCED_MOTION` is set. Their charts can be drawn as vector graphics on a terminal that supports them.

### Changed

- `lunatui-fonts` stores its bundled font files compressed and decompresses each one the first time it is used, so a binary that draws Graphite text carries about 2.7 MB of font data instead of about 5 MB. The decompressed bytes are the original font files. `Family::data` and `Family::compact` are no longer `const fn`, because the first call decompresses. The compressed storage also keeps byte sequences inside the font files out of shipped binaries, which the release text check reads as disallowed text.

- The tokens, ram and disk dashboards have consistent spacing. Content keeps a two-column margin from the terminal edges, side-by-side panels have a one-column gap, labels and chart axes keep a gutter from neighbouring figures, and panels get a blank row of breathing room on taller terminals. On wide terminals the spare width goes to the bars and meters instead of leaving gaps. The data, colours and motion of each dashboard are unchanged.

- The animation primitives (`Clock`, `Ease`, `Spring`, `Tween`, `Transition`, `DampedSpring`, `FramePacer`, `MotionPolicy` and the duration constants) and the cell effects (`lunatui_runtime::effect`) moved into `lunatui-motion`. `lunatui-runtime` re-exports them under their old paths and as `lunatui_runtime::motion`, and its `motion` and `effects` features are now on by default, so existing code builds unchanged.

- The dead-link check no longer fetches the generated links from the site's element list to `docs/elements/*.md` on `main`. Those pages are the files in the same change, so a PR that adds an element page failed the check until it merged.

## [0.1.50] - 2026-12-11

### Added

- New crate `lunatui-motion`: motion on one frame clock. `FrameClock` keeps a fixed 60 fps grid against real elapsed time, so a late frame skips grid slots instead of drifting. `Value` and `Keyed` glide numbers, bar widths and row positions to each new target; a retarget mid-flight keeps both position and speed continuous. `Stagger` schedules items that enter one after another, `BorderDraw` and `Effect::outline` draw a box border in, `Ramp` blends up to eight colors in `OKLab` or `OKLCH` and flows with `cycle`, `Series` scrolls a chart through new samples in sub-sample steps, `Wipe`, `wipe_between` and `crossfade` change screens, and `Grouped` prints count-ups. `Ease` gains thirteen curves (quad, quart, quint, expo, sine, circ, back, elastic, bounce, smoothstep, smootherstep, emphasized). Reduced motion (`LUNATUI_REDUCED_MOTION`) snaps every timing to its end. The new `motion` example tours it; the crate README shows a recording.
- The run loop puts animation frames on that 60 fps grid. Before, each deadline was the previous frame plus 16 ms, about 62.5 fps, so an animation sampled on a 60 fps clock repeated a frame every 25 or so.
- `lunatui-look` (workspace crate, not published) holds the dashboard painters that share one colour ramp: `GradientBar` for parts that each run a gradient, `Spark` for a one-row braille sparkline that can slide between samples, `Area` for a multi-row area chart with a gradient fill, and `fade_rect` and `wipe` helpers for staggered reveals. The painters take the `Ramp` from `lunatui-motion`, and `cycle(&ramp, t, phase)` gives its colour as a `Color`.
- The `ram` app opens with a staggered reveal, glides its numbers and bars, reorders rows where their values cross, drifts a colour ramp through the usage bar and trends, slides its charts between samples, samples memory on a background thread and logs growth, shrink, start and quit events per app. It exits with a message on systems other than macOS and Linux.
- The `ram` table has a rule under its header and the stat strip has dividers between its four values. A change under 0.05 GB reads `0.0 GB` in the trend text instead of `-0.0 GB`.
- `braille_trend(values, cells, bounds)` (feature `sparkline`) returns a history as one line of Braille dots, two samples to a cell, for a table cell or a label, such as the history column of a process table. See `docs/elements/sparkline.md`.
- `StackedBar` (feature `stacked-bar`, on by default and part of `all-widgets`) draws a bar split into parts of any color, each as wide as its share of the whole, with edges that land to an eighth of a cell and a dotted tail for the rest. Inside a `NamedControl` with `AccessibilityRole::Meter` an agent reads the covered percent. See `docs/elements/stacked-bar.md`.
- An agent can do everything to a `Table` that a person can, through `TableControls`. A row takes `toggle`, which extends the range as Shift with a click does; the viewport takes `toggle`, which selects every row or drops the range to the cursor, and reports the cursor row as its range, the selected span in its value and whether every row is selected as its checked state; a header is the new `AccessibilityRole::ColumnHeader` (`column_header`, was `button`) that takes `activate` to sort and `set_value` to set the column width, and reports the width and the sort direction. `TableState::act`, `act_header` and `act_viewport` apply them, and `all_selected` is new.
- `GraphType::Step` and `GraphType::StepArea` draw a step chart: each value held level until the next point, as an outline or filled down to the axis (eighth blocks in cell mode, a rectangle per step in pixel mode). `GraphType` stays `non_exhaustive`, and the chart's text for an agent names the kinds `step` and `step_area`. See `docs/elements/chart.md`.
- The README shows an agent reading and driving charts: a recording of the new `chart_agent` example, in which an agent reads a chart, a sparkline and a heatmap from a snapshot, selects heatmap cells and switches the chart to Braille. `scripts/record-chart-agent.py` records it and checks all 300 frames against the agent snapshot and the decoded GIF's pixels.
- A `NamedControl` around a chart now carries the chart's render-mode state, so an agent can read and switch the mode without the application registering a second control. `Sparkline`, `Chart`, `BarChart`, `PieChart`, `PixelPieChart`, `Canvas` and `Heatmap` implement the new `Widget::render_chart_state` hook, which draws through `render_chart` and returns the requested, effective and supported modes; a `NamedControl` registers them with the chart's data, and a named chart or heatmap lists `set_chart_render_mode` among its actions. `Widget::render_chart_state` returns `None` for any other widget, so other named controls are unchanged. Nothing drawn changes.
- An agent can read every chart and pick a heatmap cell. Inside a `NamedControl`, `Sparkline`, `Chart`, `BarChart`, `PieChart` and `PixelPieChart` report the `AccessibilityRole::Chart` (`chart`) role and their data as the control's value, in the same control as the chart's render-mode state: one `key: value` line per fact, such as `values: 0, 4, -, 8` and `scale: 0..8` for a sparkline, each dataset's points and both axes for a chart, each bar by group for a bar chart, and each slice with its percent for a pie. A sparkline's range is its scale, ending at the latest sample. `Heatmap` reports the new `AccessibilityRole::Heatmap` (`heatmap`), which takes `focus` and `set_value`: its value names the selected cell as `row,column`, its reading, the scale and every row. `Heatmap::select`, `Heatmap::step` (keys, with `input`) and `Heatmap::act` (`SetValue` as `row,column`) move the selection by one path, so keys, a click through `cell_at` and an agent select the same cell. Nothing drawn changes.
- An agent can do everything to a `Menu` that a person can. `Menu::menu_control(id, name)` registers the menu with the new `AccessibilityRole::Menu` (`menu`), whose checked state says whether it is open and whose value is the open path, and which takes the new `Action::Dismiss` (`dismiss`) to close it as Escape does. `MenuState::dismiss_with` applies it and `MenuState::open_path` gives the path. Nothing changes for a menu that does not call `menu_control`, and nothing drawn changes.
- An agent can do everything to a `SplitTree` that a person can. `SplitTree::controls(&layout, SplitControls::new(panes, dividers), name, cx)` registers each pane shown as a control with the new `AccessibilityRole::Pane` (`pane`), whose checked state says whether it is zoomed, whose area is its size, and which takes `toggle` to zoom it or leave zoom and the new `close` to remove it, and with `split-keys` each divider as `AccessibilityRole::Splitter` (`splitter`), whose range is the first pane's share in thousandths and which takes the new `resize`. `Action::Resize(cells)` (`ActionKind::Resize`) and `Action::Close` (`ActionKind::Close`) are new, and a change guard sees them as `Resize` and the new `ChangeReason::Remove`. `SplitTree::act_pane` and `SplitTree::act_divider` apply them as the keys and a drag do. A split that does not call `controls` is unchanged, and nothing drawn changes.
- An agent can do everything to a `Tree` that a person can. `Tree::controls(ItemControls::new(first))` registers each drawn row, a branch row reporting whether it is open and taking `toggle`, and `Tree::scroll_control(id, name)` registers the tree as a control with the new `AccessibilityRole::Tree` (`tree`), which takes `scroll` to reach rows scrolled out of view and `toggle` to open every branch or close them all. `TreeState::act_tree(&action, height)` applies those two, and `TreeState::all_open` reports the whole-tree state. `TreeState::act` also takes `toggle` on a branch. Nothing changes for a tree that uses neither builder, and nothing drawn changes.
- An agent can do everything to a `List` that a person can. `List::scroll_control(id, name)` registers the list as a control with the new `AccessibilityRole::List` (`list`), which takes `Focus` and `Scroll` and reports its `ScrollPosition`, so an agent reaches rows scrolled out of view. `List::chosen(rows)` reports each row's chosen state in the snapshot and gives the row a `Toggle` action, and `ListState::act(row, &action)` applies `Select`, `Focus`, `Activate` and `Toggle` with the state a person's keys would leave. Nothing changes for a list that uses neither builder, and nothing drawn changes.
- An agent can read a `LineGauge`, a `ProgressBar` and a `BigText`. Inside a `NamedControl`, `LineGauge` and `ProgressBar` report their fill as a whole percent in the control's `range` (role `Meter`; a bar with a label is named by it, an indeterminate bar has no reading), and `BigText` reports the text it draws as the control's `value` (role `Text`). `Widget::control_range` is the new hook, with `None` as its default. A `LineGauge` and a `ProgressBar` report the same percent for the same ratio. The three element pages list the human sight and the agent read side by side.
- The site has an Elements page, `site/elements.html`, that lists every page in `docs/elements` with its crate, feature and agent actions, and a name filter. It is generated by `scripts/build-site-elements.py`, so a new element page shows up on the site without editing `site/index.html`. `scripts/check-element-docs.py` fails when the generated page is out of date. The Widgets band now links to it.
- `Tabs`, `Accordion` and `Block` draw in Graphite mode, on by default. When the frame is in Graphite mode and the sink takes pixels, a tab strip is a rounded track with the selected tab raised, an accordion header is a drawn chevron, proportional title and rounded badge, and a block with four borders is a hairline rounded outline under its text with the title cut into the line. Cell output is unchanged, and layout, hit map and named controls are the same in both modes. `Accordion::controls` registers each header as a `Disclosure` control whose `checked` says whether it is open, `Block::control` registers a `Text` control whose name and value are the title, and `TabMove::from_action` turns an agent's `Action::Move` into the move a drag would make. `Block` has an element page.
- An agent can scroll and read state it could not before. `Action::Scroll(rows)` (`ActionKind::Scroll`, `scroll` in a snapshot) moves a scrollable control's view, and `ScrollPosition` implements `Act` so a request can drive it, stopping at either end. Four roles are new: `Text`, `Meter`, `Log` and `Table`; `Log` and `Table` take `Scroll`. `Action::Move(places)` (`ActionKind::Move`, `move`) asks a `Tab` to take another position and reaches a change guard as `Reorder`. `ControlMetadata::range` and `ControlMetadata::scroll` add a bounded reading (`ControlRange`) and a view position (`ScrollPosition`) to the agent snapshot as `range` and `scroll` and to a `Subscription`; the accessibility export still writes neither. `AgentControl` and `ControlValue` carry the two new fields.
- Breaking: `AgentControl` (`lunatui-runtime`) is now `#[non_exhaustive]`, so a new field such as `range` and `scroll` is no longer a breaking change. Outside its crate, a struct literal for it no longer compiles and a pattern that names its fields needs a trailing `..`. The application never builds one: read the controls an `Agent` returns by field.
- Graphite mode for `LineGauge`, `ProgressBar` and `BigText`. With a sink that takes pixels, `LineGauge` draws a rounded line whose fill ends at the exact ratio, `ProgressBar` draws a rounded track with continuous segments, a moving indeterminate block and proportional label and percentage text, and `BigText` draws large smooth type that fills the bitmap's rows and shrinks to fit. Each has `pixels(false)` to keep cells. Cell output is unchanged. The new `graphite_gauges` example writes real-output frames.
- Table, DataTable, LogView and Monthly now render proportional text in Graphite mode. Named controls expose table sorting and scrolling, log filtering and follow mode, and the selected calendar date.
- Graphite mode renders editable form fields, radio buttons and switches with proportional labels. Radio groups can register each option by name for focus, selection and state queries.
- `cargo xtask check` now warns about element documentation issues, including missing widget pages and stale source or test references.

- Three dashboard apps ship in the workspace: `tokens`, which follows a session log and shows the context window, token breakdown, per-turn steps and recent events, with live trends per category; `ram`, a memory dashboard of apps by memory with usage bars, sparklines, a short history chart and per-app events; and `disk`, which scans the home directory in the background and ranks folders and files by allocated space. `ram` runs on macOS and Linux and exits with a message elsewhere. `disk --cell` skips the graphics probe, and `ram --no-machine` leaves the machine class out of the header. The tokens, ram and disk dashboards animate their entry, totals and live charts, and show reduced motion when `LUNATUI_REDUCED_MOTION` is set. Their charts can be drawn as vector graphics on a terminal that supports them.

### Changed

- The tokens, ram and disk dashboards have consistent spacing. Content keeps a two-column margin from the terminal edges, side-by-side panels have a one-column gap, labels and chart axes keep a gutter from neighbouring figures, and panels get a blank row of breathing room on taller terminals. On wide terminals the spare width goes to the bars and meters instead of leaving gaps. The data, colours and motion of each dashboard are unchanged.

- The animation primitives (`Clock`, `Ease`, `Spring`, `Tween`, `Transition`, `DampedSpring`, `FramePacer`, `MotionPolicy` and the duration constants) and the cell effects (`lunatui_runtime::effect`) moved into `lunatui-motion`. `lunatui-runtime` re-exports them under their old paths and as `lunatui_runtime::motion`, and its `motion` and `effects` features are now on by default, so existing code builds unchanged.

- The dead-link check no longer fetches the generated links from the site's element list to `docs/elements/*.md` on `main`. Those pages are the files in the same change, so a PR that adds an element page failed the check until it merged.

## [0.1.49] - 2026-11-30

### Added

- README gallery recordings for `Paragraph` and `LineGauge`, with two new `widget_preview` cases (`paragraph`, `line-gauge`).
- Element pages in `docs/elements` for `Spinner`, `ProgressBar`, `StatusDot`, and `Badge` with `Kbd`.
- Element pages in `docs/elements` for `Paragraph` with `TextView`, `Image`, `BigText` and `MarkdownView`.
- Element pages in `docs/elements` for `Toast` with `ToastStack`, `NotificationCenter` with `NotificationLog`, and `StatusBar`.
- Element pages in `docs/elements` for `Gauge`, `LineGauge`, `Sparkline`, `Heatmap` and `Timeline`.
- Element pages in `docs/elements` for `Chart`, `BarChart`, `PieChart` with `PixelPieChart`, and `Canvas`.
- Element pages in `docs/elements` for `NodeGraph` and `MermaidView`.
- Element pages in `docs/elements` for `CodeView`, `DiffView`, `LogView`, `HexViewer` and `PseudoTerminal`.
- Element pages in `docs/elements` for `LayoutDebug`, `Lightcycle` and `WidgetList`.
- `scripts/check-element-docs.py` now fails when a public widget of `lunatui-widgets` has no element page.
- `docs/conventions.md` section 5 now requires an element page for every public widget and an update to it when the widget's behavior changes.

## [0.1.48] - 2026-11-29

### Added

- Element pages in `docs/elements` for the dialogs and floating panels (`Dialog`, `AlertDialog`, `Popup`, `Popover`, `Tooltip`, `Overlay`) and the navigation and scrolling widgets (`Accordion`, `Menu`, `ScrollView`, `Scrollbar`, `SplitTree`, `Tree`).
- Element pages in `docs/elements` for `Breadcrumbs`, `List`, `Table` and `DataTable`, with `DataTable` marked as the canonical table for applications.

### Changed

- Graphite text (the `graphite-text` feature) now reads the bundled fonts with `skrifa` and draws glyphs with `ab_glyph_rasterizer`, replacing `fontdue` and the unmaintained `ttf-parser` it pulled in (RUSTSEC-2026-0192). `cargo deny` no longer ignores that advisory. Line metrics, glyph choice and text widths are unchanged; glyph edges on curves can differ by a few coverage levels. `BundledText::load` now takes under a millisecond.

## [0.1.47] - 2026-11-29

### Added

- An element documentation standard in `docs/elements`, with page templates, a checker (`scripts/check-element-docs.py`) and pilot pages for `Button` (both crates), `TextInput` and `Tabs`.
- Element pages in `docs/elements` for `NumberInput`, `Slider`, `SearchBox`, `Select` and `ComboBox`.
- Element pages in `docs/elements` for `Checkbox`, `Switch`, `Radio`, `RadioGroup` and `Toggle`.
- Element pages in `docs/elements` for `TagInput`, `DatePicker` and the monthly calendar.
- Element pages in `docs/elements` for `Field` and `Form`.
- An element page in `docs/elements` for `TextArea`.
- Element pages in `docs/elements` for `ColorPicker` and `FilePicker`.
- Element pages in `docs/elements` for `CommandPalette` and `KeyHintBar`.

### Changed

- The website gallery describes each recording in words and keeps the activity monitor readable on narrow screens.

### Fixed

- A `Switch` from `lunatui-choice` now reports whether it is on to agents, so an agent's snapshot shows its state.
- The `ColorPickerState::pointer` documentation now says what the code does when a drag leaves the square or the hue bar.

## [0.1.46] - 2026-11-28

### Added

- The `Image` widget can display decoded images through the Prismattyc native presenter. If the native session is unavailable or fails, the runtime uses the terminal’s existing image fallback.

## [0.1.45] - 2026-11-27

### Added

- `DatePicker::act` lets an agent select a date with `Action::SetValue` text as `YYYY-MM-DD`, answering `Outcome::Changed`, `Outcome::Handled` when it was already selected, and `Outcome::Ignored` for text that is not a real date, a date outside the bounds, a disabled picker and any other action.

### Fixed

- The terminal capability probe stops reading once the terminal has answered device attributes, a pixel graphics protocol (kitty, iTerm2 or sixel) and its cell size. Before, only a kitty terminal that also reported its background color ended the probe early, and other pixel terminals waited out the probe budget.

## [0.1.44] - 2026-11-26

### Added

- `RadioGroup::act` lets an agent choose an option with `Action::Select`, answering `Outcome::Changed`, `Outcome::Handled` when it was already chosen, and `Outcome::Ignored` for a disabled or missing option and for any other action.
- `Select::act` lets an agent choose an option by its exact label with `Action::SetValue` for the app's choice, answering `Outcome::Changed`, `Outcome::Handled` when it was already chosen, and `Outcome::Ignored` for a label that names no option and for any other action. Opening the list stays with the app's layer.
- `TableState::act` lets an agent put the table's cursor on a row with `Action::Select` or `Action::Activate`, and `TableState::act_header` sorts by a column header with `Action::Activate`, reversing the order when the column is already sorted. A row or column that does not exist, and any other action, give `Outcome::Ignored`.
- An agent can act on more widgets. `Slider::act` and `NumberInput::act` set a value from `Action::SetValue` (clamped, and snapped to the step or rounded to the decimals), `Accordion::act` opens or closes a section on `Action::Toggle`, `TreeState::act` selects a node or opens a branch on `Action::Select` and `Action::Activate`, `TagState` (new) takes typed text with `SetValue` and commits it as a tag with `Activate`, and `Date` implements `Act` for a `YYYY-MM-DD` value. `ActWith` lends `Act` to a closure so `Request::apply` can drive state that a widget bounds. Three roles are new, `AccessibilityRole::Disclosure` (`disclosure`), `TagInput` (`tag_input`) and `Calendar` (`calendar`), with their action lists in the snapshot. `docs/named-controls.md` has a table of widgets, roles and actions. A control the widget would not accept, such as text that is not a number or a date that does not exist, is `Outcome::Ignored` and changes nothing.

## [0.1.43] - 2026-11-25

### Added

- An agent can give several steps in one call. `Agent::plan(steps)` takes `Step`s and the app calls `Agent::advance(&hits)` after each render; the agent checks and queues one step per frame, as `Agent::act` would, so a step can name a control an earlier step made appear or enabled. The plan stops at the first failing step, and `Agent::plan_status(id)` reports `Running`, `Waiting` (for the application's confirmation), `Done`, `Failed { step, error }` or `Cancelled`. `Agent::cancel_plan(id)` stops it. A second plan while one runs returns the new `ActError::Busy`.

## [0.1.42] - 2026-11-25

### Added

- An application decides what an agent may do. Mark a control whose action destroys work with `ControlMetadata::destructive(true)` or `Field::destructive(true)`; the agent snapshot shows it as `destructive`. By default `Agent::act` holds a request that would change such a control and returns `ActError::NeedsConfirmation(id)`; `Agent::awaiting()` lists held requests for the app to put to the person, `Agent::confirm(&hits, id)` queues one after checking that the same control is still there and enabled, and `Agent::decline(id)` drops it. `Agent::allow(hook)` replaces the default with the app's own rule: the hook answers `Permission::Allow`, `Deny` (`ActError::Denied`, nothing queued) or `Confirm`, and can fall back on `Permission::default_for`. Focusing a control never needs confirmation.

### Changed

- Breaking: `AgentControl` has a `destructive` field, and `ActError` has `Denied` and `NeedsConfirmation`. Code that builds an `AgentControl` with a struct literal adds `destructive: false`; a `match` on `ActError` already needs a wildcard arm.

## [0.1.41] - 2026-11-24

### Added

- An agent can subscribe to control changes. `Agent::subscribe(query)` returns a `Subscription` for the controls a `ControlQuery` matches; each frame, `Subscription::observe` returns a `ControlChange` for every control whose value, checked state or states changed, or that appeared or went away, with its previous and current `ControlValue`. When the application records the change it applied with `ControlMetadata::changed` or `Field::changed`, the change also carries its `ChangeReason` and `ChangeSource`, so an agent can tell a keyboard edit from a click or its own action.
- `run()` draws in Graphite mode on terminals that can show it. It resolves the application's `ModePolicy` against the probed terminal instead of a cell-only backend: Graphite when the terminal draws pixel images and reports its cell size, Cell otherwise, with `LUNATUI_MODE` still overriding. An application draws Graphite by building its `RenderCx` from `RenderFrame::parts` in `RenderFrame::mode`; one that only implements `render` keeps drawing cells. `PixelLayer::cell_pixels` and `set_cell_pixels` expose the cell size images are drawn at, and `run()` updates it from the terminal's window-size report on resize. The new `activity_monitor_live` example draws the activity monitor live this way.
- Graphite text can start fast on a tight CPU budget. `UiFont::InterCompact` draws with compact copies of Inter and JetBrains Mono that keep Latin with Latin-1 and Latin Extended-A, punctuation, currency, arrows, mathematical and technical symbols, box drawing, block elements and geometric shapes, and it has no fallback fonts, so any other character draws as the missing-glyph box. The three files it uses parse in under 3 ms on a developer machine, against about 30 ms for full Inter, JetBrains Mono and the Noto Sans fallback that box drawing and block elements reach through. `BundledText::load` parses every font file a text can draw with, and `BundledText::loaded` says whether that is done, so a program can draw its first frame in cells and load the fonts in a later call. `lunatui_fonts::Family::compact` returns the compact files, `COMPACT_RANGES` lists what they keep, and `scripts/subset-fonts.py` writes them. They add about 200 KB. The `graphite_fonts` example draws a fourth specimen with the compact fonts.

### Changed

- In Kitty, an image listed later in a frame now stays above an earlier image at the same depth. Kitty stacks images with the same z-index by image id, so a row image uploaded again with a higher id could cover a badge drawn over it. `PixelLayer` sends `256 × depth` plus the image's place in the frame as the z-index, so depth still decides first and negative depths stay under text. Depths must lie in `PIXEL_DEPTHS`, −8,388,608 to 8,388,607, where that z-index cannot saturate; an image at a depth outside it is refused, and a widget then draws its cells. Depths below −4,194,304 draw under cell backgrounds.

## [0.1.40] - 2026-11-24

### Added

- Pointer events can carry where they fall inside a cell. The capability probe asks whether the terminal reports the mouse in pixels (mode 1016, `DecModes::sgr_pixel_mouse`). When it does and the cell size is known, `run()` turns the reports on with `MouseTracking::SgrPixels` and converts each event with `MouseEvent::in_cells`, so applications still get cell coordinates, now with `MouseEvent::inside` holding the pixel inside the cell. The cell size follows the terminal's window-size report on resize, through `terminal_cell_pixels`. `HitMap::pick_point` returns the same hit as `pick`, with where the pointer is inside the region, and `Slider::value_at_across` gives a value that moves smoothly across a cell and equals `value_at` at a cell's centre. Terminals without mode 1016 or a cell size keep cell reports, and Windows console input stays in cells.

## [0.1.39] - 2026-11-23

### Added

- The benchmark suite has Graphite cases drawn by lunatui's own widgets: `graphite-monitor-*` draws the activity monitor with `Badge`, `Kbd`, `List` and `Sparkline` through `RenderCx` and `PixelCx`, and `graphite-dense-*` is the worst case, a seat row with a lane on every row. Each has a changed frame that redraws the seat rows and a full repaint, at 1x and 2x, with the cells encoded as a diff and the images sent through `PixelLayer`. All eight are gated on instruction counts against `main`. The frame-ceiling bench gates the changed frames on the 16 ms ceiling, except the dense worst case at 2x, and reports the rest. Measurement only; no product code changes.
- `Sparkline` and `List` have a Graphite form. In Graphite mode a sparkline is a lane of rounded bars, one per sample in its own color, rising from a hairline baseline. A list row draws its icon, text and right-aligned mark in proportional text, and the selected row is a rounded band with a focus bar when a highlight symbol is set. Both cover the same cells as in Cell mode, and when pixels are not available the cells are exactly the Cell mode cells. `Sparkline::pixels(false)` keeps the cells in Graphite mode too. The `activity_monitor` example draws an activity monitor in both modes from these widgets and `Badge` and `Kbd`, and `scripts/record-graphite.py monitor` records it. `scripts/record-graphite.py` replaces `scripts/record-graphite-chips.py`, and `scripts/record-graphite.py chips` records the badge example.

### Changed

- Graphite frames are faster to build, with the same pixels and bytes: `PixelLayer` encodes Kitty image data in whole base64 groups, a Graphite image's backdrop is filled one pixel line per cell row, and a `Sparkline` lane draws each distinct bar once and copies it when the lane's backdrop is one color. On the dense worst-case bench at 185×51, a changed frame went from about 12.6 ms to 2.7 ms at 1x and from 30 ms to 8.1 ms at 2x on a developer machine. The frame-ceiling bench now gates the dense worst case at 1x; at 2x it is still reported.

## [0.1.38] - 2026-11-23

### Added

- `Badge` and `Kbd` have a Graphite form. In Graphite mode a badge is a rounded pill with proportional text, and a subtle badge's pill is a tint of its tone; a key is a rounded keycap. Both cover the same cells as in Cell mode, and when pixels are not available the cells are exactly the Cell mode cells. `Badge::marker` puts a state mark before the text (`Marker::Dot`, `Ring`, `Diamond`, `Cross`, `Square` or `Bang`): a glyph in cells, a drawn shape in Graphite mode. The Graphite form draws text with the bundled fonts, under the badge crate's `graphite-text` feature, on by default; without it badges and keys draw their Cell mode cells in every mode. The `graphite_chips` example draws badges and key hints in both modes, and `scripts/record-graphite-chips.py` records them.
- `RenderCx::replace_with_pixels` paints a widget's Graphite form in place of the cells under it, whatever their text, and leaves those cells as spaces on their own backgrounds once the image is accepted. It changes no cell when the frame is not in Graphite mode or the sink declines. `PixelCx::fill_rect_with_opacity` fills with a translucent color over what is already drawn, and `PixelCx::polygon` fills a closed shape.
- Graphite mode draws text with bundled fonts. The new `lunatui-fonts` crate carries Inter, IBM Plex Sans, Noto Sans, JetBrains Mono and Noto Emoji, unmodified and under the SIL Open Font License 1.1, which adds about 5 MB to a binary that draws text. `PixelCx::text` draws a run of text in a color at a baseline, and `PixelCx::line_metrics` gives ascent, descent and line gap. `graphite::BundledText` measures and draws with these fonts: Inter by default, IBM Plex Sans or Noto Sans through `RenderCx::ui_font`, and JetBrains Mono for `Face::Mono`, falling back per character to Noto Sans, JetBrains Mono and Noto Emoji. Text is neither kerned nor shaped. In Graphite mode, `PixelCx::measure` and `fit` now measure with the bundled fonts unless `RenderCx::text_metrics` supplies other metrics, for text drawn some other way, such as by host fonts. `PixelCx::text` draws nothing when `RenderCx::text_metrics` supplies other metrics, so drawn text always matches `measure` and `fit`. Sizes run from above 0 to 4096 pixels. Feature `graphite-text`, on by default. The `graphite_fonts` example writes font specimens drawn this way to PNG files.

### Changed

- The component crates (`lunatui-badge`, `lunatui-button`, `lunatui-card`, `lunatui-choice`, `lunatui-data-table`, `lunatui-dialog`, `lunatui-field`, `lunatui-ratatui` and `lunatui-ui-tokens`) depend on `lunatui-widgets` without its default features and turn on only the features they use. An app that depends on `lunatui-widgets` without default features, and leaves out `graphite-text`, now builds without the bundled fonts even when it also uses those crates. An app that depends on `lunatui-widgets` with default features still gets the fonts. The web sandbox builds this way, and its build fails if the bundled fonts come back into its dependencies.

## [0.1.37] - 2026-11-22

### Added

- `RenderCx::paint_pixels` and `PixelCx` (feature `pixel-cx`, on by default) let a widget paint pixels over a cell area in Graphite mode. The primitives are rounded fill and stroke rectangles, lines, filled areas, and text measured and cut with an ellipsis by pixel width. `RenderCx::render_mode` sets the mode and defaults to Cell, and `RenderCx::text_metrics` supplies text metrics. Painting happens only in Graphite mode with a sink that takes pixels and an area within the pixel limits. Otherwise nothing is drawn and the cells are unchanged. No backend reports Graphite yet, so output does not change.
- The benchmark suite has Graphite pixel cases (`graphite-changed-1x/2x` and `graphite-full-1x/2x`). Each frame rasterizes an activity-monitor-shaped scene with `graphite-core`'s CPU pixel buffer and encodes it as a terminal image through `PixelLayer`. The changed cases redraw and send only the seat rows; the full cases repaint the window. All four are gated on instruction counts against `main`. The frame-ceiling bench gates the changed cases on the 16 ms ceiling at 1x and 2x, and reports the full repaints. Measurement only; no product code changes.
- `Agent::query` finds controls by case-insensitive accessible-name text, semantic kind, exact
  layer, or combined filters. Results preserve registration order, stop at 100 controls and
  report the number of additional matches.
- A control's snapshot also carries its keyboard `shortcut` (as a person sees it, such as `Ctrl+S`) and its `mnemonic` letter (`ControlMetadata::shortcut`, `ControlMetadata::mnemonic`, `AgentControl::shortcut` and `mnemonic`, and the two keys in `Snapshot::write_json`; the accessibility export is unchanged). Menu items report their mnemonic on their own, and `KeyHintBar::controls` registers each hint it draws in full as a button named by the command's title with its chord as the shortcut, so an agent can read how a person reaches a control and activate it by name.

## [0.1.36] - 2026-11-20

### Added

- `RenderMode`, `ModePolicy`, `GraphiteCaps` and `Capabilities` describe how a frame is drawn and what a backend can show, with `RunOptions::mode`, `RenderFrame::mode` and the `LUNATUI_MODE` environment override. No backend reports Graphite yet, so every frame is drawn in Cell mode and nothing changes.
- `docs/graphite-mode-spike.md` and `scripts/graphite-spike` measure what a Graphite mode frame costs (raster and handoff) on the activity monitor scene. Measurement only; no API changes.
- `Menu::controls` registers the menu bar and the rows of every open panel as named controls with the new role `AccessibilityRole::MenuItem` (wire name `menu_item`), so an agent walks into a nested panel and chooses an item by name. `Action::Select` highlights an item and opens the panels above it; `Action::Activate` chooses it as Enter does, opening a group or queuing a leaf's action. `MenuState::path_of`, `highlight_with` and `activate_with` map a request's id back to the item and apply it under the same change policy as the keyboard, with source `Agent`. Disabled items are disabled controls. Only labels the picture shows are controls: an item whose label is clipped away, or mostly covered by an open panel, is left out, and ids are counted only when controls are attached. Nothing drawn changes.

### Fixed

- The session PTY probes drain terminal output before exit and join their reader at hangup, replacing a fixed sleep that could not prevent output loss on macOS. The buffered-writer check still requires `present_frame` to flush before the writer is dropped.

## [0.1.35] - 2026-11-20

### Added

- A design note for Graphite mode, a smooth-pixel rendering mode alongside Cell mode, with a hand-composed mockup of the activity monitor and the restart dialog next to the real Cell mode captures. Proposal only; no API changes.
- `Request::apply`, `Request::context` and `Action::reason` let an application's change guard approve or refuse an agent's edit, toggle, selection or press before the state changes, for any type that implements `Act`, with the agent as the source.
- `TextArea` reports its text as a control value and implements `Act`, so an agent finds it with a `NamedControl` or a `Field`, reads its text and replaces the document with `Action::SetValue`. The text is normalised to `\n` line endings, the cursor stays on a character boundary, and selection and edit history are dropped, as for `TextArea::set_text`. Setting the text it already holds changes nothing.

## [0.1.34] - 2026-11-19

### Added

- `ItemControls`, `Tabs::controls` and `List::controls` register each visible tab and list row as a named control (roles `Tab` and `ListItem`, the chosen one marked selected), so an agent selects one by name with `Action::Select`. Nothing drawn changes.

## [0.1.33] - 2026-11-18

### Added

- `lunatui_runtime::Agent` lets an agent read and change an app by control name, on by default. `Agent::snapshot(&hits, focused)` lists every named control of a frame with its name, role, value, `checked`, `states` (disabled, focused, selected, invalid), the `actions` it takes and its layer as `parent`, and `Snapshot::write_json` writes it. `Agent::act(&hits, Selector::new(role, name), Action)` finds the control, refuses a disabled, missing, duplicate or unsupported target with an `ActError`, and queues a `Request` tagged `Source::Agent`. The app takes requests with `Agent::take` in its update step and applies them, so nothing types keys or waits on time. The `Ticket` from `act` cancels a request not yet taken. `Act` is implemented for `bool` (toggle) and `String` (set value). Controls register through `RenderCx`: `Field`, `NamedControl`, `TextInput`, `Toggle`, `Checkbox` and `Select` supply their value and checked state, `Field` supplies `invalid` from its error, and `Field::secret` and `NamedControl::secret` keep a value out of the snapshot. The accessibility export still carries no values.
- `AccessibilityRole::ComboBox` (`combo_box` in the export) for `Select`. `Widget::control_value` and `Widget::control_checked` let a widget report them.
- Shared `Change<T>`, `ChangeDetails`, and `ChangeContext` report an operation's reason and input source and let applications refuse it before live state changes. Guards cover input handling, layer dismissal, dialog actions, menu actions, tab drops, split resizing, and editor input, commands, and document replacement. A refused event remains consumed; a refused close preserves focus, and a refused editor operation preserves its complete state.
- A runnable `change_guard` editor and dialog example, a real-widget recording, and [migration instructions](docs/canceling-changes.md).

### Changed

- Breaking: `Handle::handle` returns `Change<Outcome>` and implementors supply `handle_with`. Extract accepted payloads with `value()` or `into_value()`, and use `is_taken()` for event routing. `DialogState::activate` and `click`, `TextArea::handle_event` and `execute_command`, `TabsDrag::release`, and `SplitDrag::drag` also return `Change` results. `MenuEvent::Selected` has named `value` and `details` fields.
- Breaking: `LayerSlot::sync`, `Dismissal::sync`, and the dialog, popover, and select synchronization methods take a `LayerEvent` receipt. Accepted dismissals preserve their reason and source. Synchronization also notices direct layer removal and reports an application close. `LayerEvent::Dismissed` includes details, and `LayerEvent::Canceled` records a refused dismissal.

## [0.1.32] - 2026-11-13

### Added

- `lunatui_field::FormState` moves focus between a `Form`'s fields as a `Handle`: Tab and Shift+Tab skip disabled fields and wrap, `sync` keeps focus on the same field (known by its `id`, else its accessible name) when fields are added, removed or reordered and moves it to the nearest earlier enabled field when that one is gone or disabled, `step` moves focus for other keys an app chooses, and `focus_first_error` follows `check_required`. `Form::step` now calls `RovingFocus::step`, and the form template moves between its fields through `FormState`: Tab and Shift+Tab, and Up and Down through `FormState::step` for phone keyboards.

## [0.1.31] - 2026-11-13

### Added

- `WidgetState` adds `Hover`, `Pressed`, `Invalid`, and `Open`. Each maps to an existing theme token (`focus.ring`, `surface.0`, `fail`, and `accent`). A button paints those states from the shared enum, and pointer and key events move it between hover and pressed.
- `lunatui_runtime::Handle` is the widget input contract: `state.handle(&event)` returns an `Outcome`, so app loops pass keys on instead of rewriting arrows, type-ahead and Esc. Shared primitives build the states: `RovingFocus` (one step function, with wrap or stop, skipping disabled items), `Typeahead` (one query buffer with a `TYPEAHEAD_TIMEOUT` read from the time the app passes, such as a virtual `Clock`), `Selection` (single or multiple) and `Dismissal` (an overlay's layer in the `LayerStack`). `FocusManager` handles Tab, Shift+Tab and the arrows as a `Handle`.
- `ListState`, `TabsState`, `RadioState`, `SelectState` and `FilePickerState` handle their widgets' keys. `RadioGroup::is_enabled` and `FileEntry::name` are new. The states are behind the new default `input` feature of `lunatui-widgets`, which `radio`, `select`, `file-picker`, `search-box` and `accordion` now turn on.

### Changed

- Breaking: `Select::type_ahead` and `FilePicker::type_ahead` are removed; `SelectState` and `FilePickerState` type ahead with the shared `Typeahead`. The `step` functions of `RadioGroup`, `Select`, `SearchBox`, `Accordion` and `FilePicker` now call `RovingFocus::step`; `FilePicker::step` still stops at the ends and lands on the first row from nothing.

## [0.1.30] - 2026-11-13

### Added

- `Event::Resize(columns, rows)` reports a terminal size change, and `lunatui_runtime::run` follows it: the loop reallocates both frame grids, hands the app the new area on the next render and repaints every cell, so a window that is tiled, floated or dragged to another size after start is drawn at its new size. The event reaches `App::update` too. On Unix a thread checks the size every 100 ms and sends the first size at start, so a resize that happened before input opened is not missed; on Windows the console's own resize event is used (it was dropped before). `lunatui_term::terminal_size` and `lunatui_term::watch_size` are the reading and polling pieces, and `Input::from_reader_sized` starts an input worker with a size source.
- `LayerStack::handle(&event, &mut focus)` is the one place that turns Esc and pointer presses into dismissals. Esc closes the top layer that Esc dismisses; a press outside a popover or drop-down closes it and is still handled; a press outside a modal layer such as a dialog or the command palette is dropped and the modal stays open. A closed layer gives focus back to its opener through the new `FocusManager::restore`, which applies at the next `sync` when the opener is not registered yet. `LayerSlot` tracks one overlay's layer, and `Layer::anchor` and `Layer::outside_press` set a layer's anchor rectangle and whether outside presses dismiss it. `LayerStack::pick` hit tests a delivered press without reaching regions under an open modal, through the new `HitMap::pick_from`.
- `Select::layer`, `CommandPalette::layer` and `ToastStack::layer` give each overlay's layer for the app's `LayerStack`. Toasts sit in a layer that Esc and outside presses leave alone.
- `lunatui_test::Harness` and `Component`: mount state that takes events and draws itself, inject real key and pointer events (`key`, `keys`, `type_text`, `click`, `hover`, `drag`, `scroll`), advance a virtual clock, and assert focus, value and the drawn rows. Every event goes through the terminal encoding and the real input parser first. The select, radio group and form tests now drive their widgets through it, and `docs/conventions.md` requires it for interactive widgets.
- `FocusManager::set_disabled` and `is_disabled`: Tab, Shift-Tab and arrows skip disabled controls, and `focus` and `restore` ignore them. When the focused control is removed or disabled, focus moves to the nearest enabled control before it, then after it, instead of jumping to the first control. `FocusManager::set_group` and `remove_group` register a `FocusGroup`, a roving subgroup that is one Tab stop: arrows stay inside it, Tab leaves it, and Tab returns to the member that last had focus.
- Named control records on `HitMap`, including role, disabled state, exact depth and optional layer identity. `find_control` rejects ambiguous role/name/layer selectors. `RenderCx::hit_map`, `NamedControl` and labeled fields register the controls they draw, including clipped scroll/list contents.

### Changed

- Breaking: dialogs and popovers open and close through the app's `LayerStack`. `DialogState::open` takes the stack and the opener's `HitId`, `activate` and `click` take the stack and the `FocusManager`, and `sync` reports a dialog that Esc cancelled. `DialogState::cancel`, `DialogState::focus_trap` and `DialogClosed::restore` are gone: Esc and focus return belong to the stack. `PopoverState::click` and `PopoverClick` are replaced by `toggle`, `close`, `sync` and `place`, and outside presses are the stack's. The `popup`, `select` and `toast` features now turn on `lunatui-runtime`.
- Breaking: `FocusTrap`, `Overlay::focus_trap`, `Overlay::traps_focus`, `Popup::focus_trap` and `Popup::traps_focus` are removed. `LayerStack::focus_entries` keeps Tab inside the topmost modal layer instead, so there is no second id space for focus.
- Breaking: `Layer::modal` is no longer dismissed by a press outside it; Esc still dismisses it, and `outside_press(true)` brings the old behaviour back. `LayerStack::route_press` now looks past layers that ignore outside presses, such as toasts, so a popover under a toast still closes on an outside press.
- Breaking: `lunatui_widgets::{Form, FormField, FieldArea}` are removed. Import `lunatui_field::{Form, Field, FieldArea}` instead, replace `.hint()` with `.help()` and `.disabled()` with `.disabled(true)`. `Form` now has a borrowing lifetime and is cloneable without its former `Debug`/equality derives.
- Breaking: `Field::new`, `Field::help` and `Field::error` accept `impl Into<Cow<'a, str>>` instead of `&'a str` and are no longer `const fn`; construct fields at runtime. `Field` is `Clone` rather than `Copy`; use `.clone()` when reusing it. Empty `.error("")` clears the optional error and restores help text.
- Breaking: `Field::render`, `Form::new` and `NamedControl::render` panic when the selected accessible name is empty or whitespace, in all build profiles and even without an attached `HitMap`. For a blank visual label, set a nonblank `.name()` before constructing a form or rendering. Explicit names override labels.
- Breaking: `AccessibilityRole`, `HitMap::push_with_role` and `HitMap::write_accessibility_json` are available under `app` rather than requiring `accessibility`; the old feature remains an alias for `app`. The JSON export changes from version 1 to version 2 with names, disabled state and layer identity. Update version-1 readers to [the version-2 schema](docs/adr/0008-accessibility-role-export.md); input values, help and validation text remain excluded.

## [0.1.29] - 2026-11-12

### Added

- `benches/tests/dashboard_tick_bytes.rs` fails when the lunatui dashboard tick at 200×60 encodes to more than the PRD's 160 B target without colour (now 157 B, against 209 B for ratatui), and pins the exact byte counts without colour and in truecolor (157 B and 382 B).
- `benches/tests/dashboard_allocs.rs` fails when the lunatui dashboard at 200×60 allocates more than today while rendering (25,120 allocations and reallocations over 240 steady-state frames, at most 120 in one frame) or allocates or reallocates at all while diffing and encoding.
- `docs/platforms.md`: what tier 1 means and how Linux, macOS and Windows are checked. The `CI` workflow gains a Windows clippy job.

### Changed

- BigText digits, capitals, and `:.-%` sit on a 7×7 grid inside the 8×8 cell, with one-pixel strokes and a blank bottom row and rightmost column. The bitmap remains derived from Press Start 2P by `CodeMan38` under OFL-1.1 (`lunatui-widgets/assets/fonts/PressStart2P-OFL.txt`). Other printable ASCII stays a hollow box.
- The `CI` workflow now also runs on pull requests, with the macOS and Windows test jobs, the Windows clippy job and the `--all-features` suite. The Linux-only jobs that already run on the project's self-hosted runners stay dispatch-only.

### Fixed

- The `keymap_pty` tests find the example binary from cargo's own build report instead of assuming the test executable sits two directories below `target/debug`, which is not true with the newer cargo build layout and made all five tests fail with a missing file.
- The native pie chart rasteriser iterates the slice colours directly instead of indexing them by a counter, which newer clippy releases flag as `clippy::needless_range_loop`. The output is unchanged.
- A lone Esc key press is now delivered. The input thread held a trailing `ESC` byte until more input arrived, so Esc did nothing until the next key (which then acted as Alt+key or was swallowed). `Parser::holds_escape` and `Parser::expire` are new; the runtime input reader gives a held escape 50 ms to be completed by a following byte and then reports it as `KeyCode::Esc`. Whole CSI and SS3 sequences, Alt+key pairs and open pastes are unaffected. The sandbox WASM artifact is regenerated.
- `Cargo.lock` moves `rustix` from 1.1.5 to 1.1.6, which fixes the advisory RUSTSEC-2026-0486 that `cargo deny` reported.
- The Windows build: the Windows-only `lunatui-term` tests build `MouseEvent` with `MouseEvent::new`, and the `live_dashboard` and `lunatui_dashboard` examples no longer have unused imports on Windows. `cargo clippy` no longer fails on `lunatui-runtime`'s input module on Windows.
- The checkbox parity tests in `lunatui-bench` no longer fail when the workspace is tested with `--all-features`. The ratatui reference drew the disabled label's gap cells in the foreground colour instead of the muted label colour, which only differs once the `graphite` token mapping is on.

## [0.1.28] - 2026-11-10

### Changed

- Display width counts pure ASCII runs longer than 32 bytes with the runtime SIMD kernel (SSE2 or AVX2 on x86_64, NEON on aarch64) and uses the scalar kernel otherwise. Widths are unchanged, including controls.

## [0.1.27] - 2026-11-09

### Added

- `docs/latency.md`: library frame time for the scripted dashboard at 80×24 and 200×60, with median, p95, and p99 from a release run. Terminal parse time and input-to-photon time are listed as not measured.

### Changed

- Conventions section 3 now says each fallible area names its error `<Area>Error`, is `#[non_exhaustive]`, and a crate adds a `Result` alias only when it has one error type. This matches the existing nine error types; no code changes.
- Breaking: more structs are now `#[non_exhaustive]`: the layout results `SectionArea`, `FieldArea`, `PaneArea` and `ItemArea`, the markdown nodes `Document`, `List`, `Item` and `Table`, `BundledTheme`, `TerminalCell`, `KeyEvent`, `MouseEvent` and `GlyphCapabilities`. Outside its crate, a struct literal for one of them no longer compiles and a pattern that names its fields needs a trailing `..`. Build a `MouseEvent` with `MouseEvent::new(kind, column, row)` and the `modifiers` and `unit` setters, and `GlyphCapabilities` from `GlyphCapabilities::default()` with the `octants`, `braille` and `blocks` setters. `KeyEvent` already had builders.
- Breaking: the result and report structs are now `#[non_exhaustive]`, so a new field is no longer a breaking change: `Caps`, `ProbeReply`, `TermIdentity`, `DecModes` and `Protocols` (`lunatui-term`), `DiscoveryResult`, `FrameDiff` and `PresentStats` (`lunatui-prismattyc`), `Solved`, `Wrapped` and `WrappedLine` (`lunatui-layout`), `ImageGeometry` (`lunatui-image`), and `SearchMatch`, `PieLayout`, `SplitLayout`, `TimelineTick`, `LogEntry`, `DiffLine` and `DiffHunk` (`lunatui-widgets`). Outside its crate, a struct literal for one of them no longer compiles, and a pattern that names its fields needs a trailing `..`. To change a field, start from `Default` (`Caps::default()`, then assign the field). `SearchMatch::new(index, ranges)` is new, for a caller that supplies its own matches to `ComboBox::with_matches`.
- Breaking: the option structs `RunOptions` (`lunatui-runtime`), `SessionOptions` and `ProbeEnv` (`lunatui-term`) and `ToastPlacement` (`lunatui-widgets`) are now `#[non_exhaustive]`, so a new option is no longer a breaking change. A struct literal for them outside their crate no longer compiles, even with `..Default::default()`. Build `SessionOptions` with `SessionOptions::default().sync_output(..).mouse_tracking(..)`, and `ProbeEnv` with `ProbeEnv::default().term(..)` and the other new setters (`colorterm`, `term_program`, `locale`, `no_color`, `force_color`, `multiplexer`); `RunOptions::new` was already the constructor. `ToastPlacement` is only read.
- Breaking: the open widget enums are now `#[non_exhaustive]`: `BorderType`, `SpinnerPattern`, `BigTextFont`, `PixelSize`, `LogLevel`, `DiffKind`, `TimelineStatus`, `EditResult`, `MenuEvent`, `ColorPickerFocus` (`lunatui-widgets`), `Look` (`lunatui-badge`), `ButtonSize` (`lunatui-button`) and `Fit` (`lunatui-image`). A `match` on any of them outside its crate needs a wildcard arm (`_ => ...`), and `for MenuEvent::Selected(x) in events` becomes a `let ... else`.
- Breaking: these enums are now `#[non_exhaustive]`: `Ease` (`lunatui-runtime`), `Profile` (`lunatui-theme`), `NativeDiscovery` (`lunatui-prismattyc`), `RampOutput` and `GlyphSet` (`lunatui-core`), `Face` (`lunatui-widgets`), and the markdown tree nodes `Block`, `Inline` and `Alignment` (`lunatui-text`). A `match` on any of them outside its crate needs a wildcard arm (`_ => ...`); an implementation of `TextMetrics` or `HostFontMetrics` that maps `Face` needs one too.
- Breaking: the open enums in `lunatui-term` are now `#[non_exhaustive]`: `Event`, `KeyCode`, `KeyKind`, `MouseKind`, `MouseButton`, `Scroll`, `Paste`, `ColorDepth`, `PrivateMode`, `KeyboardProtocol`, `GraphicsProtocol`, `Hyperlinks`, `WidthPolicy`, `Multiplexer` and `RecordedTerminal`, so a new input kind, key or capability value is no longer a breaking change. A `match` on any of them outside `lunatui-term` needs a wildcard arm (`_ => ...`); the `caps` and `keys` examples show it.

### Added

- `docs/stability.md`: what counts as a breaking change after 1.0 and how `non_exhaustive`, traits and features are used. `docs/api-review.md` now records every entry as done or accepted except the conventions amendment.

## [0.1.26] - 2026-11-08

### Changed

- Breaking: `SessionError` (all platform versions), `NodeGraphError`, `RampError`, `ThemeLoadError` and `MermaidError` are now `#[non_exhaustive]`, so a new failure kind is no longer a breaking change. A `match` on `SessionError` or `NodeGraphError` needs a wildcard arm (`_ => ...`); `RampError` is no longer constructible outside `lunatui-core`. `cargo xtask check` now fails on any public `*Error` type without the attribute.

### Added

- `docs/api-review.md`: the public API inventory for 1.0 and the breaking-change list, with each entry marked do-now, accept or defer. Documentation only; no code changes.

### Fixed

- `FocusManager::arrow` in `lunatui-runtime` now navigates by rect edges instead of center distance. A candidate must start at or beyond the current rect's edge in the arrow direction, so overlapping or containing rects never receive arrow focus; candidates in the same row or column band beat closer diagonal ones, the smallest edge gap wins within a group, and exact ties keep the first registered entry. Adjacent panes with no gap stay reachable.

## [0.1.25] - 2026-11-07

### Added

- Native frame encoder in `lunatui-prismattyc` (`FrameEncoder`) for the native alpha and sub-cell attributes: attributes are stripped unless the host affirms `native.alpha.v1`, frames without attributes stay byte-identical to ring ABI 1.0, and the protocol note documents the 1.1 additions. The ANSI encoder and the runtime ignore attribute-only changes (`diff_runs_visible_into`), and the runtime keeps attribute table indices stable between frames. No transport or host support yet.

## [0.1.24] - 2026-11-07

### Added

- Default-enabled `native-alpha` and `native-subcell` features: `lunatui-core` adds `NativeAttrs` (foreground and background alpha, sub-cell glyph offset in eighths of a cell), the per-frame `ExtTable` that cells refer to by index, and `Grid::set_native`, `native`, `without_native` and `seed_native_from`. Cells without attributes are bit-identical to before, overwriting a cell clears its attributes, `blit` carries them over, and a full table drops attributes instead of failing. `lunatui-widgets` adds `RenderCx::native`, `translucent_fill`, `fade_glyphs` and `put_glyph_at`. With native mode off, a translucent fill blends into the background underneath and a glyph lands in the nearest cell, so the same cells change in both modes. Nothing is active until a host negotiates native mode.
- Default-enabled `layout-debug` feature with `LayoutDebug` in `lunatui-widgets`: an overlay that outlines layout boxes and labels each with its `WxH` size, to catch alignment bugs quickly. Add rectangles, named boxes or a solved split's segments, render it last, and switch it off with `enabled(false)`. Outlines keep the background underneath, cycle four theme colors so neighbors differ, and stay inside the render area. The feature is included in `all-widgets`.
- `lunatui-layout` adds `Breakpoints<T>`: arrangements chosen by the width, height or any cell count of the area. A base arrangement covers small sizes and each `at(min, value)` takes over from its minimum, so one screen can stack panes on narrow terminals and show a sidebar on wide ones. Values are any layouts or enums the app arranges with; `select` returns the one for a size and `index` reports which one it is, to notice a switch.
- Default-enabled `widget-list` feature with `WidgetList` and `WidgetListState`: a vertical list whose items are different widgets with different heights. A height closure and a draw closure replace per-item widget objects, items at the edges are drawn whole and clipped so tall items scroll row by row, the selected item scrolls fully into view with optional scroll padding, and `item_areas` reports each visible item for hit testing. The feature is included in `all-widgets`. The comparison suite adds pinned `tui-widget-list` with cell parity at every scripted selection, a gated benchmark and reproducible recordings.
- `lunatui-layout` adds `GridLayout` with shared row and column tracks, named areas, cell and span lookup, independent gaps and flex, and grid margins. It reuses existing constraint rounding and shrinking, and the layout template now composes its screen through named spans.
- `lunatui-data-table` adds `DataTable` and `Column`, wrapping the core `Table` and `Scrollbar` in a rounded frame with a muted bold header, striped rows and an accent cursor row, styled from `lunatui-ui-tokens`. Rows come from any `RowSource` and only the visible ones are read; a `TableState` adds cursor movement, range selection and sorting over the state's view. It re-exports `TableState`, `SortDirection`, `VecSource` and `RowSource`. The `ui_data_table` example is a deploy board built from it.

### Fixed

- Linux `PtyProcess` allocates both PTY descriptors with close-on-exec set atomically, preventing concurrent command launches from inheriting them. The slave-path fallback retains the same protection when `TIOCGPTPEER` is unavailable.
- Moving or removing iTerm2 and Sixel images restores default blank cells beneath their old placement. The runtime uses `Encoder::encode_full` for requested repaints, preserving ordinary delta encoding and unchanged-frame skips.

## [0.1.23] - 2026-11-05

### Added

- Default-enabled `node-graph` widget with typed nodes and port connections, validated DAG layout, obstacle-aware routes, Unicode-safe scrolling, selection and hit testing. Default-enabled `pixel-node-graph` draws antialiased geometry under native labels and falls back to cells when unsupported. Both features are included in `all-widgets`. The comparison suite includes pinned `tui-nodes`, cell parity, fair layout/render benchmarks and reproducible recordings.
- A Checkbox comparison in the widget parity, recording and benchmark suite, using the native `lunatui-choice::Checkbox` and pinned `tui-checkbox` with matching glyphs and theme styles. The case covers checked, unchecked, mixed, focused and disabled states, with light/dark themes and 80x24 and 200x60 terminal sizes.
- An effects comparison in the widget parity, recording and benchmark suite: the native `Effect` fade against a hand-written ratatui fade, with matching cells at both sizes across the whole timeline, a side-by-side recording matrix and a gated benchmark.
- The `effects` feature in `lunatui-runtime` adds `effect::Effect`, `Palette` and `Direction`: composable cell effects (fade, dissolve, sweep, slide, HSL shift) with delay, duration and easing, `sequence` and `parallel` combinators, `reversed` and a reduced-motion `with_policy`. Effects are a pure function of elapsed time, blend colors in OKLab, and resolve theme tokens through a caller-supplied `Palette`.

### Fixed

- Widget previews reuse color-profile conversions across frames, so repeated palette searches no longer make wide ANSI256 recordings miss their scripted timeline.

## [0.1.22] - 2026-11-05

### Added

- The off-by-default experimental `accessibility` feature in `lunatui-runtime` adds `AccessibilityRole`, `HitMap::push_with_role` and `HitMap::write_accessibility_json`. It exports annotated hit regions as versioned JSON with IDs, roles, cell rectangles, depth and focus.
- Inline image output in `lunatui-term` skips resending an image payload when the same image is drawn again at the same size, and drops the cached payload when the image is replaced.

## [0.1.21] - 2026-11-04

### Added

- `FilePicker`, `FileEntry` and `FileKind` in `lunatui-widgets` (behind the `file-picker` feature, part of `all-widgets`): a file browser for a listing the app provides, with no filesystem access in the widget. It draws a path bar that keeps the end of a long path, a filter line with a cursor while focused, a header, one row per entry with a folder marker, a check for marked rows, a size and a modified time, a scroll thumb when the list overflows, and an item and selection count. The size column drops below 30 columns and the modified column below 50. `FilePicker::step`, `type_ahead`, `toggle`, `parent` and `matches` are pure helpers for the app's key handling, and `list_area` and `entry_at` are for hit testing.
- `Select` in `lunatui-widgets` (behind the `select` feature, part of `all-widgets`): a one-row field showing the chosen option or a placeholder, with a drop-down list of every option and a check on the chosen one. `Select::step` moves the active row with wrap-around and `Select::type_ahead` jumps to the next option starting with what was typed; `field_area`, `list_area`, and `option_at` support hit testing. The `select` showcase is a release settings form that opens the list, steps through the environments, and settles on production.
- `PseudoTerminal`, behind the off-by-default `terminal` feature, renders a parsed VT screen with theme defaults, child SGR colors, focus, disabled styling and keyboard/paste encoding. The separate Unix `PtyProcess` helper owns a controlling terminal, bounded input, resizing and child cleanup. `embedded_terminal` runs a real shell beside a Rust workspace.
- `MermaidDiagram` and `MermaidView` add opt-in terminal flowcharts and sequence diagrams with labeled edges, conditional frames, notes, scrolling, Unicode and ASCII lines, theme colors and bounded parsing with line-numbered errors.
- `CommandPalette` adds an opt-in centered command picker with ordered fuzzy matching, smart ASCII case, highlighted graphemes, scrolling selection, shortcut hints and click geometry.
- `Tree`, behind the off-by-default `tree` feature: expandable nodes with guide lines, a caret per parent, a dim badge on the right of each row, and the selected row accented. `TreeState` keeps the open nodes across frames and addresses nodes by path. Its moves skip disabled nodes, `reveal` opens the ancestors of a hidden node, and `row_areas` supports hit testing.
- `lunatui-dialog` adds `Dialog` (alert, confirm and prompt panels with a rounded border) and `AlertDialog` (Cancel and a danger-colored action button), wrapping the core dialog with theme tokens. It re-exports `DialogState` and its focus and outcome types. The `ui_dialog` example is a project list with a rename prompt, a delete confirmation and a result alert.
- `LayerStack`, `Layer`, `LayerId` and `PressRoute` in `lunatui-runtime`: a stack of open overlays with z order for `HitMap`, modal focus trapping through `FocusManager::sync`, outside-click and Esc dismissal routing, and focus restore when a layer closes. Modals, popovers, dropdowns and toasts can stack without each widget tracking the others.
- `Timeline`, behind the opt-in `timeline` feature: labeled lanes of spans and milestones on a scrollable time axis, with progress, four semantic statuses, app-placed ticks, a now marker, selection, disabled swatches, a `TimelineView` for pan, zoom and reveal, and shared geometry for `x_at`, `time_at` and `item_at`. Revealing a milestone at the exclusive view end pans it into the visible range. The release-plan showcase follows now, zooms out to check a milestone, and moves the selection through the lanes.
- `TextArea`, behind the opt-in `text-area` feature: a multi-line editor with grapheme-aware cursor and selection, bounded undo/redo, search, bracketed paste, line numbers, and Emacs or Vim keymaps through the runtime registry. Focus and disabled styles use semantic theme tokens, while enabling the widget preserves the application's base palette.
- Default-off `symbol-font-fallback` feature for host-provided font coverage and pixel metrics in the Graphite bridge. `HostTextMetrics` selects complete grapheme clusters from ordered symbol fonts and exposes the same font runs for measurement and drawing.
- `SplitTree` keyboard resizing behind the new `split-keys` feature (off by default): `resize(divider, delta, area)` moves a divider by whole cells with the same clamping and cell-to-ratio conversion as `SplitDrag`, and `divider_for(pane, axis)` returns the nearest enclosing split of an axis for a pane. Both do nothing while a pane is zoomed.
- `SplitTree` persistence behind the new `split-persist` feature (off by default): `to_spec` writes a compact text form (axis, ratio, minimums, pane ids, next-id counter, zoomed pane) and `from_spec` reads it back or returns a `SplitSpecError` for text that is too long or deep, repeats a pane id, has a ratio above 1000, zooms an unknown pane, overflows or has trailing text. No new dependencies.
- The split showcase resizes panes from the keyboard, saves the layout and restores it, and the split parity case drives a keyboard resize on the lunatui side.

### Fixed

- Quickstart template borders use the bundled full monospace font, so box-drawing glyphs align with their text cells across browser engines.
- `SplitTree::split` returns `None` instead of overflowing its pane counter at the top of the `u32` range.

## [0.1.20] - 2026-11-02

### Added

- `release_console_app` example: a release console built from `Form`, `ProgressBar`, `LogView`, `Monthly`, `Sparkline`, `BarChart`, `Accordion` and `BigText`. `--snapshot` prints a frame, `--snapshot-styled` prints it as runs of text with a color class, and `--scene` and `--width` pick one widget scene or the narrow console. The site's widget scenes are generated from it by `scripts/site/scenes.py`. The site below the hero is redrawn as a widget showcase and a quickstart with a template beside each frame, in the Moonstone palette; the gallery, its dots and the zoom dialog are gone.

### Changed

- The site below the hero shows a widget showcase and a quickstart in the Moonstone palette: a release console that opens the Widgets section, eight widget units with their code beside each preview, install tabs, and six templates whose frames come from running the template programs. `scripts/site/scenes.py` and `scripts/site/quickstart_frames.py` generate the page scenes from the example and the templates; the old gallery, its dots and zoom dialog, and the unused gallery styles are gone.

### Fixed

- Widget links on the site point at the GitHub source instead of docs.rs.

- `PixelPieChart` draws antialiased native legend swatches when supported, preserving its native pie with the original cell legend if the optional swatch image is declined. Its comparison shows the complete original cluster, including the regions table, selected-region details and embedded trend, with held ticks and native/cells/hide controls.

## [0.1.19] - 2026-11-01

### Added

- `lunatui-choice` adds `Checkbox` (`[x]`, `[ ]` and the mixed `[-]` through `CheckState`), `Switch` (a three-cell track with the knob at the on or off end) and `Radio` (`◉` and `○` options in a column or a row, with `step` and `option_areas` for keys and clicks). Checked and on use the primary color, focus the ring color with a bold label, and disabled choices dim; each takes `on` to sit on a surface. The `ui_choice` example is a notification preferences screen.

- `lunatui-field` adds `Field`: a bold label above any control widget with a muted help line under it. An error message replaces the help line in the destructive color, `required` marks the label with `*`, `focused` draws the label in the ring color, and `disabled` dims it. It measures as the label, the control and the message, and keeps the label, then the control, then the message when it is short of rows. The `ui_field` example is a profile settings screen.

- `graphite_pixels` example and a `graphite-pixels` test feature in the bench crate (off by default) that prove a Graphite pixel-buffer frame survives the Kitty `PixelLayer` byte for byte and matches the half-block cell fallback.

- `ColorPicker` widget, behind the `color-picker` feature: a saturation and value square beside a hue bar, drawn with half blocks so each cell holds two color samples, with a swatch, the `#RRGGBB` code and the hue, saturation and value below. `ColorPickerState` keeps the color as hue, saturation and value, so a gray keeps its hue, and `set_rgb` and `rgb` round-trip every byte. `nudge` moves the focused part from the keyboard, `type_digit`, `backspace` and `commit_hex` edit a three or six digit hex, and `pointer` sets the square or the bar from a click or drag. A built picker draws without allocating.

- `lunatui-button` adds `Button` (default, secondary, outline, ghost and destructive variants in three sizes, drawn for rest, focus, pressed and disabled) and `Toggle` (a button that stays pressed), styled from `lunatui-ui-tokens`; the `ui_button` example is a deploy console built from them.

- Default-on `pixel-progress` rendering for `ProgressBar`: continuous multicolor bands, the existing indeterminate clock, focused and disabled states, and exact eighth-block fallback. The `pixel_progress` example mirrors the complete release pipeline at equal sizes and ticks, with a right-pane cell/native switch.

- `lunatui-badge` adds `Badge` (a one-line label on a neutral, primary, success, warning or danger tone, filled or subtle) and `Kbd` (a key or chord as raised chips), styled from `lunatui-ui-tokens`; the `ui_badge` example is a release board built from them.

- A browser quickstart sandbox runs the minimal, list and form templates in the page, with keyboard input and resizing. It loads near the viewport and keeps static previews when JavaScript or the WebAssembly load is unavailable.

### Changed

- `lunatui-button` keeps focus and press visible when a theme gives the focus ring and the variant fill the same colors: `Button` and `Toggle` add a single underline whenever their focused or pressed style would equal the resting one.

- `lunatui-button` draws a disabled `Button` in the muted text color on the page background with no fill, so it no longer looks like the variant it belongs to. The `ui_button` example labels its size row Small, Medium and Large, and the README gallery shows the demo.

### Fixed

- Browser sandbox assets remap Cargo dependency paths for reproducible builds across cache locations. CI checks WebAssembly artifacts and exercises the release-text scanner.

- Pixel recordings schedule scripted input from media timestamps and retain the requested frame count. Lossless PNG capture avoids startup stalls that could skip early scene holds.

- The browser sandbox supports phone text input, composition and touch keys, fits narrow screens, and keeps iPhone controls above the software keyboard.

## [0.1.18] - 2026-10-31

### Added

- `Heatmap`, behind the opt-in `heatmap` feature: labeled borrowed rows, missing readings, fixed cell dimensions, five theme bands, selection, disabled swatches, and shared pointer geometry. The capacity-board showcase follows a hot shard through rebalance and recovery.
- `TagInput` widget, behind the `tag-input` feature: tags drawn as chips with a `×` that wrap across rows, followed by a text field with a caret for the next tag, and a selected chip for removal. `commit` turns the typed text into a tag (trimmed, skipping empty and duplicate ones), `step` moves the selection between the chips and the field, `rows` and `measure` report the height needed, and `tag_at`, `remove_at`, and `field_area` give hit testing.
- `lunatui-card` adds `Card` (a raised, rounded container with title, description, body widget and footer), `Separator` and `Empty`, styled from `lunatui-ui-tokens`; the `ui_card` example is a deploy console built from them.
- `Gauge` uses continuous antialiased pixel fills by default with a measured presenter. `.pixels(false)` preserves its whole-cell or eighth-block fallback, including styles, dirty spans and wide-cell cleanup. The new `pixel_gauge` example mirrors the full deployment board in equal Cells and Pixels panes.
- Keyboard mnemonics for `Menu`: `MenuItem::mnemonic` sets an item's key and `Menu` underlines its letter in the bar and the dropdowns (`Menu::mnemonics(false)` hides them). `MenuState::press_mnemonic` chooses the matching item in the open dropdown or the bar, without regard to case, and moves between items that share a key. `Menu::bar_item_at` and `MenuState::open` handle clicks on the bar. Items without a mnemonic draw as before.

- `CodeView` widget, behind the `code-view` feature: read-only lines with a right-aligned line-number gutter, `CodeMark` gutter signs (added, changed, removed, error, warning, info, breakpoint), a cursor line, tab stops, horizontal and vertical scrolling, and a vertical scrollbar when the lines overflow. A `CodeHighlight` hook styles byte ranges of each visible line, and closures implement it. `CodeViewState` keeps the cursor on screen through `down`, `up`, `page_down`, `page_up`, and `set_cursor`, and `line_at` finds the line under a click. The lines are borrowed, so a built view draws without allocating.

- `lunatui-ui-tokens` is the shared base for the `lunatui-<name>` UI component crates: `Role` and `Tone` map semantic names (card, primary, border, ring, danger) onto core theme tokens, with a `Spacing` scale and the default border style.
- `Table` sorting, range selection, column resizing, and closure cell styles. `TableState` sorts by a column (numbers by value, other text without regard to case, equal rows in source order) and keeps the cursor on its source row; `TableState::view` shows a source in that order, and `Table::state` draws the cursor, the selected range in `selection_style`, a `▲` or `▼` marker after the sorted column's title, and column widths set on the state. `start_resize`, `drag_resize`, and `Table::divider_at` resize a column from its header divider, and `Table::column_at` finds the column under a click. A closure `Fn(row, column) -> Style` works as a `CellStyle`.

- `Button` widget, behind the `button` feature: a filled, clickable label centred in its area, with normal, primary, and destructive variants and focused, pressed, and disabled states from theme tokens. It measures as its label plus padding, `hit_area` is empty for a disabled button, and `ButtonState` turns Enter or Space and pointer presses into clicks, so a press released off the button does not click. A built button draws without allocating.

- Default-on `pixel-sparkline` rendering for `Sparkline`: native antialiased heights with per-row colors, focused and disabled styles, preserved missing/coarse block shapes, exact cell fallback and unchanged sample callback order. The `pixel_sparkline` example shares the existing service board in equal-size Cells/Pixels panes and can switch the right pane to cells and back.
- `NotificationCenter` widget and `NotificationLog`, behind the `notification-center` feature: a history of past notifications, newest first, under a header that counts the unread ones. Each row has a read or unread mark in the color of its `ToastKind`, a time label, the message, and a dismiss cross. The log is a ring buffer with `push`, `dismiss`, `clear`, `mark_read`, `mark_all_read`, and `unread`; the widget scrolls to keep the selected row in view, and `row_at` and `dismiss_at` give hit testing.

### Changed

- BigText digits, capitals, and `:.-%` use a modified 8×8 face with uniform 2px strokes, derived from Press Start 2P by `CodeMan38` under OFL-1.1. Other printable ASCII stays a hollow box. The default font selector is renamed from `BigTextFont::PressStart2P` to `BigTextFont::Modified8x8`.

- `Table` no longer allocates while drawing: rows are cleared without building strings, the solved columns are kept between renders of the same area, and cells are read through the new `RowSource::cell`, which `VecSource` and `SliceSource` answer with borrowed text. A source that does not answer it is read through `RowSource::row` as before.

### Fixed

- `Grid::fill` preserves requested text attributes for scalar, wide, and clipped cells, including dimmed disabled heatmap swatches.
- Recording trimming keeps a final frame that shares an output event with the alternate-screen exit.

## [0.1.17] - 2026-10-30

### Added

- `Dialog` widget, behind the `dialog` feature: `alert`, `confirm`, and `prompt` dialogs drawn as a centred titled panel over a faded screen, with the message wrapped inside, a one-line text field for prompts, right-aligned buttons, custom labels, and a `destructive` confirm button. `DialogState` opens a dialog with the focus id to restore, keeps Tab and Shift+Tab inside it, and reports `Confirmed` or `Cancelled` with that id from Enter, Escape, or a click found with `Dialog::control_at`. A built dialog draws without allocating.

- `DatePicker` widget, behind the `date-picker` feature: a fixed-size month grid with a cursor, a chosen date or range (filled ends with a band between), `min` and `max` bounds that dim days and arrows, a today marker, Monday or Sunday weeks, `shift_days`, `shift_months`, and `clamped` for moving the cursor, and `prev_area`, `next_area`, and `date_at` for hit testing. `Date` now implements `Ord`.

- Default-on `pixel-barchart` rendering for `BarChart`: native antialiased vertical and horizontal fills with real labels and value text, preserved group layout and styles, and exact cell fallback. The `pixel_bar_chart` example shares the existing preview scenes in equal-size Cells/Pixels panes and can switch the right pane to cells and back.
- Default-on `pixel-canvas` rendering for `Canvas`: antialiased native geometry with exact cell fallback, one paint callback, preserved custom-shape resolution, native circles and filled marker footprints, and real text labels. The `pixel_canvas` example keeps equal-size, same-tick Braille and pixel views of all six scenes and can switch the right pane to cells and back.

- Default-on `pixel-chart` rendering for `Chart`: antialiased lines, scatter points, bars, and legend swatches with the original cell fallback. `ImageSink::submit_raster` manages frame-ordered raster identities and revisions; the interactive `pixel_chart` example keeps Braille twins beside matching pixels and includes Saturation CPU/memory.

- `scripts/record-pixels.sh` records a real Kitty window with ffmpeg, preserving graphics in lossless video, PNG, and animated WebP. The Image example switches Contain and Cover with `f`; its full-resolution source is sent through the actual image presenter.

### Changed

- The README Image recording and site gallery show native Kitty image pixels from a real framebuffer capture, replacing the text-recorder half-block preview. The full-resolution NASA source switches Contain and Cover.

### Fixed

- Kitty image uploads complete before the runtime clears cell fallbacks or changes graph labels, preventing stale plots and misplaced legend swatches when switching charts.

- Native graph rendering retains the cell renderer for reversed background colors, avoiding an unswapped pixel backdrop.

## [0.1.16] - 2026-10-30

### Added

- `PixelPieChart`, behind the default `pixel-pie-chart` feature: antialiased pies and donuts with a cached tiny-skia raster and automatic Braille fallback. The shared image presenter adds measured cell pixels, conservative iTerm2 inline-image and Sixel selection, and repainting for moved or removed immediate images. The new interactive `pixel_pie_chart` example uses the same widget path as applications.

- A quickstart in `docs/getting-started.md` for the current preview: the crate names, a first app under 30 lines, how to run it from this repository (the crates are not on crates.io yet), and where to go next. Six copy-paste templates under `examples/templates/` (a minimal app, a list, a form, a live dashboard, a popover, and a layout skeleton) are registered as examples, indexed from the examples list and the quickstart, and shown with a capture of each on the site. The dashboard sparkline uses an uneven traffic sample.
- `Menu`, `MenuItem`, `MenuState`, and `MenuEvent`, behind the opt-in `nested-menu` feature, with keyboard navigation, cascading submenus, disabled items, and queued leaf actions styled with Graphite tokens.
- `DiffView` widget and `Diff::parse`, behind the `diff-view` feature: a unified diff parsed into hunks and drawn with hunk headers, line numbers, added and removed colors, and the changed part of paired lines inverted, in a unified or side-by-side layout with scrolling and row counts for an app's own scrollbar.
- `ComboBox` widget, behind the `combo-box` feature: a text field with a drop-down list of the options that match what was typed (smart case, every term), the matched part highlighted, an active row the app moves, scrolling to keep it in view, a "No matches" row, and `field_area`, `list_area`, and `option_at` for hit testing.
- `PieChart` widget, behind the `pie-chart` feature: pie and donut charts of labelled slices drawn with half-block, quadrant, sextant, or braille sub-cell glyphs (two slice colors per cell where slices meet), a legend with whole percentages that add up to 100, a start angle, a reveal sweep with a track for animated intros, a pulled-out highlight, center text and a caption for donuts, a cell aspect setting, `slice_at` for hit testing, slice colors from theme tokens kept apart from each other and from the surfaces (also under a 16-color profile), and widget states.
- `LogView` widget and `LogBuffer` ring buffer, behind the `log-view` feature: log lines with a level-colored label, a target column, and a time label, filtered by minimum level, target prefix, and a smart-case text query with the match highlighted, following the newest entry or scrolled back, with `matching`, `max_scroll`, and per-level counts for an app's own scrollbar and header.
- `Popover` widget, behind the `popover` feature: a titled panel beside an anchor rectangle that never covers it, with the same flipping and sliding placement as `Tooltip`, no backdrop or focus trap, `area` for hit testing, and `PopoverState::click` for opening from the anchor, staying open for clicks inside and closing on clicks outside or Escape.
- `HexViewer` widget, behind the `hex-viewer` feature: a hex dump with offset, hex and ASCII columns, a cursor and selection kept in `HexViewerState`, row and page moves that keep the cursor on screen, wheel scrolling, `byte_at` for mouse hit testing, an optional column header, a base offset for windows into larger files, byte-kind colors from theme tokens, and widget states.

### Changed

- Pixel rendering and the runtime image presenter are enabled by default. `PixelPieChart::pixels(false)` and `RunOptions::pixels(false)` explicitly select cell fallbacks; existing Braille/text charts remain available.

- The PieChart demo shows only the braille pie of requests by region, with a regions table and a request trend; the block-glyph storage donut is gone.
- The `log-view` benchmark case now draws its reference rows bottom-aligned with bold warn and error labels, the way `LogView` does.
- A titled `Popup` draws its title without copying it, so rendering a titled `Popup` no longer allocates.

### Fixed

- Turning on `nested-menu` (and so `all-widgets`) no longer switches `Theme::builtin` to the Graphite palette. A new `lunatui-theme` feature, `graphite-extensions`, adds the extra Graphite tokens over the default palette, and `nested-menu` uses it; `graphite-tokens` still selects the full Graphite palette.

## [0.1.15] - 2026-10-28

### Added

- `ProgressBar` widget, behind the `progress` feature: a bar of eighth blocks that is determinate (`ratio`), stacked in accent, ok, warn, or fail segments (`segment`), or indeterminate (a block bouncing along the track), with an optional label and percentage, widget states, and `percent` and `track_area` for the numbers and cells.
- `Accordion` widget, behind the `accordion` feature: collapsible sections with a caret, title, and badge per header, body rectangles for the caller's content, a per-section reveal fraction for animated opening and closing, `layout` for hit testing, `step` for tab-order focus, and widget states.
- `lunatui-widgets` gets an `all-widgets` feature that turns on every widget needing no extra dependency, so test and example setups no longer list each widget.
- `SearchBox` widget, behind the `search-box` feature: a one-row search field with a prompt, placeholder, caret, match count, and clear button, plus `filter` (smart case, every term must match, highlight ranges), `step`, and `put_highlighted` for filtering and drawing a list.
- `NumberInput` widget, behind the `number-input` feature: a spin box with minus and plus buttons, a range, a step, decimals, a prefix and suffix, and a text-editing display with a caret, plus `nudge`, `parse`, `accepts`, and `format` rules and button and field areas for hit testing.
- `Slider` widget, behind the `slider` feature: a one-row slider for a single value or a range, with half-cell track precision, an optional knob, a label and value text, step snapping, `value_at` for clicks and drags, `nudge` for the keyboard, and `track_area` and `thumb_areas` for hit testing.
- `Tooltip` widget, behind the `tooltip` feature: a short hint beside an anchor rectangle that never covers it, opening on a chosen side and flipping or sliding to stay inside the area, with text wrapped to a maximum width, theme-token colors, `area` for hit testing, and `TooltipState` for the hover delay and dismissal with caller-supplied time.
- `Form` container, behind the `form` feature: labelled fields with a label column, an input area for the caller's own widget, and a message row; required markers, dim hints, and fail-colored validation messages from theme tokens; `layout` for drawing and hit testing; `step` for tab-order focus that wraps and skips disabled fields; and `check_required`, `is_valid`, and `first_error` for validation.
- `Popup` and `ScrollView` containers in `lunatui-widgets`, behind the opt-in `popup` and `scroll-view` features. `Popup` is a titled, bordered panel on `Overlay`: centred, at a point, or anchored beside a rectangle (flipping when there is no room), draggable through `PopupState`, with a backdrop that fades what is behind toward the surface. `ScrollView` draws a widget into an offscreen grid larger than the screen and shows part of it, with vertical and horizontal scrollbars and `ScrollViewState` for scrolling and paging. Both take their colors from theme tokens and the `WidgetState`. `Grid::blit` (opt-in `blit` feature in `lunatui-core`) copies a region between grids, and `Scrollbar::horizontal` comes with `scroll-view`.

### Changed

- `Block` draws its titles without allocating on each render; a titled block renders exactly as before.

### Fixed

- The `lunatui-widgets` README now lists `progress` among the features that forward `widget-state`, matching the feature list.

## [0.1.14] - 2026-10-28

### Added

- `Spinner::glyph` returns the glyph a spinner draws at its frame, for use inside text such as a table cell.
- `RadioGroup` widget, behind the `radio` feature: single-choice options drawn as `◉`/`○` one per row or side by side, with focus, per-option and whole-group disabling, theme-token colors, `option_areas` for hit testing, and `step` for keyboard movement that wraps and skips disabled options.
- `Toggle` widget, behind the `toggle` feature: an on/off switch with an optional label and a configurable track width, painted from theme tokens for the normal, focused, and disabled states, with `hit_area` for hit testing.
- `Context::marker` lets a Canvas paint closure switch markers for straight guides and outlines.
- `TabsDrag` turns pointer press, drag, and release over the regions from `Tabs::tab_areas` into a `TabMove` that reorders tabs: dropping on another tab moves the dragged tab there, a press that stays on its own tab is a click, and leaving the strip or `cancel` drops nothing. `TabMove::apply` reorders a `Vec` and `TabMove::selection` keeps the selection on the same tab.
- `KeyHintBar`, behind the `key-hints` feature, renders the first registered shortcut for each command in the active `Keymap`.
- `kitty_image` demonstrates a sharp 1920×1920 NASA Blue Marble image through Kitty graphics at native source resolution, with cell fallback elsewhere; the image is credited in `NOTICE`.
- `List::highlight_symbol`, `List::icons`, and `List::marks` add a selection marker, a styled icon before each item, and a right-aligned mark per row.

### Changed

- Canvas Braille lines use a thin, centered sub-cell raster, and the Canvas demo shows six scenes with thin lines.
- `List` clears every row of its area and paints the selected row's highlight across the full width.

### Fixed

- Kitty graphics detection sends a valid one-pixel query and recognizes its `i=31;OK` response, enabling the pixel presenter instead of falling back to cells.

## [0.1.13] - 2026-10-28

### Added

- `Breadcrumbs` widget: a one-row path of segments with a separator, styles for the segments, the last segment, the separators, and a hovered segment. A path wider than the area collapses its middle to `…`, keeping the first segment and as many of the last as fit. `Breadcrumbs::segment_areas` reports where each shown segment sits, for `HitMap`.
- `SplitTree` for resizable, nestable split panes with a zoomed pane: `split` and `close` change the tree, `layout` gives every pane's cells and every divider's line, `SplitDrag` resizes a divider cell by cell from pointer events (stopping at minimum sizes, with cancel), and `SplitLayout::render_dividers` draws the lines.
- `ToastStack` widget, behind the `toast` feature: timed toasts scoped to a pane (boxed, stacked up from the pane's bottom-right corner) or to the status rows (one line each), with `ToastKind` colors from theme tokens. The caller supplies the time, so expiry follows a virtual clock exactly; `placements` gives each shown toast's rectangle and layer so clicks can be routed through `HitMap`, with newer toasts above older ones and status toasts above pane toasts.
- `Canvas` widget, behind the `canvas` feature: a paint closure draws `Line`, `Rectangle`, `Circle`, and `Points` shapes or its own `Shape` through a `Painter`, in layers, with text labels, clipped to the `x_bounds` and `y_bounds`, and follows `WidgetState` and an optional background style. `Marker` gains `Quadrant` and `Sextant`, and `Chart` draws with them too.
- `Chart` widget, behind the `chart` feature, with `Dataset`, `Axis`, `GraphType` (scatter, line, bar), `Marker` (braille, half block, dot, block), and `LegendPosition`. Axes carry bounds, labels, and titles; a legend lists named datasets and is hidden when it would take more than half the plot, which `hidden_legend_constraints` changes. Series colors cycle through theme tokens and the axes follow `WidgetState`.
- `Tabs::tab_areas` and `List::row_areas` report where each visible tab or row sits in an area, and `HitMap::push_indexed` with `HitId::index_in` registers those regions as a group and maps a click back to the item index, so what is drawn is what a click reaches. Z-order follows the `HitMap`: a higher layer over the widget takes the click, and a later registration wins at the same layer.
- `Gauge::sub_cell` draws the fractional end of the fill as a left eighth block, and `Gauge::track_style` styles the unfilled cells.
- A `LineGauge` widget behind the off-by-default `line-gauge` feature: a one-row `━`/`─` progress line with filled and unfilled styles.
- `StatusBar::left` and `StatusBar::right` draw styled segments from each edge over a row filled with the bar style.
- `Table` gains a header row, per-column styles and alignments, per-cell styles through the new `CellStyle` trait, a highlight symbol, an odd-row style, and a row gap.
- `BarChart` widget, behind the `barchart` feature, with `Bar`, `BarGroup`, and `BarDirection`. It draws vertical or horizontal bars with eighth-block ends, bar width, bar gap and group gap, labels, and value text on or beside the bar. Without a style, bars take theme tokens for the `WidgetState`.
- `MarkdownView` widget, behind the `markdown` feature: it draws a parsed Markdown `Document` wrapped to the area's width, with headings and rules, lists and task items, block quotes, code blocks, boxed tables, and styled inline text, scrolls by rows, reports its `content_height` for a scrollbar, and follows `WidgetState` and an optional background style.
- An `Image` widget, behind the opt-in `image` feature, with bounded PNG, JPEG, GIF, and WebP decoding under `image-decode`, a half-block fallback, and optional Kitty pixel presentation under `image-presenter`.

### Changed

- The `Table` highlight style now covers the selected row's full width, gaps included.
- `Table` clears every row of its area, including rows below the last data row, so a re-render leaves no stale rows.
- The MarkdownView README demo is recorded at 2x as a lossless animated WebP, and `scripts/record-showcase.sh` now records at 2x and writes WebP.

### Fixed

- `StatusBar` fills its whole row with the bar style before drawing, so shorter text or a text-only render no longer leaves the previous status behind.
- `lunatui-widgets` builds with no features enabled; `Table` styling no longer depends on a widget feature being on.
- A focused `Image` draws its focus ring over the background already in its area instead of the terminal default.

## [0.1.12] - 2026-10-27

### Added
- `Layout::limits` and `aspect_fit` in `lunatui-layout`, behind the opt-in `size-limits` feature: each segment can have a floor and a cap (`Limit::at_least`, `at_most`, `between`) so panes keep a usable size on resize, and cells a capped segment cannot take go to the other growing segments. `aspect_fit` returns the largest rectangle of a given shape inside an area, centred.
- `Layout::split_wrapped` in `lunatui-layout`, behind the opt-in `flex-wrap` feature: segments that do not fit move onto the next line (or column), each line is split with the layout's flex and spacing, and one `Constraint` sizes every line. `Layout::gap` sets the spacing between segments and between lines in one call.
- Named spinner presets on the existing `Spinner`: dots, line, arc, bounce, pulse, moon, ring, bars, quadrant, and half-moon. Each preset has its own frames and interval. `Spinner::preset` selects one. The default spinner is unchanged, and the caller still supplies the frame index. The example is a production deploy board.
- `lunatui_text::markdown`, behind the `markdown` feature: a Markdown parser that follows CommonMark 0.31.2 and adds GFM tables, strikethrough, task lists, and bare autolinks. It returns a syntax tree (`Document`, `Block`, `Inline`), does no rendering or I/O, and runs in time linear in the input size.
- `BigTextFont::FiveBySeven`, a compact 5×7 clock font for the digits `0`–`9` and `:`, drawn with full blocks.
- A CI guard for the site widget gallery: `scripts/check-gallery-real-output.sh` fails when a site capture example writes cells after a widget renders, and `lunatui/tests/site_gallery_repro.rs` re-renders each scene and compares it, and its committed PNG, with a recorded manifest.
- `CONTRIBUTING.md` and a pull request template carry the rule that demos show real widget output only.
- `Block::title_inset` keeps border cells between the left corner and a left-aligned title, and `Block::title_at` adds a title with its own position, alignment, and style.
- `Tabs::boxed` draws the selected tab in a rounded box that opens into a divider line, `Tabs::join_parent_border` joins that divider to a parent block's side borders, and `Tabs::indent` sets the space before the first tab.
- `TextInput::field_style`, `TextInput::padding`, and `TextInput::show_cursor` style the cells inside the field, inset the text, and hide the cursor of an unfocused field.
- `Monthly::weekend_style` styles Saturdays and Sundays under event styles, and `Monthly::selected_style` styles the selected day as a chip that covers the blank cell on each side.

### Changed

- The website gallery shows the full-screen Calendar, BigText, Sparkline, Spinner, and TextInput recordings. The README recordings for Calendar, BigText, and Sparkline are those same clips.

### Fixed

- The PTY integration tests for `lunatui` and `lunatui-test` carry their crate docs on Windows, where the tests are compiled out, so `missing_docs` no longer fails the Windows build.
- The website hero sky no longer drifts side to side; the sky image is static.
- `RenderCx::put_str` keeps text attributes such as bold, so widgets given a bold style now draw bold text.

## [0.1.11] - 2026-10-27

### Added

- The Lunatui website, a static page under `site/` with a widget gallery, benchmark results, and documentation links.
- Added twelve opt-in Graphite semantic tokens and semantic ANSI-16 palette mappings.

### Changed

- CI deploys the website to Cloudflare Pages and runs the Graphite token tests.
- The README names the porting guide "Migration guide".
- The calendar gallery walks from the branch cut into the next month and ends on the on-call drill. The agenda and the week list fill the screen. The clip opens on the schedule.
- Widget recordings pad the side-by-side frame so an odd height still encodes.
- `RenderCx::profile(profile)` is replaced by prepared palettes: create a palette with `theme.prepare(profile)` when the theme or profile changes, then pass it to `RenderCx::palette(&palette)`. This avoids downsampling tokens during widget rendering.
- The opt-in `graphite-tokens` feature changes the built-in light/dark palettes and the bundled `prismattyc` variants to canonical Graphite colors. Existing token ids 0–7 stay stable; twelve new ids are available when the feature is enabled. Cargo feature unification means enabling the feature through any dependency exposes the new variants across that build. `Token::COUNT` is therefore 8 or 20 according to the unified feature set, and should not be used as a persistent format size. `Token` is non-exhaustive; external matches must include a fallback arm.

## [0.1.10] - 2026-10-27

### Added

- `BigText` widget, behind the `bigtext` feature. An 8×8 bitmap is packed into full blocks (two columns per pixel), half blocks, quadrants, braille, sextants, or octants. Sextants pad one blank pixel row, and sextants and octants pack as quadrants until `subcell_glyphs` is set. An explicit style is painted as given. Without one, letters follow theme tokens for normal, focused, and disabled.

### Changed

- The big text gallery is a cutover board: a live clock, a countdown that reaches zero, ticking metrics, a moving selection, and an error count that turns red while it is hot.
- Big text digits, capitals, and `:.-%` use an 8×8 bitmap derived from Press Start 2P (SIL Open Font License 1.1, `lunatui-widgets/assets/fonts/PressStart2P-OFL.txt`). Other printable ASCII is a hollow box. Full blocks are two columns wide. Sextants pad one blank pixel row. The gallery draws those digits with the square-pixel sizes.

## [0.1.9] - 2026-10-26

### Added

- `Monthly` calendar, behind the `calendar` feature: a Sunday-based month grid with month and weekday headers, surrounding days, event styles, block padding, and theme-token styling for the selected day.
- `Sparkline` widget, behind the `sparkline` feature. Bar heights, direction, max, missing samples, and per-bar styles. Without a style, bars use theme tokens for normal, focused, and disabled, and the latest sample is emphasized. `Baseline::Minimum` lifts the floor to the smallest sample.
- `Grid::put_char` writes one width-1 character, including its text attributes, without grapheme segmentation.

### Changed

- The calendar gallery is a team schedule: a month beside the day's agenda, colored event days, a today highlight, and a selection that walks into the next month.
- The sparkline gallery is a live service board: labeled series, a moving selection, per-row value and min/max, and an error row that turns red over its threshold.

## [0.1.8] - 2026-10-26

### Added

- Add off-default subcell glyph lookup with generated octants, braille, block and ASCII fallbacks, plus eighth-block bar heads.
- Pixel layer in `lunatui-term`, behind the off-by-default `pixel-layer` feature: `PixelMode::from_caps` chooses kitty graphics only when the terminal answered the query and no multiplexer is present, and `PixelLayer` keeps RGBA images on screen with the least traffic (transmit on a new content generation, place again only on a move or depth change, delete when no longer listed). It allocates nothing in steady state; in `Cells` mode it emits nothing so callers draw a cell fallback.
- Optional allocation-free prepared color ramps, shared OKLab conversion and fixed-point compositing in the core, with a solid ANSI fallback.

## [0.1.7] - 2026-10-26

### Changed

- `Grid::fill` and `Grid::set_style` work a row of packed cells at a time and mark the row dirty once, instead of placing and marking every cell: about 30 times faster for `fill` and 13 to 18 times faster for `set_style` on a full 80x24 or 200x60 grid. Wide glyphs cut by an edge of the area keep the previous per-cell handling, and the result is identical.

### Added

- `scripts/record-showcase.sh` records a widget preview as an asciinema cast, a size-capped GIF, and a PNG screenshot for the README gallery.

## [0.1.6] - 2026-10-26

### Changed

- `Grid::put_str` writes printable ASCII straight into the cell words, with no grapheme segmentation or per-cell cluster work, when the target cells are plain one-column cells: about 17 to 19 times faster for a screenful of short strings. Text with other characters, and writes that touch wide glyphs, take the previous path and give the same result.
- README and `docs/performance.md` present lunatui's own dashboard numbers on one machine and one scope, with the method and limits.

### Added

- Motion core in `lunatui-runtime`, behind the off-by-default `motion` feature: the design standard's out-cubic and in-cubic easing curves, the 80, 160 and 240 ms durations with a 300 ms cap, a damped spring with explicit stiffness, damping and mass, an interruptible transition, a frame pacer that drops from 60 to 30 fps after two slow frames, the `LUNATUI_REDUCED_MOTION` policy, and `Scheduler::set_frame_period`.
- Widget recording script `scripts/record-widget.sh` and the `widget_preview` example: a widget case drawn at a fixed frame rate with a chosen size, frame count, fps, color profile and theme, recorded to an MP4 for pull requests and the README gallery.

## [0.1.5] - 2026-10-26

### Changed

- README and `docs/performance.md` compare lunatui and ratatui on the same machine with the same dashboard scene and scope (frame time, bytes, writes, allocations, RSS), replacing figures measured on different machines and over different scopes.
- The terminal encoder no longer allocates per frame once its buffers are warm: diff runs are collected into a reused buffer (new `diff_runs_into` and `collect_runs_in_row_simd_into` in `lunatui-core`) and SGR sequences are written straight into the output buffer. Output is byte-for-byte the same; a dashboard frame makes about half the allocations.

### Added

- Widget parity bench suite: each widget is compared with its ratatui equivalent on identical data at 80x24 and 200x60, in a render-only and a full-frame scope, with a cell-for-cell parity test and a gate in `cargo xtask bench` (frame ratio and allocations) for new widgets. The six existing widgets are tracked, not gated. `docs/DESIGN_STANDARD.md` records the visual and performance standard widgets follow. A shared `WidgetState` (normal, focused, disabled) is available behind the off-by-default `widget-state` feature of `lunatui-widgets`.

## [0.1.4] - 2026-10-25

### Changed

- Terminal encoder emits SGR as a delta: it no longer resets before every color change or re-sends both colors, and only resets when an attribute turns off. The rendered result is the same; a dashboard frame is 12-20% fewer bytes (#100).

### Added

- **Keymap registry:** a keymap registry with shortcut overlay and command palette renderers behind the `keymap` feature, with an example and PTY tests (#90).
- Fair Lunatui vs stock Ratatui dashboard comparison: separate release binaries with the same model and scripted ticks, a report runner (frame time, CPU, RSS, bytes, writes and allocations per frame), and a test that keeps the two scenes identical cell for cell. Run it with `scripts/run-dashboard-fair.sh` (#101).
- **Native protocol discovery:** `lunatui-prismattyc` parses capability 0.4 `native.grid.v1` advertisements behind an off-by-default `NativePolicy::DirectLocal` opt-in. Discovery never activates native ownership; ANSI remains the renderer, with a documented fallback repaint prefix (#94, #96).

### Fixed

- Wrapping with `trim` no longer starts an empty row when a line's trailing whitespace overflows the margin, which shifted every following row by one and showed up as stray fragments in wrapped logs (#101).
- Paint path performance: grapheme width no longer allocates per character, wrapping scans only the rows a `Paragraph` shows and no longer rescans lines per row, ASCII skips Unicode segmentation, and `Grid::set_style` no longer builds a per-row set. Output is unchanged; the dashboard frame is about 15x faster at 80x24 (#99).
- Release notes exclude tag signature blocks, fall back to the selected tagged changelog when the annotation body is empty, and fail before build if no prose is available (#95).
- Release checkout preserves signed annotated tag objects for signature-block checks and release metadata (#92).
- Release publication can recover an existing signed tag through a manual main-branch workflow, with verified source pinning and existing-release protection (#93).

## [0.1.3] - 2026-10-23

### Added

- **In-process grid sink:** `lunatui-prismattyc` gets a public in-process backend that sends packed grids and damage runs to a host renderer without ANSI encoding. Dimension-only changes notify the host even when the cell diff is empty (#84).
- **Lightcycle widget:** `lunatui-widgets` gets a stateless `Lightcycle` widget that draws an eight-way trail through Braille's 2×4 sub-cells, sampled by caller-supplied elapsed time with a configurable cycle period (#85).

### Changed

- **Encoder fast path:** same-style printable ASCII runs skip the per-cell decode. The emitted bytes are unchanged; `Grid::row_bits` is added for the fast path (#76).
- **Release workflow:** a `v*` tag now publishes a GitHub release from hosted runners after the tag is verified and the release text is scanned (#82).
- **Review policy:** behavior-changing PRs must include proof of a build and run in a clean local VM (#86).
- **Public-readiness cleanup:** `REVIEW_POLICY.md` is rewritten as a generic policy, committed local tooling state is removed and git-ignored, and the README quick start uses the `live_dashboard` example (#83).

### Fixed

- Terminal sessions flush each presented frame before returning and propagate flush failures, so buffered output reaches the screen without waiting for another write or writer drop (#88).

## [0.1.2] - 2026-10-20

### Added

- **Paired live dashboard benchmarks:** the `live_dashboard` example gets a paired benchmark for side-by-side comparison, with a PTY test that covers the live dashboard and its comparison (#80).

### Changed

- **SIMD row diff:** `first_mismatch` is vectorized and drives the row-diff path, with scalar fallback and differential tests against the scalar kernel (#73).
- **SIMD printable-ASCII width:** a vectorized fast path for printable-ASCII width, selected at runtime and checked against the scalar kernel with property tests (#72).

### Fixed

- Dashboard benchmark and baseline rendering are corrected, so the paired numbers compare like with like (#80).

## [0.1.1] - 2026-10-17

### Added

- **Ratatui compatibility layer:** `lunatui-ratatui` backend bridge (#62), `RatatuiWidget` / `RatatuiStatefulWidget` bridges (#63), and style/text conversions (#64).
- **Porting guide** rewrite with runnable `port_ratatui_block`, `port_ratatui_paragraph`, and `port_ratatui_list` examples (#65).
- **SIMD dispatch groundwork** with scalar reference kernels; no behavior change in production paths (#66).
- **Diff height-growth** regression test (#67).
- **Benchmark baselines** for ASCII text width (#68) and encoder throughput (#70).
- **Pre-commit `rustfmt`** hook and install scripts (#69).

### Changed

- Vectorized row-diff and ASCII-width kernels (roadmap PRs 48–49) and encoder fast paths (PR 50) remain deferred pending multi-machine performance gates.

## [0.1.0] - 2026-10-16

First usable preview on the roadmap (PR 35): workspace crates at **0.1.0**, Phase 4 widgets, `lunatui-test` styled snapshots and oracle, docs (`getting-started`, `performance`, `porting-from-ratatui`), and README performance table vs ratatui v0.30.2.

### Fixed

- The `gradient` example command is `cargo run --example gradient --features color-profiles`. Each profile step is a swatch painted with SGR foreground and background (`38;2` / `48;2` for truecolor, `38;5` / `48;5` for indexed) instead of hex and palette numbers. `examples/captures/gradient.cast` records that output. The `color-profiles` feature stays off by default.

### Added

- `lunatui_test::styled_snapshot` and `Clock`; widget tests use the public test crate (PR 34).
- Phase 4 widgets: `Paragraph`, `List`, `Table`, chrome widgets, and `Overlay` (`examples/gallery`).
- `lunatui::run()` demo with focus, hit-testing, and motion (`examples/demo`, `app` feature).

- `lunatui_runtime::Input` reads terminal input on a worker thread and coalesces event bursts into frames (PR 21, stacked on #32).
- ADR 0002 (DD-2, `docs/adr/0002-layout-engine.md`): constraint semantics, the closed-form split, the kasuari boundary, ratatui parity, and the plan for memo, `Grid`, `Stack` and `Auto`. The prototype is `layout_prototype` in `lunatui-bench`; `lunatui-layout` stays a stub until PR 14.
- `lunatui_term::Parser` decodes legacy keys, kitty keyboard sequences, SGR and X10 mouse, bracketed paste and focus (PR 20). `fuzz_input_parser` checks that arbitrary bytes stay bounded and are fully consumed. The `keys` example prints a captured key, mouse, paste and focus stream.
- `lunatui_theme::Profile` (feature `color-profiles`, off by default): truecolor, 256, 16, and mono. `downsample` picks the nearest xterm color in `OKLab` (PR 13). The `gradient` example prints one hue ramp in all four profiles when the feature is enabled.
- `lunatui_term::Caps`: environment plus one query batch ending in primary device attributes, including DECRQM for modes 2026 and 2027. Mode 2027 is enabled when the terminal reports it reset. Otherwise `WidthPolicy` is Unicode or ambiguous-wide from the terminal name and locale (PR 12). The `caps` example prints that result in a box.
- `lunatui_test` vt100 oracle: `diff_matches` checks `oracle(old + encode(diff(old, new))) == new`, a differential harness under `lunatui-term/tests/differential/`, and `fuzz_encoder` (PR 11). `hello_box --oracle` prints the oracle result for the demo's two frames. The encoder now places an absolute cursor move on the first cell of every frame, because a later frame cannot assume the cursor is still at the origin.
- `lunatui_term::Session` (Unix): raw mode, alternate screen, synchronized-output wrapping, one `write_all` per frame, and restore on drop or panic (PR 10). `hello_box --session` draws the encoded demo fullscreen and restores the main screen on exit.
- `lunatui_term::Encoder` (v1): pen-state SGR deltas, CUP cursor moves, printing through on the same row, and a crossterm-compatible reset trailer (PR 09). `hello_box --encode` draws the demo through the encoder.
- `lunatui_core::diff_runs` and `ChangedRun`: scalar diff over dirty row spans into contiguous changed-cell runs (PR 08). `hello_box --diff` prints runs between two demo frames.
- Leaf/trunk PR review policy with proof, testing, feature-gating and merge requirements (`REVIEW_POLICY.md`).
- `lunatui_core::Grid` with `put_str`, `fill`, `set_style`, per-row dirty spans and an
  internal styled-snapshot serializer; `hello_box` renders through the grid (PR 07).
- `lunatui_core::Cell`, `Color`, `Attrs`, `Style` and packed `to_bits` / `from_bits`
  (PR 06, ADR 0001). The `cell_dump` example prints sample 128-bit words; `hello_box`
  accepts `--cells` to dump packed cells for its corner glyphs.
- `lunatui_core` grapheme slot types, per-frame `ClusterTable` with ID seeding,
  and cluster-aware `width` / `text_display_width` (PR 05). `hello_box` adds a
  line of ZWJ emoji, VS16 and a flag cluster.
- ADR 0001 (DD-1, `docs/adr/0001-cell-format.md`): the 16-byte cell format,
  with the cell prototype in `lunatui-bench`, the `criterion_cell_prototype`
  bench and the `cell_prototype` example as evidence.
- `lunatui_core::char_width` and `lunatui_core::width`: terminal display widths
  from tables generated from Unicode 18.0.0, with `docs/width-policy.md`
  listing every difference from `unicode-width`. `hello_box` now measures
  its lines with them (PR 04).
- `cargo xtask gen-width` generates the Unicode 18.0.0 width tables for
  `lunatui-core`, and `unicode-width` 0.2.2 is a dev-dependency of
  `lunatui-core` for the differential width tests. The `lunatui` facade's
  examples can use `lunatui-core` (PR 04a, #11).
- ratatui baseline scenes (dashboard, log, table, gradient) ported from
  ratatui-perf, with fidelity tests, ratatui rows in the `metrics` bench, a
  `criterion_ratatui` wall-clock bench, and the `ratatui_dashboard` example
  (PR 03).
- `ratatui` 0.30.2 (pinned) as a dependency of `lunatui-bench` and a
  dev-dependency of the `lunatui` facade (for examples), for the ratatui
  baseline scenes in PR 03. Its crates are on the cargo-deny allowlist, and
  Zlib joins the allowed licenses for `foldhash` (#7).
- typos skips `*.cast` capture recordings, which are raw terminal output (#7).
- `cargo xtask check` enforces PRD M14 and M16: the fixed license header, the
  comment ban with its approved exceptions, `///` only on public items, crate
  docs through `include_str!` of a README, the `#[expect]` inventory in
  `docs/lints.md`, and workspace lints in every member (#6).
- Restriction lints: no `#[allow]`, no undocumented `unsafe`, no `unwrap`,
  `expect`, `panic!`, `todo!` or `unimplemented!` (#6).
- cargo-deny dependency allowlist, CODEOWNERS for lint, CI and dependency
  configuration, and a Sign-off workflow (`cargo xtask signoff`) requiring the
  `mb2090-signoff` label (#6).

- PRD rules M14 (no comments: code is the memory), M15 (mistakes become
  lints) and M16 (locked down: conventional and standardized), with
  `docs/conventions.md` and `docs/lints.md`.
- Bench harness crate `lunatui-bench` in `benches/`: a counting allocator, a
  `write()` and byte counter, calibration workloads, criterion and gungraun
  benchmarks, and `cargo xtask bench` to run them (PR 02, #4).
- Frame-time ceiling gate: `cargo xtask bench` fails if any sample of any
  worst-case benchmark exceeds 8 ms (PR 02, #4).
- `cargo run --example hello_box -- --metrics` shows the `write()` calls,
  bytes and allocations spent drawing the box (PR 02, #4).
- Cargo workspace with the eleven crate stubs, CI on Linux, macOS and Windows,
  `cargo deny` and typos checks (PR 01, #3).
- `hello_box` example: a bordered box with text (PR 01, #3).
- PRD, architecture overview and README (#1, #2).

### Changed

- REVIEW_POLICY.md gains a Review exceptions section: docs-only and changelog-only PRs merge on green checks plus the release-text check, a SHIP carries over an unchanged-diff rebase or label change, leaf Windows fixes batch their runtime proof before release, and security, trunk, CI, release and public-API PRs keep a full cross-family review at the exact tip.
- Frame budget: the CI hard gate is a 16 ms maximum on shared runners, and
  the 8 ms maximum is the target, measured on a dedicated machine and reported
  in every Proof section (#6).
- Crate-level docs moved from `//!` comments to per-crate `README.md` files
  included with `include_str!`. Comments other than the license header and
  `// SAFETY:` were removed (#6).
