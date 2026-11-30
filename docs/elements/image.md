# Image

A decoded RGBA image drawn with half blocks, or handed to a pixel-capable terminal when the frame has an image sink.

## Facts

| Row | Content |
|---|---|
| Type | `lunatui_widgets::Image`, `lunatui_widgets::ImageSource`, `lunatui_widgets::ImageFit`, `lunatui_widgets::ImageId`, `lunatui_widgets::ImageError` |
| Crate | `lunatui-widgets` |
| Feature | `image` (on by default through the `pixel-*` features) |
| Source | `lunatui-widgets/src/image.rs` |
| Role | none |
| Agent actions | none |
| State | none; the application owns the `ImageSource`, id and generation |
| Checked at | 0.1.49 |

## When to use

Use `Image` to show a picture that is already decoded to RGBA pixels: a logo, a thumbnail, a preview. Build the `ImageSource` once and clone it; the pixels are shared. For a chart or gauge that draws its own pixels, use the pages for those widgets. For text, use [`paragraph.md`](paragraph.md).

## Quick start

```rust,ignore
use lunatui_core::Rect;
use lunatui_widgets::{Image, ImageFit, ImageId, ImageSource, Widget, WidgetState};

let source = ImageSource::rgba8(1, 2, vec![255, 0, 0, 255, 0, 0, 255, 255].into_boxed_slice())?;
Image::new(source)
    .id(ImageId::new(7).expect("nonzero"))
    .generation(1)
    .fit(ImageFit::Contain)
    .state(WidgetState::Normal)
    .render(Rect::new(0, 0, 8, 4), &mut cx);
```

## Construction

| Method | Default | Effect |
|---|---|---|
| `new` | `Contain`, `Normal`, no id, generation `0`, depth `0` | An image of the source. |
| `id` | none | A stable pixel-protocol identity. Without one, the image is drawn with half blocks only. Zero is not a valid id. |
| `generation` | `0` | Raise it whenever the pixels change so a pixel protocol re-sends them. |
| `depth` | `0` | Relative depth for pixel protocols; smaller values appear behind text. |
| `fit` | `ImageFit::Contain` | How the pixels fit the area: `Contain` keeps the whole image and centres it, `Cover` fills and crops, `Stretch` fills without keeping the aspect ratio, `Native` keeps the source size and crops at the top left. |
| `state` | `WidgetState::Normal` | `Focused` draws a ring around the image; `Disabled` dims it. |
| `source` | | Returns the `ImageSource` the widget holds. |

`ImageSource::rgba8(width, height, pixels)` checks the pixel count and returns `ImageError` for a zero size or a wrong length.

## Appearance and states

By default each cell is a `▀` whose foreground is the upper pixel and whose background is the lower pixel, so a cell shows two vertical pixels. Pixels with alpha are blended over the `Surface0` theme token. Letterbox space left by `Contain` is the `Surface0` colour. With a colour profile prepared on the frame, the colours are reduced to it.

`Focused` insets the pixels by one cell and draws a rounded ring in the `FocusRing` token over the background already in the area. `Disabled` scales the alpha to three fifths before blending. When a pixel sink takes the image, `Disabled` is sent as an opacity of 153 of 255.

## Layout

The image fills the area with `fit` applied to a viewport of the area's width by twice its height in pixels. `measure` asks for one cell and clamps to the available size; a focused image asks for three by three. An area with no width or height draws nothing. A focused image whose inner area has no width or height draws no pixels.

## Input and state

`Image` takes no events and keeps no state. The application keeps the `ImageSource`, the `ImageId` and the generation, and raises the generation when it changes the pixels. To show a pixel image, set an image sink on the frame with `RenderCx::image_sink`; when the sink reports pixel support and accepts the request, the widget draws no half blocks and the sink shows the image; a focus ring is still drawn by the widget. Otherwise the half-block drawing is used.

## Named control and agent

`Image` has no accessibility role and no agent action. Put the image in a `NamedControl` or a `Field` with a label when an agent needs to find it. See [named controls](../named-controls.md).

## Limits and edge cases

| Case | What happens | Test |
|---|---|---|
| One cell, two pixels | Top pixel is the foreground, bottom the background. | `lunatui-widgets/tests/image.rs::half_block_preserves_top_and_bottom_pixel_colors` |
| `Contain` | Letterbox cells are the surface token. | `lunatui-widgets/tests/image.rs::contain_leaves_letterbox_in_surface_token` |
| Transparent pixels | Blended over the surface token; `fit` changes the result. | `lunatui-widgets/tests/image.rs::transparent_pixels_composite_over_surface_and_fit_is_configurable` |
| Focused | A focus-ring border and pixels inset by one cell. | `lunatui-widgets/tests/image.rs::focused_image_uses_theme_focus_ring_and_insets_the_pixels` |
| Focused ring in a filled area | The background under the ring is kept. | `lunatui-widgets/tests/image.rs::focused_ring_keeps_the_background_under_it` |
| Disabled | Dimmed against the surface token. | `lunatui-widgets/tests/image.rs::disabled_image_is_dimmed_with_theme_surface_compositing` |
| Colour profile | Colours follow the prepared profile. | `lunatui-widgets/tests/image.rs::image_colors_follow_the_prepared_ansi16_profile` |
| Pixel sink | Receives id, generation, source, area, fit, depth and the disabled opacity. | `lunatui-widgets/tests/image.rs::pixel_sink_receives_stable_identity_geometry_and_disabled_opacity` |
| Sink without pixel support, or no `id` | Half-block drawing. | `no test yet` |
| `measure` | One cell, three by three when focused, clamped to the available size. | `no test yet` |
| Empty area | Nothing is drawn. | `no test yet` |
| Agent reads the image | No role or action exists for it. | `no test yet` |

## Related

- [`paragraph.md`](paragraph.md): text.
- [Named controls and agent actions](../named-controls.md).
- [`STANDARD.md`](STANDARD.md): what this page follows.

## Verified by

- `lunatui-widgets/tests/image.rs::half_block_preserves_top_and_bottom_pixel_colors`
- `lunatui-widgets/tests/image.rs::pixel_sink_receives_stable_identity_geometry_and_disabled_opacity`
