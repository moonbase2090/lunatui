# Elements

One page per public Lunatui element: what it is for, how to construct and draw it, how a person and an agent drive it, and the tests that keep the page true. Every page follows [`STANDARD.md`](STANDARD.md) and starts from [`templates/element.md`](templates/element.md). For the doc comment on the type itself, see [`templates/rustdoc.md`](templates/rustdoc.md).

| Element | Page | Crate | Role | Agent actions |
|---|---|---|---|---|
| `Button` (theme tokens) | [`button.md`](button.md) | `lunatui-widgets` | `Button` | `focus`, `activate` |
| `Button`, `Toggle` (design system) | [`ui-button.md`](ui-button.md) | `lunatui-button` | `Button`, `Checkbox` | `focus`, `activate`; `focus`, `toggle` |
| `TextInput` | [`text-input.md`](text-input.md) | `lunatui-widgets` | `TextInput` | `focus`, `set_value` |
| `Tabs` | [`tabs.md`](tabs.md) | `lunatui-widgets` | `Tab` | `focus`, `select`, `move` |
| `Block` | [`block.md`](block.md) | `lunatui-widgets` | `Text` | none |
| `Tree` | [`tree.md`](tree.md) | `lunatui-widgets` | ListItem | focus, select, activate |
| `Menu` | [`menu.md`](menu.md) | `lunatui-widgets` | MenuItem | focus, select, activate |
| `Accordion` | [`accordion.md`](accordion.md) | `lunatui-widgets` | Disclosure | focus, toggle |
| `SplitTree` | [`split.md`](split.md) | `lunatui-widgets` | none | none |
| `Scrollbar` | [`scrollbar.md`](scrollbar.md) | `lunatui-widgets` | none | none |
| `ScrollView` | [`scroll-view.md`](scroll-view.md) | `lunatui-widgets` | child controls only | child actions only |
| `ComboBox` | [`combo-box.md`](combo-box.md) | `lunatui-widgets` | `ComboBox` | `focus`, `activate`, `set_value` |
| `NumberInput` | [`number-input.md`](number-input.md) | `lunatui-widgets` | `TextInput` | `focus`, `set_value` |
| `SearchBox` | [`search-box.md`](search-box.md) | `lunatui-widgets` | `TextInput` | `focus`, `set_value` |
| `Select` | [`select.md`](select.md) | `lunatui-widgets` | `ComboBox` | `focus`, `activate`, `set_value` |
| `Slider` | [`slider.md`](slider.md) | `lunatui-widgets` | `Slider` | `focus`, `set_value` |
| `Checkbox` | [`checkbox.md`](checkbox.md) | `lunatui-choice` | `Checkbox` | `focus`, `toggle` |
| `Switch` | [`switch.md`](switch.md) | `lunatui-choice` | `Checkbox` | `focus`, `toggle` |
| `Radio` | [`radio.md`](radio.md) | `lunatui-choice` | `RadioButton` per option | `focus`, `select` |
| `RadioGroup` | [`radio-group.md`](radio-group.md) | `lunatui-widgets` | `RadioButton` per option | `focus`, `select` |
| `Toggle` | [`toggle.md`](toggle.md) | `lunatui-widgets` | `Checkbox` | `focus`, `toggle` |
| `TagInput` | [`tag-input.md`](tag-input.md) | `lunatui-widgets` | `TagInput` | `focus`, `set_value`, `activate` |
| `DatePicker` | [`date-picker.md`](date-picker.md) | `lunatui-widgets` | `Calendar` | `focus`, `set_value` |
| `Monthly`, `Date` | [`calendar.md`](calendar.md) | `lunatui-widgets` | `Calendar` | `focus`, `set_value` |
| `Field` | [`field.md`](field.md) | `lunatui-field` | the body's role | the body's actions |
| `Form`, `FormState` | [`form.md`](form.md) | `lunatui-field` | each body's role | each body's actions |
| `TextArea` | [`text-area.md`](text-area.md) | `lunatui-widgets` | `TextInput` | `focus`, `set_value` |
| `ColorPicker` | [`color-picker.md`](color-picker.md) | `lunatui-widgets` | none | none |
| `FilePicker` | [`file-picker.md`](file-picker.md) | `lunatui-widgets` | none | none |
| `CommandPalette` | [`command-palette.md`](command-palette.md) | `lunatui-widgets` | none | none |
| `KeyHintBar` | [`key-hint-bar.md`](key-hint-bar.md) | `lunatui-widgets` | `Button` per hint | `focus`, `activate` |
| `Dialog` (canonical) | [dialog.md](dialog.md) | `lunatui-widgets` | `Dialog`, `TextInput`, `Button` | `focus`, `dismiss`, `set_value`, `activate` |
| `Dialog` (compatibility) | [ui-dialog.md](ui-dialog.md) | `lunatui-dialog` | `Dialog`, `TextInput`, `Button` | `focus`, `dismiss`, `set_value`, `activate` |
| `AlertDialog` | [alert-dialog.md](alert-dialog.md) | `lunatui-dialog` | `Dialog`, `Button` | `focus`, `dismiss`, `activate` |
| `Popup` | [popup.md](popup.md) | `lunatui-widgets` | none | none |
| `Popover` | [popover.md](popover.md) | `lunatui-widgets` | none | none |
| `Tooltip` | [tooltip.md](tooltip.md) | `lunatui-widgets` | none | none |
| `Overlay` | [overlay.md](overlay.md) | `lunatui-widgets` | none | none |
| `Breadcrumbs` | [breadcrumbs.md](breadcrumbs.md) | `lunatui-widgets` | none | none |
| `List`, `ListState` | [list.md](list.md) | `lunatui-widgets` | `ListItem` per row | `focus`, `select`, `activate` |
| `Table`, `TableState` | [table.md](table.md) | `lunatui-widgets` | `ListItem` per row, `Button` per header | `select`, `activate` |
| `DataTable` (canonical table) | [data-table.md](data-table.md) | `lunatui-data-table` | `ListItem` per row, `Button` per header | `select`, `activate` |
| `Toast`, `ToastStack` | [toast.md](toast.md) | `lunatui-widgets` | none | none |
| `NotificationCenter`, `NotificationLog` | [notification-center.md](notification-center.md) | `lunatui-widgets` | none | none |
| `StatusBar` | [status-bar.md](status-bar.md) | `lunatui-widgets` | none | none |
| `Spinner`, `SpinnerPreset` | [spinner.md](spinner.md) | `lunatui-widgets` | none | none |
| `ProgressBar` | [progress-bar.md](progress-bar.md) | `lunatui-widgets` | none | none |
| `StatusDot` | [status-dot.md](status-dot.md) | `lunatui-widgets` | none | none |
| `Badge`, `Kbd` | [badge.md](badge.md) | `lunatui-badge` | none | none |
| `Paragraph`, `TextView` | [paragraph.md](paragraph.md) | `lunatui-widgets` | none | none |
| `Image` | [image.md](image.md) | `lunatui-widgets` | none | none |
| `BigText` | [big-text.md](big-text.md) | `lunatui-widgets` | none | none |
| `MarkdownView` | [markdown-view.md](markdown-view.md) | `lunatui-widgets` | none | none |
| `Gauge` | [gauge.md](gauge.md) | `lunatui-widgets` | none | none |
| `LineGauge` | [line-gauge.md](line-gauge.md) | `lunatui-widgets` | none | none |
| `StackedBar` | [stacked-bar.md](stacked-bar.md) | `lunatui-widgets` | none | none |
| `Sparkline` | [sparkline.md](sparkline.md) | `lunatui-widgets` | none | none |
| `Heatmap` | [heatmap.md](heatmap.md) | `lunatui-widgets` | none | none |
| `Timeline` | [timeline.md](timeline.md) | `lunatui-widgets` | none | none |
| `Chart`, `Dataset`, `Axis` | [chart.md](chart.md) | `lunatui-widgets` | none | none |
| `BarChart`, `Bar`, `BarGroup` | [bar-chart.md](bar-chart.md) | `lunatui-widgets` | none | none |
| `PieChart`, `PixelPieChart` | [pie-chart.md](pie-chart.md) | `lunatui-widgets` | none | none |
| `Canvas` | [canvas.md](canvas.md) | `lunatui-widgets` | none | none |
| `NodeGraph`, `NodeGraphView` | [node-graph.md](node-graph.md) | `lunatui-widgets` | none | none |
| `MermaidDiagram`, `MermaidView` | [mermaid.md](mermaid.md) | `lunatui-widgets` | none | none |
| `CodeView`, `CodeViewState` | [code-view.md](code-view.md) | `lunatui-widgets` | none | none |
| `Diff`, `DiffView` | [diff-view.md](diff-view.md) | `lunatui-widgets` | none | none |
| `LogView`, `LogBuffer` | [log-view.md](log-view.md) | `lunatui-widgets` | none | none |
| `HexViewer`, `HexViewerState` | [hex-viewer.md](hex-viewer.md) | `lunatui-widgets` | none | none |
| `PseudoTerminal`, `TerminalScreen` | [pseudo-terminal.md](pseudo-terminal.md) | `lunatui-widgets` | none | none |
| `LayoutDebug` | [layout-debug.md](layout-debug.md) | `lunatui-widgets` | none | none |
| `Lightcycle` | [lightcycle.md](lightcycle.md) | `lunatui-widgets` | none | none |
| `WidgetList`, `WidgetListState` | [widget-list.md](widget-list.md) | `lunatui-widgets` | none | none |

The first four pages are the pilot for the standard. The input and action widgets are being documented in batches; the other widgets follow.

## Check the pages

```sh
python3 scripts/check-element-docs.py
python3 scripts/check-element-docs.py --self-test
```
