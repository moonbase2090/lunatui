# NodeGraph

A directed acyclic graph of boxes with input and output ports, laid out in columns and joined by routed lines, shown through a scrollable view.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::NodeGraph`, `lunatui_widgets::NodeGraphView`, `lunatui_widgets::GraphNode`, `lunatui_widgets::NodeConnection`, `lunatui_widgets::NodeGraphError` |
| Crate | `lunatui-widgets` |
| Feature | `node-graph` (on by default, because the default feature `pixel-node-graph` enables it; part of `all-widgets`); `pixel-node-graph` adds antialiased borders and connections |
| Source | `lunatui-widgets/src/node_graph.rs`, `lunatui-widgets/src/node_graph/view.rs` |
| Role | none |
| Agent actions | none |
| State | the application owns the selected node and the scroll offset |
| Checked at | 0.1.49 |

## When to use

Use `NodeGraph` for a pipeline, a build graph or a data flow where boxes have ports and the arrows should not cross the boxes. The layout is automatic: you give the nodes and the connections. For a diagram written as text, use [`mermaid.md`](mermaid.md). For free drawing, use `Canvas`. For a hierarchy, use `Tree`.

## Quick start

```rust,ignore
use lunatui_core::{Rect, Size};
use lunatui_widgets::{GraphNode, NodeConnection, NodeGraph, Widget};

let nodes = [
    GraphNode::new("Source", Size::new(12, 4)),
    GraphNode::new("Build", Size::new(12, 4)).body("24 checks passed"),
];
let edges = [NodeConnection::new(0, 0, 1, 0)];
let graph = NodeGraph::new(&nodes, &edges)?;

graph
    .view()
    .selected(Some(1))
    .scroll(0, 0)
    .render(Rect::new(0, 0, 40, 10), &mut cx);
```

## Construction

`NodeGraph::new` takes the nodes and the connections and returns a `Result<NodeGraph, NodeGraphError>`. Layout and text segmentation happen once, so build the graph again only when its data changes.

| Type and method | Effect |
|---|---|
| `GraphNode::new` | A node with a title and a requested outer size, including its border. Each dimension is at least three cells. |
| `GraphNode::body` | Text inside the border. Lines and wide graphemes are cut to the interior. |
| `NodeConnection::new` | Joins an output port of one node to an input port of another by node index and zero-based interior row. |
| `NodeGraph::new` | Validates and lays out the graph. An empty graph is valid and has zero size. |
| `NodeGraph::size` | The full drawing size, including one cell of routing space around the nodes. |
| `NodeGraph::node_area` | A node's outer rectangle in graph coordinates, or `None`. |
| `NodeGraph::view` | A `NodeGraphView` over the graph. |

`NodeGraphView`:

| Method | Default | Effect |
|---|---|---|
| `selected` | none | Highlights a node's border and title. An index that does not exist selects nothing. |
| `scroll` | `(0, 0)` | The offset in graph cells, clamped to the visible extent when drawn. |
| `state` | `WidgetState::Normal` | `Disabled` dims the view, hides the selection and refuses hits. |
| `highlight_style` | focus ring, bold | Replaces the selected border style, for example with an eased color. |
| `max_scroll` | | The largest offset that still fills the area. |
| `node_at` | | The node under a cell after scrolling, or `None`. |

`NodeGraphError` is `non_exhaustive`: `InvalidNode` (an endpoint is outside the slice), `InvalidPort` (a port row is outside the interior), `Cycle` (including a self-connection), `TooLarge` and `NoRoute`.

## Appearance and states

Nodes are bordered boxes on the `Surface1` token with the title in the border; the ground is `Surface0`. Borders and titles are `TextMuted`, body text is `TextPrimary` and connections are `Accent`. A selected node's border and title use the `FocusRing` token in bold, or `highlight_style`. A disabled view is dimmed and shows no selection. With `pixel-node-graph` and a measured image presenter, borders and connections are antialiased geometry under the text; labels stay in cells. The cell drawing is used when the presenter declines, the target is unsupported or too big, or a border has its own background.

## Layout

Nodes are packed into columns from inputs on the left to outputs on the right. Incoming connections are ordered by their input port. Orthogonal routes avoid node interiors and may detour around nodes in the way. The graph is accepted with at most 256 nodes, 2048 connections, 262144 cells and 64 KiB of labels, and a routing budget; otherwise `new` returns `TooLarge`. When no route avoids the nodes it returns `NoRoute`. The view fills its area with the ground color and draws the part of the graph that is scrolled into it. `measure` returns the graph's size clamped to the available size.

## Input and state

`NodeGraphView` takes no events. The application keeps the selected node and the scroll offset, moves them on its own keys, uses `max_scroll` to clamp the offset, and uses `node_at` to turn a click into a node. It builds the view again each frame; the `NodeGraph` itself stays until the data changes.

## Named control and agent

`NodeGraph` has no accessibility role and no agent action. An application that wants an agent to pick a node exposes the nodes through its own controls. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Drawing | Real borders, labels, ports and a connected route. | `lunatui-widgets/tests/node_graph.rs::draws_real_borders_labels_ports_and_a_connected_route` |
| Fan in | Ordered by input port. | `lunatui-widgets/tests/node_graph.rs::orders_fan_in_by_input_port` |
| Invalid input | Missing nodes, bad ports, cycles and excessive extents are rejected. | `lunatui-widgets/tests/node_graph.rs::rejects_missing_nodes_invalid_ports_cycles_and_excessive_extents` |
| Wide labels and scrolling | Clipped; cells outside a scrolled viewport are kept. | `lunatui-widgets/tests/node_graph.rs::clips_wide_labels_and_preserves_cells_outside_a_scrolled_viewport` |
| Selection and disabled | Resolve the current theme. | `lunatui-widgets/tests/node_graph.rs::selection_and_disabled_state_resolve_the_current_theme` |
| Empty graph or zero-size view | Supported. | `lunatui-widgets/tests/node_graph.rs::empty_and_zero_sized_viewports_are_supported` |
| Bend | Routes without covering node contents. | `lunatui-widgets/tests/node_graph.rs::routes_a_bend_without_covering_node_contents` |
| Hit testing | Accounts for the viewport origin and scroll; disabled refuses hits. | `lunatui-widgets/tests/node_graph.rs::hit_testing_accounts_for_viewport_origin_scroll_and_disabled_state` |
| Long connection | Detours around an intermediate node. | `lunatui-widgets/tests/node_graph.rs::a_long_connection_detours_around_an_intermediate_node` |
| Wide cluster at the edge | Clipped. | `lunatui-widgets/tests/node_graph.rs::clips_a_wide_cluster_that_straddles_the_node_interior` |
| Native geometry | Antialiased borders and connections under real cell labels. | `lunatui-widgets/tests/pixel_node_graph.rs::submits_antialiased_native_geometry_under_real_cell_labels` |
| Declined or oversized target | The exact cell output. | `lunatui-widgets/tests/pixel_node_graph.rs::unsupported_declined_and_oversized_targets_keep_exact_cell_output` |
| Custom border backgrounds | Use cells. | `lunatui-widgets/tests/pixel_node_graph.rs::custom_border_backgrounds_use_cells` |
| Agent picks a node | No role or action exists for it. | `no test yet` |

## Related

- [`mermaid.md`](mermaid.md): a diagram from text.
- `Canvas`: free drawing.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/node_graph.rs::draws_real_borders_labels_ports_and_a_connected_route`
- `lunatui-widgets/tests/node_graph.rs::hit_testing_accounts_for_viewport_origin_scroll_and_disabled_state`
- `lunatui-widgets/tests/pixel_node_graph.rs::submits_antialiased_native_geometry_under_real_cell_labels`
