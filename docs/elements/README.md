# Elements

One page per public Lunatui element: what it is for, how to construct and draw it, how a person and an agent drive it, and the tests that keep the page true. Every page follows [`STANDARD.md`](STANDARD.md) and starts from [`templates/element.md`](templates/element.md). For the doc comment on the type itself, see [`templates/rustdoc.md`](templates/rustdoc.md).

| Element | Page | Crate | Role | Agent actions |
|---|---|---|---|---|
| `Button` (theme tokens) | [`button.md`](button.md) | `lunatui-widgets` | `Button` | `focus`, `activate` |
| `Button`, `Toggle` (design system) | [`ui-button.md`](ui-button.md) | `lunatui-button` | `Button`, `Checkbox` | `focus`, `activate`; `focus`, `toggle` |
| `TextInput` | [`text-input.md`](text-input.md) | `lunatui-widgets` | `TextInput` | `focus`, `set_value` |
| `Tabs` | [`tabs.md`](tabs.md) | `lunatui-widgets` | `Tab` | `focus`, `select` |

These four pages are the pilot for the standard. The other widgets follow.

## Check the pages

```sh
python3 scripts/check-element-docs.py
python3 scripts/check-element-docs.py --self-test
```
