# lunatui-field

Field for lunatui. A [`Field`] puts a bold label above any control widget and keeps a muted help
line under it. An error message replaces the help line in the destructive color, a required field
marks its label with `*`, a focused field draws its label in the ring color, and a disabled field
dims. The control is any [`Widget`](lunatui_widgets::Widget), so a text input, a toggle or a
button sit in a field alike. All colors come from `lunatui-ui-tokens`.


## Named fields and forms

`Field` is the shared descriptor for a standalone stacked field and a row in
`Form`. Add `.id(HitId(...))`, or set `Form::first_id`, and render through
`RenderCx::hit_map` to register its accessible name, body role and disabled state.
A blank visual label requires a nonblank `.name()`. This is a breaking hard
error in every build profile, including plain rendering without a hit map.
`Form::new` validates names at construction; standalone `Field` validates at
render. Explicit names override labels. Input values are never exported.

![Editing a task title, due date, priority and reminder in Graphite mode](../docs/media/graphite-form-controls.gif)

Run `cargo run -p lunatui --example graphite_form_controls`. Tab moves through the fields, Left and Right select a priority, and Space toggles the reminder.

![Real Field controls with changing focus, validation and a disabled field](../docs/media/named-controls.gif)

[Validation still](../docs/media/named-controls.png).

This recording uses the real `ui_field` widgets with an injected virtual clock.
Reproduce it with `python3 scripts/record-named-controls.py`. Each frame checks
all six named controls against their real accessibility JSON; the displayed
values and help/error messages remain absent from that export.

`FormState` moves focus between a form's fields: `state.handle(&event)` takes Tab and
Shift+Tab, skips disabled fields and wraps, and leaves other keys to the focused control. Call
`sync` with the form after building it, `focus_first_error` after `check_required`, and draw with
`Form::focus(state.focused())`. `step` moves focus for other keys the app picks, such as Up and
Down where a phone keyboard has no Shift+Tab.

For composition, registration and the former `FormField` API, see
[the named-control migration guide](../docs/named-controls.md). An agent can read these fields and change them by name with `lunatui_runtime::Agent`; `Field::secret(true)` keeps a password out of its snapshot.
