# Accordion

A stack of section headers that reveal space for the application to draw each section's body.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Accordion`, `lunatui_widgets::AccordionSection`, `lunatui_widgets::SectionArea` |
| Crate | `lunatui-widgets` |
| Feature | `accordion` |
| Source | `lunatui-widgets/src/accordion.rs` |
| Role | `AccessibilityRole::Disclosure` when the app registers a header |
| Agent actions | `focus`, `toggle` |
| State | The `Accordion` owns its sections and their open flags. The app sets header focus. |
| Checked at | 0.1.51 |

## When to use

Use an accordion for independently expandable sections with their own content. Use a [tree](tree.md) when the children are themselves navigable rows.

## Quick start

```rust,ignore
use lunatui_runtime::Action;
use lunatui_widgets::{Accordion, AccordionSection, Paragraph, Widget};

let mut sections = Accordion::new([AccordionSection::new("Details", 2)]);
// On Enter with the first header focused:
sections.act(0, &Action::Toggle);
sections.render(area, cx);
for section in sections.layout(area) {
    Paragraph::new("Ready to send").render(section.body, cx);
}
```

Keep `sections` between frames. Pass the same allocated rectangle to layout and render.

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | Section closed, enabled, no badge | Construct a section from a title and its fully open body height. Construct the accordion from sections in display order. |
| `open` | False | Set the caret and fully show or hide the body. |
| `reveal` | Zero on a new section | Set the visible fraction of body rows independently of the caret. Values clamp to 0–1; NaN gives zero. |
| `badge`, `disabled` | None, enabled | Add a header suffix or dim the section and skip it in focus traversal. |
| `focus`, `gap` | No focus, zero rows | Set the focused section index and the spacing between sections. |
| `state`, `style` | Normal, theme styles | Set the widget state or override header and badge styles. |
| `controls` | none | Registers each visible header as a `Disclosure` named control when the frame has a hit map. |

## Appearance and states

In Graphite mode, when the frame's sink takes pixels, each header is drawn as one smooth image over its row: a drawn chevron that points right when closed and down when open, the title in the proportional font, a rounded badge pill at the right edge, and, for the focused header, a rounded highlight with an accent bar. The header keeps its cell row, title columns and badge room, so `layout`, the hit map and the controls are the same in both modes. The bodies are the application's and are not drawn by the accordion. When the sink declines, the headers draw their Cell form.

The caret tracks the open flag while the body height tracks the reveal fraction. The focused enabled header is bold in `Accent`; other titles use `TextPrimary`. Badges are dim. A disabled section or disabled accordion draws a dim header. An explicit style replaces these header and badge styles.

## Layout

Each visible section gets one header row, then as many revealed body rows as fit. `layout` returns a `SectionArea` with its index, header rectangle and indented body rectangle. Draw the bodies in those rectangles. `measure` uses the available width for a visible header and stops at the end of the last visible body. A short area can clip a body or omit later sections.

## Input and state

Use `len` and `is_empty` to inspect the collection and `is_open` to read a section's flag. Bind next/previous header keys to `step`: it wraps, skips disabled sections and returns `None` if none is enabled. Apply the resulting index with `focus`. Hit-test header rectangles for pointer input. Dispatch a toggle to the same index from keyboard, pointer or agent. The app decides whether the whole control accepts input when styled disabled.

## Named control and agent

With `controls(ItemControls::new(first))` and a hit map attached, each visible header is a control with the role `Disclosure`, named by its title, with id `first + index`. Its snapshot `checked` says whether the section is open, and a disabled section or accordion is a disabled control. Without `controls`, register one `NamedControl` with role `Disclosure` per visible header yourself. Map its control ID to the section index. Take the request with `Agent::take`. Apply focus in the app. For a queued toggle, call `act` on the accordion with that index and action. A successful toggle returns `Outcome::Changed` and fully opens or closes the body. A disabled section, missing index or other action returns `Outcome::Ignored`.

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| Title and badge compete for space | The title clips before the badge; a badge that cannot fit drops out. | `lunatui-widgets/tests/accordion.rs::long_titles_are_clipped_before_the_badge_and_the_badge_drops_when_it_cannot_fit` |
| Partial reveal | Only the corresponding share of body rows is available. | `lunatui-widgets/tests/accordion.rs::a_reveal_fraction_shows_that_share_of_the_body_rows` |
| Graphite mode | One image per header; the caret turns with the open flag, the focused header has an accent bar and the badge is drawn at the right edge. | `lunatui-widgets/tests/graphite_frames.rs::accordion_headers_turn_their_chevron_and_mark_the_focused_one` |
| Pixels not shown | The cells are identical to Cell mode. | `lunatui-widgets/tests/graphite_frames.rs::every_widget_keeps_its_cell_output_when_pixels_are_not_shown` |
| Agent toggles a section | The same accordion as the keyboard path, and `checked` follows the open flag. | `lunatui-widgets/tests/graphite_frames.rs::an_agent_opens_an_accordion_section_to_the_same_state_as_the_keyboard_path` |
| Disabled header | Its agent toggle is refused and its body stays closed. | `lunatui-widgets/tests/agent_act_widgets.rs::a_disabled_accordion_section_refuses_the_agent_and_stays_closed` |

## Related

- [Named controls and agent actions](../named-controls.md)
- [Tabs](tabs.md) for selecting one view

## Verified by

- `lunatui-widgets/tests/accordion.rs::open_sections_get_body_rows_under_their_headers`
- `lunatui-widgets/tests/agent_act_widgets.rs::an_agent_opens_and_closes_an_accordion_section_and_the_body_follows`
- `lunatui-widgets/tests/graphite_frames.rs::an_agent_opens_an_accordion_section_to_the_same_state_as_the_keyboard_path`
