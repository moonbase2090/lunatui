# Gallery recording sources

The gallery uses recordings from the [v0.1.44 release](https://github.com/moonbase2090/lunatui/tree/v0.1.44). The animations and still frames in `site/assets/media/modes/` are served with the site.

| Gallery entry | Source at the release tag | Preparation |
| --- | --- | --- |
| Form, LogView, Monthly, Accordion, BigText | `docs/media/{form,logs,calendar,accordion,bigtext}.{webp,png}` | The original animations and scaled stills. These widgets draw cells in both modes. |
| ProgressBar, BarChart | `docs/media/{progress-bar,barchart}.webp` | Crop the two panes from the same terminal recording. The left pane draws cells. The right pane demonstrates the widget’s native pixel option. Use its first four frames, before the example toggles it back to cells. |
| Sparkline | `docs/media/sparkline.webp` and `docs/media/graphite-activity-monitor.gif` | Crop the left terminal pane for Cell. For Graphite, take the activity monitor’s detail trace at (800, 192), size 736 × 96 pixels. |
| Activity monitor | `examples/activity_monitor.rs` and `docs/media/graphite-activity-monitor.gif` | Run the release example with an output directory. Render its ten-frame `cells.cast` with `agg --font-size 20 --last-frame-duration 1`. The Graphite animation comes from the release recording of the same scene. |

The mode switch swaps the recording and its caption. The Play recordings control switches between the animation and a still. Visitors who request reduced motion start with still frames.

Each recording's alt text describes its opening frame in words: the visible text, counts and values, so a screen reader or a search can read what the frame shows. The activity monitor frame is 960 pixels wide. On a narrow screen it keeps that width inside a sideways scroller so its text stays readable.

## Chart render modes

The Chart render modes section shows one example in each mode a built-in chart draws today: a line chart for images, sextants and braille, a sparkline for plain eighths, and a pie chart for two-color half blocks, each with one mode forced for the whole run. Each image is a recording of a real terminal that supports that mode. Nothing is drawn over or retouched. A mode gets a tile only once a built-in chart draws it; lumen vector, octants, diagonal wedges and blended eighths have no tile yet.

| Mode | Recorded in |
| --- | --- |
| Kitty graphics | Kitty, and once more under tmux to show the placeholder path |
| Sixel or iTerm2 images | iTerm2, and a Sixel terminal |
| Sextants | A terminal that draws these glyphs itself, so the result doesn't depend on a font |
| Plain eighths, braille, two-color half blocks | The same terminal as sextants |

For each mode:

1. Open the terminal at the size used for every tile, with the site's theme colors.
2. Run the example with that mode forced (`--mode <name>`), and confirm the mode it reports as used is the forced one, not a fallback.
3. Take a still of the first full frame, and a short recording for the animation.
4. Save them as `site/assets/media/chart-modes/<mode>.png` and `<mode>.webp`.

The alt text describes the frame in words: the chart, its values, and how this mode draws them.
