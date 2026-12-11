# ADR 0008: Named controls in the frame hit map

## Usage

Named control metadata is part of `lunatui-runtime/app`, including the default
runtime configuration. No separate accessibility opt-in is needed. The existing
`accessibility` feature remains an alias that enables `app`.

```rust,ignore
hits.push_control(id, area, z,
    ControlMetadata::new("Save", AccessibilityRole::Button)
        .disabled(false).layer(None));
hits.write_accessibility_json(&mut output, focus.focused())?;
```

`lunatui_field::Field` and `Form` register their controls while rendering through
`RenderCx::hit_map`. `NamedControl` wraps other widgets without adding visual
chrome. A visible control label supplies its name. An unlabeled control requires
`.name()`. Empty and whitespace-only names are hard errors, including in release
builds. Input values cannot supply an implicit name.

## Ownership and flow

`HitMap` owns each frame's IDs, rectangles, exact depth and registration order.
Names, roles, disabled state and optional `LayerId` belong to those same records.
Clearing the map clears the semantics. Scroll views and partially clipped list
items translate and clip their records with the corresponding cell blit.
Completely clipped controls are omitted from the rendered frame registry.

`controls()` returns named records. `find_control(role, name, layer)` reports an
ambiguity error if several records match; it never chooses the first duplicate.
Names can repeat across different roles or layers. Disabled controls remain
queryable, but pointer picking cannot activate them or click through them.

`FocusManager` remains the owner of focus. Callers compare each control ID with
`focused()`, and pass that current ID to the exporter. Only enabled controls
belong in an application's focus ring. Layer reachability remains the owning
layer stack's decision; the registry preserves layer identity and depth without
inferring modality.

Raw `push` remains available for geometric routing that is not a named control.
Legacy `push_with_role` annotations can still be exported, but are excluded from
named lookup because they have no accessible name.

## Format and text boundary

The experimental export is a flat version-2 JSON snapshot, not an accessibility
tree or a platform adapter. Each successful write emits one object and a newline:

```json
{"version":2,"regions":[{"id":7,"role":"button","name":"Save","disabled":false,"layer":null,"area":{"x":1,"y":2,"width":8,"height":1},"z":0,"focused":true}]}
```

Control names are permitted application text. This revises the earlier
version-1 restriction that excluded all application text. Input values, help,
validation messages, surrounding prose and widget contents remain excluded.
`ControlMetadata` has no value member. Applications must use a label or a fixed
accessible name, never copy an editable value into the name. Names are escaped
as JSON strings, including quotes, backslashes, control characters and Unicode.

Only annotated regions appear, in registration order. Coordinates are terminal
cells. Direct registrations retain repeated IDs and empty rectangles; export
does not infer hierarchy or visibility. Legacy role-only annotations have
`name: null`, `disabled: false`, and `layer: null`. Version-1 consumers must adopt
the version-2 schema. Writer errors propagate and may leave a partial snapshot.

## Agent snapshot

`Agent::snapshot` reads the same registry and adds what an agent needs to act: the current value,
checked state, selected and invalid flags, and the actions the role takes. These live on
`ControlMetadata` as separate optional facets and are written only by `Snapshot::write_json`.
`write_accessibility_json` ignores them, so the export keeps excluding input values. A secret
field supplies no value to either. `ComboBox` is added to the roles for a closed list of options,
and `MenuItem` for an entry of a menu bar or panel.

## Read state and scrolling

Four roles are added for controls a person reads rather than edits: `Text` (`text`), `Meter`
(`meter`), `Log` (`log`) and `Table` (`table`). `ProgressBar` stays the role of a bar that shows
progress. `Log` and `Table` take `Focus` and a new `Scroll` action; `Text` and `Meter` take
none. `Action::Move(isize)` (`move`) asks a `Tab` to take another position, with the reason `Reorder`. `Action::Scroll(isize)` moves a scrollable control's view by rows and reports the reason
`Navigate` to a change guard, since it moves the view and changes no value.

`ControlMetadata` gains two more agent-only facets next to the value: `range`, a `ControlRange` of
whole-number `min`, `max` and `now`, and `scroll`, a `ScrollPosition` of `offset`, `visible` and
`total` rows. The snapshot writes them as `range` and `scroll`, `null` when absent, and a
`Subscription` compares them. The version-2 export is unchanged apart from the four new role names:
it writes neither facet, and a `Text` control's text is its `value`, which the export never writes.
Both facet types hold their own bounds, so an application cannot report a reading outside its
range or an offset past the last full view. `ScrollPosition` implements `Act` so an application
that keeps its offset in one can apply a request directly.

A fifth role, `List` (`list`), names a scrollable list whose rows are `ListItem` controls. It takes
`Focus` and `Scroll` and carries a `ScrollPosition`, like `Log` and `Table`. A `ListItem` that
reports a checked state also takes `Toggle`, which chooses or clears the row as Space does; a
`ListItem` without one, such as a tree row, keeps `Focus`, `Select` and `Activate`. The version-2
export gains the one role name and still writes no reading, scroll position or checked state.

A sixth role, `Tree` (`tree`), names a scrollable tree whose rows are `ListItem` controls. It takes
`Focus`, `Scroll` and `Toggle` and carries a `ScrollPosition`. Its checked state says whether every
branch is open, and `Toggle` opens every branch or, when all are open, closes them all. A branch
row reports whether it is open as its checked state, as an `Accordion` header does, and so takes
`Toggle` to open or close that one branch. A leaf reports none and takes neither the state nor
`Toggle`. The version-2 export gains the role name and writes no checked state.

A seventh role, `Menu` (`menu`), names a menu bar with its dropdown panels, whose items stay `MenuItem`
controls. It takes `Focus` and a new `Action::Dismiss` (`dismiss`), which closes the menu as Escape
does and reports the reason `Cancel` to a change guard. Its checked state says whether the menu is
open and its value is the open path, so an agent sees which panel shows before it acts. The
version-2 export gains the role name and writes neither the checked state nor the value.

A table viewport that reports a checked state, meaning whether every row is selected, also takes
`Toggle`, which selects every row or drops the range; a read-only `Table` keeps `Focus` and `Scroll`.
Its `range` facet is the cursor row, from zero to the last row, and its value is the span of a range
of two or more rows. `ColumnHeader` (`column_header`) names a table's header cell: it
takes `Focus`, `Activate`, which sorts, and `SetValue`, a width in whole cells. Its value is the width,
its checked state is the sort direction and it is selected while the table is sorted by it. The
version-2 export gains the role name and writes none of these readings.

Two more roles name the parts of a split. `Pane` (`pane`) is one pane: its checked state says whether it
is the zoomed pane, `Toggle` zooms it or leaves zoom, `Close` removes it, and its area is the
cells the pane covers, which is its size. `Splitter` (`splitter`) is the divider between two
panes: its range is the first pane's share in thousandths and `Resize` moves it. Two actions are
new. `Action::Resize(isize)` (`resize`) moves a divider that many cells, the pane before it growing
when positive, and reaches a change guard as `Resize`. `Action::Close` (`close`) removes an item and
reaches a guard as the new reason `Remove`. `Move` was not stretched to cover a divider: it means
reordering in a list, and a divider keeps both panes in place. The version-2 export gains the two
role names and writes no range or checked state.

Two roles name the charts. `Chart` (`chart`) is a drawing of data, such as a sparkline, a line or
bar chart or a pie chart. It takes `SetChartRenderMode`: a `NamedControl` carries the chart's
render-mode state beside its data. Its value is the data as text, one
`key: value` line per fact, because a series does not fit one reading; a chart whose scale is
whole, such as a sparkline, also reports it as its range. `Heatmap` (`heatmap`) is a matrix with
one selected cell. It takes `Focus` and `SetValue`: its value names the selected cell as
`row,column` before the readings, and `SetValue` with that text selects a cell, through the same
step as the keys and a click. `Calendar` was not stretched to cover it, since a heatmap's cells are
not dates. The version-2 export gains the two role names and writes no value.

One more role names a modal panel. `Dialog` (`dialog`) is an alert, a confirmation or a prompt: its
value is the kind, and it takes `Focus` and `Dismiss`, which closes it as Escape does. Its buttons
are `Button` controls and a prompt's field is a `TextInput` on the same layer, so nothing about
them is new. `Menu` was not stretched to cover it, since a dialog is not a menu of items. The
version-2 export gains the role name and writes no value.

Whole numbers keep the control record comparable with `Eq`, as the rest of it is. A widget with a
fractional reading reports it in a unit that makes it whole, such as percent or tenths.

## One field model

`lunatui-field` owns both `Field` and `Form`. A field holds the label/name,
required/help/error/disabled state and optional borrowed control widget. A form
chooses the side-by-side layout and constrains each body to `input_rows`, one by
default. The same descriptor can also render as a standalone stacked field.
The old `lunatui-widgets::FormField` descriptor and form implementation are
removed. See [the migration guide](../named-controls.md).

Keeping composition in `lunatui-field` preserves dependency direction:
`lunatui-field` depends on UI tokens and widgets; UI tokens already depend on
widgets. Moving the field into widgets would create a cycle or duplicate token
behavior. All in-tree callers migrate together.

## Alternatives

A separate registry would duplicate geometry and lifecycle. Attaching metadata
to existing hit regions prevents that drift. Keeping two field descriptors would
retain two owners for naming and validation. A platform accessibility tree would
also need actions, hierarchy and lifecycle rules beyond this snapshot format.
JSON uses the standard-library writer without an intermediate document or a
serialization dependency.
