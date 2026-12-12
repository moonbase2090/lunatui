// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#[cfg(feature = "image")]
use core::fmt;
#[cfg(feature = "image")]
use core::num::NonZeroU32;
use lunatui_core::{Attrs, ClusterTable, Color, Grid, Rect, Style};

use lunatui_core::UnderlineStyle;
use lunatui_runtime::{ChartRenderConfig, ChartRenderMode, ChartRenderState};

use crate::overlay::blend_rgb;
use lunatui_theme::{Theme, Token};

#[cfg(feature = "image")]
use lunatui_image::{ImageRequest, ImageSink, PixelSize, VectorPackets};

#[cfg(feature = "color-profiles")]
use lunatui_theme::{PreparedPalette, Profile};

/// Grid, theme, and cluster state for [`Widget::render`](crate::Widget::render) (PRD §3.2 / DD-3).
#[cfg_attr(not(feature = "image"), derive(Debug))]
pub struct RenderCx<'a> {
    grid: &'a mut Grid,
    clusters: &'a mut ClusterTable,
    theme: &'a Theme,
    hit_map: Option<&'a mut lunatui_runtime::HitMap>,
    #[cfg(feature = "color-profiles")]
    palette: Option<&'a PreparedPalette>,
    #[cfg(feature = "image")]
    image_sink: Option<&'a mut dyn ImageSink>,
    #[cfg(any(feature = "native-alpha", feature = "native-subcell"))]
    native: bool,
    mode: lunatui_runtime::RenderMode,
    charts: ChartRenderConfig,
    #[cfg(feature = "pixel-cx")]
    text_metrics: Option<&'a dyn crate::graphite::TextMetrics>,
    #[cfg(feature = "graphite-text")]
    bundled_text: &'static crate::graphite::BundledText,
}

#[cfg(feature = "image")]
impl fmt::Debug for RenderCx<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = f.debug_struct("RenderCx");
        debug
            .field("grid", &self.grid)
            .field("clusters", &self.clusters)
            .field("theme", &self.theme);
        #[cfg(feature = "color-profiles")]
        debug.field("palette", &self.palette);
        debug.finish_non_exhaustive()
    }
}

impl<'a> RenderCx<'a> {
    /// Binds the active frame buffers and theme for one widget draw.
    ///
    /// # Example
    ///
    /// ```
    /// use lunatui_core::{ClusterTable, Grid};
    /// use lunatui_theme::{Theme, Variant};
    /// use lunatui_widgets::RenderCx;
    ///
    /// let theme = Theme::builtin(Variant::Dark);
    /// let mut grid = Grid::new(1, 1);
    /// let mut clusters = ClusterTable::new();
    /// let _cx = RenderCx::new(&mut grid, &mut clusters, &theme);
    /// ```
    #[must_use]
    pub fn new(grid: &'a mut Grid, clusters: &'a mut ClusterTable, theme: &'a Theme) -> Self {
        Self {
            grid,
            clusters,
            theme,
            hit_map: None,
            #[cfg(feature = "color-profiles")]
            palette: None,
            #[cfg(feature = "image")]
            image_sink: None,
            #[cfg(any(feature = "native-alpha", feature = "native-subcell"))]
            native: false,
            mode: lunatui_runtime::RenderMode::Cell,
            charts: ChartRenderConfig::default(),
            #[cfg(feature = "pixel-cx")]
            text_metrics: None,
            #[cfg(feature = "graphite-text")]
            bundled_text: crate::graphite::BundledText::shared(crate::graphite::UiFont::Inter),
        }
    }

    /// Sets how this frame is drawn. The default is [`RenderMode::Cell`](lunatui_runtime::RenderMode::Cell).
    #[must_use]
    pub fn render_mode(mut self, mode: lunatui_runtime::RenderMode) -> Self {
        self.mode = mode;
        self
    }

    /// How this frame is drawn.
    #[must_use]
    pub fn mode(&self) -> lunatui_runtime::RenderMode {
        self.mode
    }

    /// Sets the default mode and capabilities for charts drawn through this context.
    #[must_use]
    pub fn chart_render_config(mut self, config: ChartRenderConfig) -> Self {
        self.charts = config;
        self
    }

    /// Selects a renderer for a chart, using the context default when `requested` is absent.
    ///
    /// Custom charts supply modes they can draw here. Pass `terminal_raster` only when the chart
    /// can render an image through the terminal presenter for its drawing area.
    #[must_use]
    pub fn chart_render_state(
        &self,
        requested: Option<ChartRenderMode>,
        terminal_raster: bool,
        renderers: &[ChartRenderMode],
    ) -> ChartRenderState {
        #[cfg(feature = "image")]
        let raster = self.charts.capabilities().raster_mode().filter(|_| {
            terminal_raster
                && !self.charts.uses_native_raster()
                && self
                    .image_sink
                    .as_deref()
                    .is_some_and(ImageSink::supports_pixels)
        });
        #[cfg(not(feature = "image"))]
        let raster = {
            let _ = terminal_raster;
            None
        };
        self.charts
            .resolve(requested, renderers.iter().copied().chain(raster))
    }

    #[cfg(any(
        feature = "pixel-chart",
        feature = "pixel-pie-chart",
        feature = "pixel-canvas",
        feature = "pixel-barchart",
        feature = "pixel-sparkline",
        all(feature = "sparkline", feature = "pixel-cx"),
    ))]
    pub(crate) fn chart_uses_raster(&self, state: ChartRenderState) -> bool {
        state.effective().map_or_else(
            || {
                state.requested() == ChartRenderMode::Auto
                    && (self.charts.uses_native_raster()
                        || !self.charts.capabilities().kitty_needs_placeholders())
            },
            ChartRenderMode::is_raster,
        )
    }

    /// Attaches the current frame's named-control and pointer registry.
    /// Clear the map before each frame, just as the cell buffers are repainted.
    #[must_use]
    pub fn hit_map(mut self, hits: &'a mut lunatui_runtime::HitMap) -> Self {
        self.hit_map = Some(hits);
        self
    }

    /// Registers a named control at its rendered rectangle. Metadata is
    /// constructed only when a map is attached, so ordinary cell rendering
    /// does not allocate registry records.
    ///
    /// # Panics
    ///
    /// Panics when a map is attached but the control has no application-defined ID.
    pub fn register_control(
        &mut self,
        id: Option<lunatui_runtime::HitId>,
        area: Rect,
        z: u16,
        metadata: impl FnOnce() -> lunatui_runtime::ControlMetadata,
    ) {
        if let Some(hits) = self.hit_map.as_deref_mut() {
            assert!(
                id.is_some(),
                "registered controls require an explicit HitId"
            );
            let width = area.width.min(self.grid.width().saturating_sub(area.x));
            let height = area.height.min(self.grid.height().saturating_sub(area.y));
            if let Some(id) = id
                && width > 0
                && height > 0
            {
                hits.push_control(id, Rect::new(area.x, area.y, width, height), z, metadata());
            }
        }
    }

    /// Attaches the active frame's image sink. Unsupported protocols leave
    /// image widgets on their cell fallback.
    #[cfg(feature = "image")]
    #[must_use]
    pub fn image_sink(mut self, sink: &'a mut dyn ImageSink) -> Self {
        self.image_sink = Some(sink);
        self
    }

    /// Submits a vector chart through the current frame at the measured pixel size.
    ///
    /// The encoder runs only when the presenter needs a replacement. A false result leaves
    /// drawing to the widget's existing renderer.
    #[cfg(feature = "image")]
    pub fn draw_vector(
        &mut self,
        area: Rect,
        requested: Option<ChartRenderMode>,
        mut encode: impl FnMut(PixelSize, NonZeroU32) -> Option<VectorPackets>,
    ) -> bool {
        if self
            .charts
            .resolve(requested, [ChartRenderMode::LumenVector])
            .effective()
            != Some(ChartRenderMode::LumenVector)
            || !self.pixel_area_in_grid(area)
        {
            return false;
        }
        let Some(sink) = self.image_sink.as_deref_mut() else {
            return false;
        };
        let Some(size) = sink.vector_target(area) else {
            return false;
        };
        sink.submit_vector(area, &mut |id| encode(size, id))
    }

    /// Measures text for [`PixelCx::measure`](crate::PixelCx::measure) and
    /// [`PixelCx::fit`](crate::PixelCx::fit), for text that something other than `PixelCx` draws,
    /// such as host fonts. With these metrics set, `PixelCx::text` draws nothing, because its
    /// glyphs would not match them. Without this, text is measured with the bundled fonts that
    /// `PixelCx::text` draws with, or, without the `graphite-text` feature, in whole cells with
    /// [`CellTextMetrics`](crate::graphite::CellTextMetrics).
    #[cfg(feature = "pixel-cx")]
    #[must_use]
    pub fn text_metrics(mut self, metrics: &'a dyn crate::graphite::TextMetrics) -> Self {
        self.text_metrics = Some(metrics);
        self
    }

    /// Sets the proportional font [`PixelCx`](crate::PixelCx) draws and measures text with. The
    /// default is [`UiFont::Inter`](crate::graphite::UiFont::Inter).
    #[cfg(feature = "graphite-text")]
    #[must_use]
    pub fn ui_font(mut self, font: crate::graphite::UiFont) -> Self {
        self.bundled_text = crate::graphite::BundledText::shared(font);
        self
    }

    #[cfg(feature = "graphite-text")]
    pub(crate) fn drawing_text(&self) -> Option<&'static crate::graphite::BundledText> {
        self.text_metrics.is_none().then_some(self.bundled_text)
    }

    /// Replaces cells with a raster containing bundled text when measurement and glyph drawing
    /// use the same font. Returns false when an external text renderer owns the glyphs.
    #[cfg(feature = "graphite-text")]
    pub fn replace_with_text_pixels(
        &mut self,
        area: Rect,
        paint: impl FnOnce(&mut crate::PixelCx<'_>),
    ) -> bool {
        self.drawing_text().is_some() && self.replace_with_pixels(area, paint)
    }

    /// Paints pixels over `area` with `paint` and submits them as one image at `depth`.
    ///
    /// Pixels are painted only when all of these hold:
    /// - this frame is in [`RenderMode::Graphite`](lunatui_runtime::RenderMode::Graphite);
    /// - the image sink takes pixels;
    /// - `area` is inside the grid, and its pixels are at most 4096 on a side and 1,048,576 in
    ///   total.
    ///
    /// The surface starts as each cell's background. A negative `depth` draws under the cells'
    /// text and needs a sink that keeps text above images. Otherwise every cell in `area` must
    /// be blank.
    ///
    /// Returns `false`, having drawn nothing and changed no cell, when any condition fails. The
    /// widget then draws its cell form.
    #[cfg(feature = "pixel-cx")]
    pub fn paint_pixels(
        &mut self,
        area: Rect,
        depth: i32,
        paint: impl FnOnce(&mut crate::PixelCx<'_>),
    ) -> bool {
        let underlay = depth < 0;
        let Some(source) = self.paint_source(area, underlay, underlay, paint) else {
            return false;
        };
        self.submit_raster(&source, area, depth)
    }

    /// Paints pixels over `area` with `paint` in place of the cells there, as a widget's Graphite
    /// form.
    ///
    /// The same conditions as [`paint_pixels`](Self::paint_pixels) apply, except that the cells
    /// need not be blank: the surface starts as each cell's background, whatever its text. Once
    /// the image is accepted, every cell in `area` becomes a space on its own background, so no
    /// cell text shows over the image.
    ///
    /// Returns `false`, having drawn nothing and changed no cell, when any condition fails or the
    /// sink declines the image. The widget then draws its cell form, which is the same as in Cell
    /// mode.
    #[cfg(feature = "pixel-cx")]
    pub fn replace_with_pixels(
        &mut self,
        area: Rect,
        paint: impl FnOnce(&mut crate::PixelCx<'_>),
    ) -> bool {
        let Some(source) = self.paint_source(area, false, true, paint) else {
            return false;
        };
        if !self.submit_raster(&source, area, 0) {
            return false;
        }
        for y in area.y..area.y.saturating_add(area.height) {
            for x in area.x..area.x.saturating_add(area.width) {
                let Some(cell) = self.grid.get(x, y) else {
                    continue;
                };
                let background = cell.style().bg;
                self.grid
                    .put_char(x, y, Style::new().bg(background), ' ', self.clusters);
            }
        }
        true
    }

    #[cfg(feature = "pixel-cx")]
    fn paint_source(
        &self,
        area: Rect,
        underlay: bool,
        ignore_text: bool,
        paint: impl FnOnce(&mut crate::PixelCx<'_>),
    ) -> Option<lunatui_image::ImageSource> {
        if self.mode != lunatui_runtime::RenderMode::Graphite
            || area.width == 0
            || area.height == 0
            || !self.pixel_area_in_grid(area)
        {
            return None;
        }
        let target = self.pixel_target(area)?;
        if underlay && !target.text_underlay() {
            return None;
        }
        #[cfg(feature = "graphite-text")]
        let fallback: &dyn crate::graphite::TextMetrics = self.bundled_text;
        #[cfg(not(feature = "graphite-text"))]
        let cells =
            crate::graphite::CellTextMetrics::new(crate::pixel_cx::cell_size(area, target.size())?);
        #[cfg(not(feature = "graphite-text"))]
        let fallback: &dyn crate::graphite::TextMetrics = &cells;
        let metrics = self.text_metrics.unwrap_or(fallback);
        crate::pixel_cx::paint(self, area, target, ignore_text, metrics, paint)
    }

    #[cfg(feature = "image")]
    pub(crate) fn submit_image(&mut self, request: ImageRequest<'_>) -> bool {
        self.image_sink
            .as_deref_mut()
            .is_some_and(|sink| sink.supports_pixels() && sink.submit(request))
    }

    #[cfg(any(
        feature = "pixel-cx",
        feature = "pixel-pie-chart",
        feature = "pixel-chart",
        feature = "pixel-canvas",
        feature = "pixel-node-graph",
        feature = "pixel-barchart",
        feature = "pixel-sparkline",
        feature = "pixel-gauge",
        feature = "pixel-progress"
    ))]
    pub(crate) fn submit_raster(
        &mut self,
        source: &lunatui_image::ImageSource,
        area: Rect,
        depth: i32,
    ) -> bool {
        self.image_sink
            .as_deref_mut()
            .is_some_and(|sink| sink.supports_pixels() && sink.submit_raster(source, area, depth))
    }

    #[cfg(any(
        feature = "pixel-cx",
        feature = "pixel-pie-chart",
        feature = "pixel-chart",
        feature = "pixel-canvas",
        feature = "pixel-node-graph",
        feature = "pixel-barchart",
        feature = "pixel-sparkline",
        feature = "pixel-gauge",
        feature = "pixel-progress"
    ))]
    pub(crate) fn pixel_target(&self, area: Rect) -> Option<lunatui_image::PixelTarget> {
        let sink = self.image_sink.as_deref()?;
        if !sink.supports_pixels() {
            return None;
        }
        sink.pixel_target(area)
    }

    #[cfg(any(
        feature = "pixel-cx",
        feature = "pixel-pie-chart",
        feature = "pixel-chart",
        feature = "pixel-canvas",
        feature = "pixel-barchart",
        feature = "pixel-sparkline",
        feature = "pixel-gauge"
    ))]
    pub(crate) fn pixel_backdrop(
        &self,
        area: Rect,
        default: Option<[u8; 3]>,
        ignore_text: bool,
    ) -> Option<Vec<[u8; 3]>> {
        let mut colors = Vec::with_capacity(usize::from(area.width) * usize::from(area.height));
        for y in area.y..area.y.checked_add(area.height)? {
            for x in area.x..area.x.checked_add(area.width)? {
                let cell = self.grid.get(x, y)?;
                if cell.style().attrs.reverse() {
                    return None;
                }
                if !ignore_text && cell.glyph().decode() != lunatui_core::DecodedGlyph::Inline(' ')
                {
                    return None;
                }
                colors.push(self.pixel_rgb(cell.style().bg, default)?);
            }
        }
        Some(colors)
    }

    #[cfg(any(
        feature = "pixel-cx",
        feature = "pixel-pie-chart",
        feature = "pixel-chart",
        feature = "pixel-canvas",
        feature = "pixel-node-graph",
        feature = "pixel-barchart",
        feature = "pixel-sparkline",
        feature = "pixel-gauge",
        feature = "pixel-progress"
    ))]
    pub(crate) fn pixel_rgb(&self, mut color: Color, default: Option<[u8; 3]>) -> Option<[u8; 3]> {
        for _ in 0..16 {
            match color {
                Color::Rgb(r, g, b) => return Some([r, g, b]),
                Color::Indexed(index) => {
                    let (r, g, b) = ansi_rgb(index);
                    return Some([r, g, b]);
                }
                Color::Default => return default,
                Color::Token(id) => color = self.theme.resolve_id(id),
            }
        }
        None
    }

    #[cfg(feature = "image")]
    pub(crate) fn pixel_area_in_grid(&self, area: Rect) -> bool {
        u32::from(area.x) + u32::from(area.width) <= u32::from(self.grid.width())
            && u32::from(area.y) + u32::from(area.height) <= u32::from(self.grid.height())
    }

    #[cfg(any(feature = "pixel-sparkline", feature = "pixel-gauge"))]
    pub(crate) fn has_image_sink(&self) -> bool {
        self.image_sink.is_some()
    }

    #[cfg(any(feature = "pixel-sparkline", feature = "pixel-gauge"))]
    pub(crate) fn pixel_cell(&self, x: u16, y: u16) -> Option<lunatui_core::Cell> {
        self.grid.get(x, y)
    }

    /// Borrow token colors prepared at startup or when the theme changes.
    #[cfg(feature = "color-profiles")]
    #[must_use]
    pub fn palette(mut self, palette: &'a PreparedPalette) -> Self {
        self.palette = Some(palette);
        self
    }

    /// The prepared terminal color profile, if one was supplied.
    #[cfg(feature = "color-profiles")]
    #[must_use]
    pub fn color_profile(&self) -> Option<Profile> {
        self.palette.map(PreparedPalette::profile)
    }

    /// Active theme for the frame.
    ///
    /// Prefer [`token`](Self::token) for colors so profile downsampling stays canonical.
    #[must_use]
    pub fn theme(&self) -> &'a Theme {
        self.theme
    }

    /// Resolves a semantic token through the prepared palette or active theme.
    #[must_use]
    pub fn token(&self, token: Token) -> Color {
        #[cfg(feature = "color-profiles")]
        if let Some(palette) = self.palette {
            return palette.resolve(token);
        }
        self.theme.resolve(token)
    }

    /// Resolves a theme-file token name, if recognized.
    #[must_use]
    pub fn token_named(&self, name: &str) -> Option<Color> {
        Token::from_name(name).map(|token| self.token(token))
    }

    /// Writes `text` at `(x, y)` with `style` (PRD argument order: text before style).
    ///
    /// Does not clip to a widget area; callers must stay inside their `Rect` (see ADR 0004).
    /// Text attributes in `style`, such as bold, are kept on every written cell.
    pub fn put_str(&mut self, x: u16, y: u16, text: &str, style: Style) {
        self.grid.put_str(x, y, style, text, self.clusters);
        if style.attrs != Attrs::new() {
            let written = u16::try_from(lunatui_core::width(text)).unwrap_or(u16::MAX);
            self.grid.set_style(Rect::new(x, y, written, 1), style);
        }
    }

    /// Fills `area` with `ch` and `style` without building an intermediate string.
    pub fn fill(&mut self, area: Rect, style: Style, ch: char) {
        self.grid.fill(area, style, ch, self.clusters);
    }

    #[cfg(any(
        feature = "barchart",
        feature = "calendar",
        feature = "chart",
        feature = "hex-viewer",
        feature = "image",
        feature = "pie-chart",
        feature = "sparkline"
    ))]
    pub(crate) fn put_char_patched(&mut self, x: u16, y: u16, glyph: char, style: Style) {
        self.put_char_patched_inline(x, y, glyph, style);
    }

    #[cfg(any(feature = "barchart", feature = "sparkline"))]
    pub(crate) fn chart_edge_style(&self, x: u16, y: u16, style: Style, coverage: f32) -> Style {
        let base = self
            .grid
            .get(x, y)
            .map(lunatui_core::Cell::style)
            .unwrap_or_default();
        let style = patch_style(base, style);
        let fg = if style.fg == Color::Default {
            self.token(Token::TextPrimary)
        } else {
            style.fg
        };
        let fg = resolve_rgb(fg, self.theme);
        let bg = resolve_rgb(style.bg, self.theme);
        if style.attrs.reverse() {
            let (red, green, blue) = blend_rgb(fg, bg, coverage);
            style.bg(Color::Rgb(red, green, blue))
        } else {
            let (red, green, blue) = blend_rgb(bg, fg, coverage);
            style.fg(Color::Rgb(red, green, blue))
        }
    }

    #[cfg(any(
        feature = "barchart",
        feature = "bigtext",
        feature = "calendar",
        feature = "chart",
        feature = "hex-viewer",
        feature = "image",
        feature = "pie-chart",
        feature = "sparkline"
    ))]
    #[inline]
    pub(crate) fn put_char_patched_inline(&mut self, x: u16, y: u16, glyph: char, style: Style) {
        let existing = self
            .grid
            .get(x, y)
            .map(lunatui_core::Cell::style)
            .unwrap_or_default();
        let patched = patch_style(existing, style);
        self.grid.put_char(x, y, patched, glyph, self.clusters);
    }

    #[cfg(any(feature = "barchart", feature = "canvas", feature = "chart"))]
    pub(crate) fn clear_area(&mut self, area: Rect, style: Style) {
        let blank = lunatui_core::GlyphSlot::inline_scalar(' ');
        for y in area.y..area.y.saturating_add(area.height) {
            for x in area.x..area.x.saturating_add(area.width) {
                if let Some(cell) = self.grid.get(x, y)
                    && (Some(cell.glyph()) != blank || cell.style() != style)
                {
                    self.grid.put_char(x, y, style, ' ', self.clusters);
                }
            }
        }
    }

    #[cfg(feature = "calendar")]
    pub(crate) fn patch_area(&mut self, area: Rect, style: Style) {
        let end_x = area.x.saturating_add(area.width);
        let end_y = area.y.saturating_add(area.height);
        for y in area.y..end_y {
            for x in area.x..end_x {
                let existing = self
                    .grid
                    .get(x, y)
                    .map(lunatui_core::Cell::style)
                    .unwrap_or_default();
                self.set_style(Rect::new(x, y, 1, 1), patch_style(existing, style));
            }
        }
    }

    #[cfg(any(feature = "image", feature = "pie-chart"))]
    pub(crate) fn keep_backgrounds(&mut self, area: Rect, draw: impl FnOnce(&mut Self)) {
        let end_x = area.x.saturating_add(area.width);
        let end_y = area.y.saturating_add(area.height);
        let cells: Vec<(u16, u16)> = (area.y..end_y)
            .flat_map(|y| (area.x..end_x).map(move |x| (x, y)))
            .collect();
        let before: Vec<Color> = cells
            .iter()
            .map(|&(x, y)| {
                self.grid
                    .get(x, y)
                    .map_or(Color::Default, |cell| cell.style().bg)
            })
            .collect();
        draw(self);
        for (&(x, y), bg) in cells.iter().zip(before) {
            let Some(cell) = self.grid.get(x, y) else {
                continue;
            };
            let style = cell.style();
            if style.bg == Color::Default && bg != Color::Default {
                self.grid.set_style(Rect::new(x, y, 1, 1), style.bg(bg));
            }
        }
    }

    #[cfg(feature = "widget-list")]
    pub(crate) fn default_background(&mut self, area: Rect, bg: Color) {
        if bg == Color::Default {
            return;
        }
        for y in area.y..area.y.saturating_add(area.height) {
            for x in area.x..area.x.saturating_add(area.width) {
                let Some(cell) = self.grid.get(x, y) else {
                    continue;
                };
                let style = cell.style();
                if style.bg == Color::Default {
                    self.grid.set_style(Rect::new(x, y, 1, 1), style.bg(bg));
                }
            }
        }
    }

    #[cfg(feature = "popup")]
    pub(crate) fn inherit(&mut self, area: Rect, style: Style) {
        for row in area.y..area.y.saturating_add(area.height) {
            for col in area.x..area.x.saturating_add(area.width) {
                let Some(cell) = self.grid.get(col, row) else {
                    continue;
                };
                let own = cell.style();
                if own.fg != Color::Default && own.bg != Color::Default {
                    continue;
                }
                let filled = Style {
                    fg: if own.fg == Color::Default {
                        style.fg
                    } else {
                        own.fg
                    },
                    bg: if own.bg == Color::Default {
                        style.bg
                    } else {
                        own.bg
                    },
                    attrs: own.attrs,
                };
                self.grid.set_style(Rect::new(col, row, 1, 1), filled);
            }
        }
    }

    #[cfg(feature = "popup")]
    pub(crate) fn fade_fg(&mut self, area: Rect, alpha: f32, toward: Color) {
        let toward_rgb = resolve_rgb(toward, self.theme);
        for row in area.y..area.y.saturating_add(area.height) {
            for col in area.x..area.x.saturating_add(area.width) {
                let Some(cell) = self.grid.get(col, row) else {
                    continue;
                };
                let style = cell.style();
                let fg = if style.fg == Color::Default {
                    self.theme.resolve(Token::TextPrimary)
                } else {
                    style.fg
                };
                let faded = blend_rgb(resolve_rgb(fg, self.theme), toward_rgb, alpha);
                self.grid.set_style(
                    Rect::new(col, row, 1, 1),
                    style.fg(Color::Rgb(faded.0, faded.1, faded.2)),
                );
            }
        }
    }

    #[cfg(any(feature = "scroll-view", feature = "widget-list"))]
    pub(crate) fn offscreen(
        &mut self,
        grid: &mut Grid,
        draw: impl FnOnce(&mut RenderCx<'_>),
    ) -> Option<lunatui_runtime::HitMap> {
        let mut hits = self
            .hit_map
            .as_ref()
            .map(|_| lunatui_runtime::HitMap::new());
        let mut cx = RenderCx {
            grid,
            clusters: self.clusters,
            theme: self.theme,
            hit_map: hits.as_mut(),
            #[cfg(feature = "color-profiles")]
            palette: self.palette,
            #[cfg(feature = "image")]
            image_sink: None,
            #[cfg(any(feature = "native-alpha", feature = "native-subcell"))]
            native: self.native,
            mode: self.mode,
            charts: self.charts,
            #[cfg(feature = "pixel-cx")]
            text_metrics: self.text_metrics,
            #[cfg(feature = "graphite-text")]
            bundled_text: self.bundled_text,
        };
        draw(&mut cx);
        hits
    }

    #[cfg(any(feature = "scroll-view", feature = "widget-list"))]
    pub(crate) fn blit_controls(
        &mut self,
        source: Option<&lunatui_runtime::HitMap>,
        mut from: Rect,
        x: u16,
        y: u16,
    ) {
        if let (Some(target), Some(source)) = (self.hit_map.as_deref_mut(), source) {
            from.width = from.width.min(self.grid.width().saturating_sub(x));
            from.height = from.height.min(self.grid.height().saturating_sub(y));
            target.append_viewport(source, from, x, y);
        }
    }

    #[cfg(any(feature = "scroll-view", feature = "layout-debug"))]
    pub(crate) fn bg_at(&self, x: u16, y: u16) -> Color {
        self.grid
            .get(x, y)
            .map_or(Color::Default, |cell| cell.style().bg)
    }

    #[cfg(any(feature = "scroll-view", feature = "widget-list"))]
    pub(crate) fn blit(&mut self, src: &Grid, from: Rect, x: u16, y: u16) {
        self.grid.blit(src, from, x, y);
    }

    /// Applies `style` to every cell in `area`, keeping glyphs unchanged.
    pub fn set_style(&mut self, area: Rect, style: Style) {
        self.grid.set_style(area, style);
    }

    /// Merges `over` into every cell in `area`, keeping glyphs: colors in `over`
    /// that are not [`Color::Default`] replace the cell's, and attributes set in
    /// `over` are added. Use it to mark an area a widget has already drawn.
    pub fn patch_style(&mut self, area: Rect, over: Style) {
        let end_x = area.x.saturating_add(area.width).min(self.grid.width());
        let end_y = area.y.saturating_add(area.height).min(self.grid.height());
        for y in area.y..end_y {
            for x in area.x..end_x {
                let Some(cell) = self.grid.get(x, y) else {
                    continue;
                };
                if cell.meta().width == lunatui_core::CellWidth::Continuation {
                    continue;
                }
                let merged = patch_style(cell.style(), over);
                if merged != cell.style() {
                    self.grid.set_style(Rect::new(x, y, 1, 1), merged);
                }
            }
        }
    }

    /// Declares whether the host draws native alpha and sub-cell offsets this frame.
    ///
    /// Set it only after the host affirmed the native features. With it off, alpha and offset
    /// calls fall back to cell-only drawing that touches the same cells.
    #[cfg(any(feature = "native-alpha", feature = "native-subcell"))]
    #[must_use]
    pub fn native(mut self, on: bool) -> Self {
        self.native = on;
        self
    }

    /// Whether the host draws native alpha and sub-cell offsets this frame.
    #[cfg(any(feature = "native-alpha", feature = "native-subcell"))]
    #[must_use]
    pub fn is_native(&self) -> bool {
        self.native
    }

    /// Fills the backgrounds of `area` with `color` at `alpha` in `[0.0, 1.0]`, keeping glyphs.
    ///
    /// A native host receives `color` with that opacity over its own backdrop. Otherwise each
    /// cell takes `color` blended over the background already under it. The same cells change
    /// either way.
    #[cfg(feature = "native-alpha")]
    pub fn translucent_fill(&mut self, area: Rect, color: Color, alpha: f32) {
        if !self.native {
            self.blend_backdrop(area, alpha, color);
            return;
        }
        let bg_alpha = alpha_byte(alpha);
        let rgb = resolve_rgb(color, self.theme);
        let end_x = area.x.saturating_add(area.width).min(self.grid.width());
        let end_y = area.y.saturating_add(area.height).min(self.grid.height());
        for row in area.y..end_y {
            for col in area.x..end_x {
                let Some(cell) = self.grid.get(col, row) else {
                    continue;
                };
                let style = cell.style().bg(Color::Rgb(rgb.0, rgb.1, rgb.2));
                self.grid.set_style(Rect::new(col, row, 1, 1), style);
                let current = self.grid.native(col, row);
                self.grid
                    .set_native(col, row, current.with_bg_alpha(bg_alpha));
            }
        }
    }

    /// Sets the glyph opacity of `area` to `alpha` in `[0.0, 1.0]`. Only a native host draws it;
    /// otherwise nothing changes.
    #[cfg(feature = "native-alpha")]
    pub fn fade_glyphs(&mut self, area: Rect, alpha: f32) {
        if !self.native {
            return;
        }
        let fg_alpha = alpha_byte(alpha);
        let end_x = area.x.saturating_add(area.width).min(self.grid.width());
        let end_y = area.y.saturating_add(area.height).min(self.grid.height());
        for row in area.y..end_y {
            for col in area.x..end_x {
                let current = self.grid.native(col, row);
                self.grid
                    .set_native(col, row, current.with_fg_alpha(fg_alpha));
            }
        }
    }

    /// Draws `ch` at the fractional cell position `(x, y)`.
    ///
    /// The glyph always lands in the nearest cell. A native host also shifts it by the
    /// remaining fraction, in eighths of a cell, so motion looks smooth; otherwise the shift is
    /// dropped and the same cell is drawn. A position rounds to the nearest cell, so anything
    /// from -0.5 up lands in the first one. Positions below -0.5, at or past `u16::MAX`, or not
    /// finite are ignored.
    #[cfg(feature = "native-subcell")]
    pub fn put_glyph_at(&mut self, x: f32, y: f32, ch: char, style: Style) {
        let (col, dx) = nearest_cell(x);
        let (row, dy) = nearest_cell(y);
        let (Some(col), Some(row)) = (col, row) else {
            return;
        };
        let mut buf = [0u8; 4];
        self.put_str(col, row, ch.encode_utf8(&mut buf), style);
        if self.native {
            let current = self.grid.native(col, row);
            self.grid.set_native(col, row, current.with_offset(dx, dy));
        }
    }

    /// Alpha-composites `tint` over each cell background in `area` (glyphs unchanged).
    pub fn blend_backdrop(&mut self, area: Rect, alpha: f32, tint: Color) {
        let tint_rgb = resolve_rgb(tint, self.theme);
        for row in area.y..area.y.saturating_add(area.height) {
            for col in area.x..area.x.saturating_add(area.width) {
                let Some(cell) = self.grid.get(col, row) else {
                    continue;
                };
                let style = cell.style();
                let base_rgb = resolve_rgb(style.bg, self.theme);
                let blended = blend_rgb(base_rgb, tint_rgb, alpha);
                let patch = Rect::new(col, row, 1, 1);
                self.grid
                    .set_style(patch, style.bg(Color::Rgb(blended.0, blended.1, blended.2)));
            }
        }
    }
}

#[cfg(feature = "native-alpha")]
fn alpha_byte(alpha: f32) -> u8 {
    let target = alpha.clamp(0.0, 1.0) * 255.0;
    (0..=u8::MAX)
        .rev()
        .min_by(|a, b| {
            (f32::from(*a) - target)
                .abs()
                .total_cmp(&(f32::from(*b) - target).abs())
        })
        .unwrap_or(u8::MAX)
}

#[cfg(feature = "native-subcell")]
fn nearest_cell(position: f32) -> (Option<u16>, i8) {
    if !position.is_finite() || position < -0.5 || position >= f32::from(u16::MAX) {
        return (None, 0);
    }
    let limit = position + 0.5;
    let (mut low, mut high) = (0u16, u16::MAX);
    while low < high {
        let mid = low + (high - low).div_ceil(2);
        if f32::from(mid) <= limit {
            low = mid;
        } else {
            high = mid - 1;
        }
    }
    let whole = low;
    let offset = (-4..=4i8)
        .min_by(|a, b| {
            let want = (position - f32::from(whole)) * 8.0;
            (f32::from(*a) - want)
                .abs()
                .total_cmp(&(f32::from(*b) - want).abs())
        })
        .unwrap_or(0);
    (Some(whole), offset)
}

pub(crate) fn clip_to_coordinates(area: Rect) -> Rect {
    Rect::new(
        area.x,
        area.y,
        area.width.min(u16::MAX - area.x),
        area.height.min(u16::MAX - area.y),
    )
}

pub(crate) fn patch_style(base: Style, over: Style) -> Style {
    Style {
        fg: if over.fg == Color::Default {
            base.fg
        } else {
            over.fg
        },
        bg: if over.bg == Color::Default {
            base.bg
        } else {
            over.bg
        },
        attrs: merge_attrs(base.attrs, over.attrs),
    }
}

fn merge_attrs(base: Attrs, over: Attrs) -> Attrs {
    if over.to_bits() == 0 {
        return base;
    }
    let mut merged = base
        .set_bold(base.bold() || over.bold())
        .set_dim(base.dim() || over.dim())
        .set_italic(base.italic() || over.italic())
        .set_blink(base.blink() || over.blink())
        .set_reverse(base.reverse() || over.reverse())
        .set_hidden(base.hidden() || over.hidden())
        .set_strikethrough(base.strikethrough() || over.strikethrough())
        .set_overline(base.overline() || over.overline());
    if over.underline() != UnderlineStyle::None {
        merged = merged.set_underline(over.underline());
    }
    merged
}

fn resolve_rgb(color: Color, theme: &Theme) -> (u8, u8, u8) {
    match color {
        Color::Rgb(r, g, b) => (r, g, b),
        Color::Indexed(index) => ansi_rgb(index),
        Color::Token(id) => resolve_rgb(theme.resolve_id(id), theme),
        Color::Default => resolve_rgb(theme.resolve(Token::Surface0), theme),
    }
}

fn ansi_rgb(index: u8) -> (u8, u8, u8) {
    const CUBE: [u8; 6] = [0, 95, 135, 175, 215, 255];
    match index {
        0..=15 => {
            let base = [
                (0, 0, 0),
                (128, 0, 0),
                (0, 128, 0),
                (128, 128, 0),
                (0, 0, 128),
                (128, 0, 128),
                (0, 128, 128),
                (192, 192, 192),
                (128, 128, 128),
                (255, 0, 0),
                (0, 255, 0),
                (255, 255, 0),
                (0, 0, 255),
                (255, 0, 255),
                (0, 255, 255),
                (255, 255, 255),
            ];
            base[usize::from(index)]
        }
        16..=231 => {
            let index = index - 16;
            let r = CUBE[usize::from(index / 36 % 6)];
            let g = CUBE[usize::from(index / 6 % 6)];
            let b = CUBE[usize::from(index % 6)];
            (r, g, b)
        }
        _ => {
            let gray = 8 + (index - 232) * 10;
            (gray, gray, gray)
        }
    }
}
