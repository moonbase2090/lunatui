# MermaidDiagram and MermaidView

A Mermaid flowchart or sequence diagram parsed and laid out once, then drawn into a scrollable area as text.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::MermaidDiagram`, `lunatui_widgets::MermaidView`, `lunatui_widgets::MermaidGlyphs`, `lunatui_widgets::MermaidError` |
| Crate | `lunatui-widgets` |
| Feature | `mermaid` (off by default; part of `all-widgets`) |
| Source | `lunatui-widgets/src/mermaid.rs` |
| Role | none |
| Agent actions | none |
| State | the application owns the scroll offset; the parsed `MermaidDiagram` is kept between frames |
| Checked at | 0.1.51 |

## When to use

Use `MermaidView` to show a diagram that already exists as Mermaid text: a flow, a build pipeline, a request sequence in a doc or a log. It draws a fixed subset of Mermaid and never runs a browser. For a graph you lay out from data with ports, use [`node-graph.md`](node-graph.md). For free drawing, use `Canvas`.

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{MermaidDiagram, MermaidView, Widget};

let diagram = MermaidDiagram::parse("flowchart TD\n  A[Start] --> B(Done)")?;
let size = diagram.size();
MermaidView::new(&diagram)
    .scroll(0, 0)
    .render(Rect::new(0, 0, size.width, size.height), &mut cx);
```

Parse once and keep the `MermaidDiagram`. Drawing it again copies cells.

## Construction

`MermaidDiagram`:

| Method | Effect |
|---|---|
| `parse` | Parses and lays out the source, or returns a `MermaidError`. |
| `size` | The columns and rows the whole diagram takes. |

`MermaidView`:

| Method | Default | Effect |
|---|---|---|
| `new` | scroll `(0, 0)`, `MermaidGlyphs::Unicode`, `Normal` | A view of the diagram from its top-left corner. |
| `scroll` | `(0, 0)` | The column and row of the diagram drawn at the area's top-left cell, held inside the diagram. |
| `glyphs` | `MermaidGlyphs::Unicode` | `Unicode` uses box-drawing lines, rounded corners and `▶◀▲▼`. `Ascii` uses `-`, `|`, `+` and `> < ^ v`. |
| `background` | primary text on `Surface0` | The style every cell starts from, such as a panel background. |
| `state` | `WidgetState::Normal` | `Disabled` dims every cell. |
| `max_scroll` | | The largest column and row that still fill an area. |

`MermaidError` has `line`, the 1-based source line of the problem, and `message`, a short description. It is `non_exhaustive`, as is `MermaidGlyphs`.

### Supported syntax

| Kind | Supported |
|---|---|
| `flowchart` and `graph` | Directions `TD`, `TB`, `BT`, `LR` and `RL`. Node shapes `[ ]`, `( )`, `([ ])`, `{ }` and `(( ))`. Links `-->`, `---`, `-.->` and `==>`, with `\|text\|` or `-- text -->` labels, and chains. |
| `sequenceDiagram` | Participants, actors, aliases, the eight message arrows, notes, `autonumber`, and `loop`, `alt` with `else`, and `opt` frames. |
| Ignored | `style`, `classDef`, `class`, `linkStyle` and `click` lines. `%%` starts a comment outside quotes. |
| Rejected | Everything else, such as `subgraph`, with the line number. |

The source is untrusted: at most 64 KiB, at most 256 nodes, links, participants and messages, frames nested at most 8 deep, and a diagram of at most a million cells.

## Appearance and states

Node fills sit on `Surface1`, the ground is `Surface0` and text is `TextPrimary`. Node borders and frame tags are `Accent`, edges and labels are `TextMuted`, lifelines and frame borders are `Border`, notes are `Warn` and failed messages are `Fail`. `Disabled` dims every cell. A `background` style replaces the default ground.

## Layout

The diagram keeps its natural size, which `size` and `measure` report; `measure` is clamped to the available size. When the area is smaller, the part outside it is clipped, and `scroll` chooses the top-left cell, held so the view never shows empty space past the far edges. A larger area leaves the rest as background. A wide character cut by the edge is blanked. Wide characters take two columns, and a joined emoji is never drawn in halves.

## Input and state

`MermaidView` takes no events. The application keeps the scroll offset, moves it on its own keys, and clamps it with `max_scroll`. Parse the source again only when it changes.

## Named control and agent

`MermaidView` has no accessibility role and no agent action. An agent reads the source text from the application. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Node shapes | Each draws its own shape. | `lunatui-widgets/tests/mermaid.rs::draws_each_node_shape` |
| Bare id | A rectangle labeled with the id. | `lunatui-widgets/tests/mermaid.rs::a_bare_id_is_a_rectangle_labeled_with_the_id` |
| Quoted labels | Keep brackets and commas. | `lunatui-widgets/tests/mermaid.rs::quoted_labels_keep_brackets_and_commas` |
| Edge kinds | Each draws its own line. | `lunatui-widgets/tests/mermaid.rs::draws_each_edge_kind_left_to_right` |
| Edge labels | Sit beside the line in both syntaxes. | `lunatui-widgets/tests/mermaid.rs::edge_labels_sit_beside_the_line_in_both_syntaxes` |
| Chains | Declare every link in one statement. | `lunatui-widgets/tests/mermaid.rs::a_chain_declares_every_link_in_one_statement` |
| Cycle | The back edge points at its target. | `lunatui-widgets/tests/mermaid.rs::a_cycle_draws_the_back_edge_pointing_at_its_original_target` |
| Self loop | Marks the node. | `lunatui-widgets/tests/mermaid.rs::a_self_loop_marks_the_node` |
| Directions | All five. | `lunatui-widgets/tests/mermaid.rs::all_five_directions` |
| Comments and style lines | Skipped. | `lunatui-widgets/tests/mermaid.rs::comments_style_lines_and_semicolons_are_skipped` |
| Comment marker in quotes | Is text. | `lunatui-widgets/tests/mermaid.rs::a_comment_marker_inside_quotes_is_text` |
| Wide characters | Take two columns. | `lunatui-widgets/tests/mermaid.rs::wide_characters_take_two_columns` |
| Sequence arrows | All eight styles. | `lunatui-widgets/tests/mermaid.rs::sequence_messages_in_all_eight_arrow_styles` |
| Autonumber | Prefixes each message. | `lunatui-widgets/tests/mermaid.rs::autonumber_prefixes_each_message` |
| Notes | Left, right and over participants. | `lunatui-widgets/tests/mermaid.rs::notes_sit_left_right_and_over_participants` |
| Frames | Nest with labeled borders and an else divider. | `lunatui-widgets/tests/mermaid.rs::frames_nest_with_labeled_borders_and_an_else_divider` |
| Malformed flowchart | Rejected with a line number. | `lunatui-widgets/tests/mermaid.rs::rejects_malformed_flowcharts_with_a_line_number` |
| Unsupported shapes and links | Rejected with a line number. | `lunatui-widgets/tests/mermaid.rs::rejects_unsupported_node_shapes_and_links_with_a_line_number` |
| Source size | Capped at 64 KiB. | `lunatui-widgets/tests/mermaid.rs::caps_the_size_of_the_source` |
| Node and link count | Capped at 256. | `lunatui-widgets/tests/mermaid.rs::caps_nodes_and_links_at_256` |
| Participants, messages, notes, frame depth | Capped. | `lunatui-widgets/tests/mermaid.rs::caps_participants_messages_notes_and_frame_depth` |
| A very large drawing | Refused past a million cells. | `lunatui-widgets/tests/mermaid.rs::refuses_a_diagram_that_would_draw_past_a_million_cells` |
| `size` | Reports the whole diagram. | `lunatui-widgets/tests/mermaid.rs::size_reports_the_whole_diagram` |
| `measure` | The natural size clamped to the space. | `lunatui-widgets/tests/mermaid.rs::measure_is_the_natural_size_clamped_to_the_space` |
| Small area | Clips. | `lunatui-widgets/tests/mermaid.rs::clips_to_a_smaller_area` |
| Scrolling | Moves by columns and rows, and stops at the far edges. | `lunatui-widgets/tests/mermaid.rs::scrolling_stops_at_the_far_edges` |
| Empty area | Draws nothing. | `lunatui-widgets/tests/mermaid.rs::an_empty_area_draws_nothing` |
| ASCII glyphs | Replace box drawing. | `lunatui-widgets/tests/mermaid.rs::ascii_glyphs_replace_box_drawing` |
| Colors | Come from theme tokens. | `lunatui-widgets/tests/mermaid.rs::colors_come_from_theme_tokens` |
| Background | Replaces the default ground. | `lunatui-widgets/tests/mermaid.rs::the_background_style_replaces_the_default_ground` |
| Disabled | Dims every cell. | `lunatui-widgets/tests/mermaid.rs::disabled_dims_every_cell` |
| Drawing twice | Gives the same cells. | `lunatui-widgets/tests/mermaid.rs::drawing_twice_gives_the_same_cells` |
| Random input | Never panics. | `lunatui-widgets/tests/mermaid.rs::random_input_never_panics` |
| Combining marks and emoji | Keep their graphemes and widths. | `lunatui-widgets/tests/mermaid.rs::combining_marks_and_joined_emoji_keep_their_graphemes_and_widths` |
| Agent reads the diagram | No role or action exists for it. | `no test yet` |

## Related

- [`node-graph.md`](node-graph.md): a graph laid out from data.
- `Canvas`: free drawing.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/mermaid.rs::draws_each_node_shape`
- `lunatui-widgets/tests/mermaid.rs::sequence_messages_in_all_eight_arrow_styles`
- `lunatui-widgets/tests/mermaid.rs::scrolling_stops_at_the_far_edges`
