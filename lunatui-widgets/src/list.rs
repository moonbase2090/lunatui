// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Attrs, Rect, Size, Style, clip_display_prefix, width};
use lunatui_text::source::{RowBuilder, RowSource};
use lunatui_theme::look::{Glyphs, Look, SelectionStyle};
use lunatui_theme::{Theme, Token};

#[cfg(feature = "graphite-text")]
mod graphite;

use crate::named_control::Item;
use crate::render_cx::patch_style;
use crate::{ItemControls, RenderCx, Widget};
use lunatui_runtime::{AccessibilityRole, ControlMetadata, HitId, ScrollPosition};

/// Single-column list backed by a [`RowSource`].
///
/// Every row of the area is cleared across its full width, and the selected
/// row's highlight style covers the whole row.
#[derive(Clone, Debug)]
pub struct List<S> {
    source: S,
    style: Style,
    highlight: Option<Style>,
    offset: usize,
    selected: Option<usize>,
    highlight_symbol: Option<(&'static str, Style)>,
    icons: Vec<(String, Style)>,
    marks: Vec<Option<(String, Style)>>,
    mark_padding: u16,
    controls: Option<ItemControls>,
    chosen: Option<Vec<usize>>,
    scroll_control: Option<(HitId, String)>,
}

impl<S: RowSource> List<S> {
    /// Wraps `source`.
    #[must_use]
    pub fn new(source: S) -> Self {
        Self {
            source,
            style: Style::new(),
            highlight: None,
            offset: 0,
            selected: None,
            highlight_symbol: None,
            icons: Vec::new(),
            marks: Vec::new(),
            mark_padding: 0,
            controls: None,
            chosen: None,
            scroll_control: None,
        }
    }

    /// Registers each visible row as a named control, named by its first cell, when the
    /// frame has a hit map.
    #[must_use]
    pub const fn controls(mut self, controls: ItemControls) -> Self {
        self.controls = Some(controls);
        self
    }

    /// Reports which rows are chosen in an agent's snapshot, as each registered row's checked
    /// state, and lets an agent choose or clear a row with `toggle`, as Space does. Pass
    /// [`ListState::selection`](crate::ListState::selection)'s `chosen()` rows. Takes effect with
    /// [`controls`](Self::controls) and a hit map; it draws nothing.
    #[must_use]
    pub fn chosen(mut self, chosen: &[usize]) -> Self {
        self.chosen = Some(chosen.to_vec());
        self
    }

    /// Registers the list itself as a named control with the id `id`, so an agent can read which
    /// rows show and scroll the view. The application keeps the first visible row and applies a
    /// scroll request to a [`ScrollPosition`] built from it. Takes effect with
    /// [`controls`](Self::controls) and a hit map. Pick an id that no row uses, and a name that
    /// is not blank; a blank name leaves the list unregistered.
    #[must_use]
    pub fn scroll_control(mut self, id: HitId, name: impl Into<String>) -> Self {
        self.scroll_control = Some((id, name.into()));
        self
    }

    /// Default row style.
    #[must_use]
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Style for the focused row.
    #[must_use]
    pub fn highlight_style(mut self, style: Style) -> Self {
        self.highlight = Some(style);
        self
    }

    /// First visible row index.
    #[must_use]
    pub fn offset(mut self, offset: usize) -> Self {
        self.offset = offset;
        self
    }

    /// Where each visible row sits when the list is rendered into `area`, as `(index, rect)`
    /// pairs from the first visible row down, for hit testing. Each row is the full width of the
    /// area and one cell tall; rows past the end of the source are left out.
    #[must_use]
    pub fn row_areas(&self, area: Rect) -> Vec<(usize, Rect)> {
        self.rows_with_stride(area, 1)
    }

    /// Like [`List::row_areas`], with the theme's `[density]` spacing: each item
    /// is followed by `density.pad_y` blank rows. Matches what [`Widget::render`] draws.
    #[must_use]
    pub fn row_areas_for(&self, area: Rect, theme: &Theme) -> Vec<(usize, Rect)> {
        self.rows_with_stride(area, stride(theme.look()))
    }

    fn rows_with_stride(&self, area: Rect, stride: u16) -> Vec<(usize, Rect)> {
        let mut areas = Vec::new();
        if area.width == 0 {
            return areas;
        }
        for y in (0..area.height).step_by(usize::from(stride)) {
            let index = self.offset + usize::from(y / stride);
            if index >= self.source.len() {
                break;
            }
            areas.push((index, Rect::new(area.x, area.y + y, area.width, 1)));
        }
        areas
    }

    /// Style of the selected row: the caller's [`List::highlight_style`], else the
    /// theme's `controls.selection`, else none (the classic look).
    fn selected_style(&self, look: &Look, cx: &RenderCx<'_>) -> Style {
        if let Some(highlight) = self.highlight {
            return highlight;
        }
        match look.selection() {
            Some(SelectionStyle::Fill) => self
                .style
                .fg(cx.token(Token::TextPrimary))
                .bg(cx.token(Token::Surface1)),
            Some(SelectionStyle::Reverse) => {
                self.style.with_attrs(self.style.attrs.set_reverse(true))
            }
            Some(_) => self.style,
            // Classic: a list without a highlight style draws the selected row unstyled.
            None => Style::new(),
        }
    }

    /// Draws the caller's highlight symbol, or the theme's marker in the focus
    /// color, in the `gutter` cells at the start of the selected row.
    fn draw_gutter(
        &self,
        cx: &mut RenderCx<'_>,
        (x, line, gutter): (u16, u16, u16),
        style: Style,
        marker: Option<&str>,
        look: &Look,
    ) {
        if let Some((symbol, symbol_style)) = self.highlight_symbol {
            let draw = clip_display_prefix(symbol, gutter);
            cx.put_str(x, line, draw, decoration(style, symbol_style));
        } else if let Some(marker) = marker {
            let ring = Style::new()
                .fg(cx.token(look.focus().token()))
                .with_attrs(Attrs::new().set_bold(true));
            let draw = clip_display_prefix(marker, gutter);
            cx.put_str(x, line, draw, decoration(style, ring));
        }
    }

    /// Marker for the selected row when the caller set no highlight symbol: the
    /// theme's `focus.marker`, or `▌` (`>` in ASCII) for `selection = "marker"`.
    fn theme_marker(&self, look: &Look) -> Option<char> {
        if self.highlight_symbol.is_some() {
            return None;
        }
        look.marker().or_else(|| {
            (look.selection() == Some(SelectionStyle::Marker)).then(|| {
                if look.glyphs() == Glyphs::Ascii {
                    '>'
                } else {
                    '▌'
                }
            })
        })
    }

    /// Focused row (selection until runtime focus wiring lands).
    #[must_use]
    pub fn selected(mut self, index: Option<usize>) -> Self {
        self.selected = index;
        self
    }

    /// Marker drawn at the left edge of the focused row. Every row reserves its
    /// width, so the items stay aligned.
    #[must_use]
    pub fn highlight_symbol(mut self, symbol: &'static str, style: Style) -> Self {
        self.highlight_symbol = Some((symbol, style));
        self
    }

    /// One icon per row, drawn before the item text with one blank cell after it.
    /// It takes the row's background and keeps its own color and attributes.
    #[must_use]
    pub fn icons(mut self, icons: Vec<(String, Style)>) -> Self {
        self.icons = icons;
        self
    }

    /// An optional mark per row, right-aligned `padding` cells in from the right
    /// edge. It takes the row's background and keeps its own color and attributes.
    /// On a row with a mark, the item text is clipped so it ends before the mark.
    #[must_use]
    pub fn marks(mut self, marks: Vec<Option<(String, Style)>>, padding: u16) -> Self {
        self.marks = marks;
        self.mark_padding = padding;
        self
    }

    fn register_scroll_control(&self, area: Rect, cx: &mut RenderCx<'_>) {
        let (Some(controls), Some((id, name))) = (self.controls, &self.scroll_control) else {
            return;
        };
        if name.trim().is_empty() {
            return;
        }
        controls.register_container(
            cx,
            *id,
            area,
            ControlMetadata::new(name.as_str(), AccessibilityRole::List).scroll(
                ScrollPosition::new(self.offset, usize::from(area.height), self.source.len()),
            ),
        );
    }
}

impl<S: RowSource> Widget for List<S> {
    fn render(&self, area: Rect, cx: &mut RenderCx<'_>) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let end = area.x + area.width;
        let look = *cx.theme().look();
        let marker = self.theme_marker(&look);
        let mut marker_buf = [0_u8; 4];
        let marker_text: Option<&str> = marker.map(|marker| &*marker.encode_utf8(&mut marker_buf));
        let gutter = match (self.highlight_symbol, marker_text) {
            (Some((symbol, _)), _) => cell_width(symbol).min(area.width),
            (None, Some(marker)) => cell_width(marker).saturating_add(1).min(area.width),
            (None, None) => 0,
        };
        let inset = look.density().pad_x().unwrap_or(0);
        let stride = stride(&look);
        let highlight = self.selected_style(&look, cx);
        let mut row = RowBuilder::default();
        self.register_scroll_control(area, cx);
        for y in 0..area.height {
            let line = area.y + y;
            let index = self.offset + usize::from(y / stride);
            if index >= self.source.len() || y % stride != 0 {
                cx.fill(Rect::new(area.x, line, area.width, 1), self.style, ' ');
                continue;
            }
            let selected = self.selected == Some(index);
            let style = if selected { highlight } else { self.style };
            cx.fill(Rect::new(area.x, line, area.width, 1), style, ' ');
            self.source.row(index, &mut row);
            if let Some(controls) = self.controls {
                controls.register(
                    cx,
                    &Item {
                        index,
                        name: row.cells.first().map_or("", String::as_str),
                        role: AccessibilityRole::ListItem,
                        selected,
                        disabled: false,
                        shortcut: None,
                        mnemonic: None,
                        checked: self.chosen.as_ref().map(|chosen| chosen.contains(&index)),
                    },
                    Rect::new(area.x, line, area.width, 1),
                );
            }
            if selected {
                self.draw_gutter(cx, (area.x, line, gutter), style, marker_text, &look);
            }
            let mut x = (area.x + gutter).saturating_add(inset).min(end);
            let icon = self.icons.get(index).map(|(icon, icon_style)| {
                let draw = clip_display_prefix(icon, end.saturating_sub(x));
                (x, draw, decoration(style, *icon_style))
            });
            if let Some((at, draw, icon_style)) = icon {
                cx.put_str(at, line, draw, icon_style);
                x = x
                    .saturating_add(cell_width(draw))
                    .saturating_add(1)
                    .min(end);
            }
            let mark = self.marks.get(index).and_then(Option::as_ref).map(|mark| {
                let mark_x = end
                    .saturating_sub(self.mark_padding)
                    .saturating_sub(cell_width(&mark.0))
                    .max(area.x);
                (mark_x, mark)
            });
            let text_end = mark.map_or(end, |(mark_x, _)| mark_x);
            let text = row.cells.first().map_or("", String::as_str);
            let draw = clip_display_prefix(text, text_end.saturating_sub(x));
            cx.put_str(x, line, draw, style);
            if let Some((mark_x, (mark, mark_style))) = mark {
                let draw = clip_display_prefix(mark, end.saturating_sub(mark_x));
                cx.put_str(mark_x, line, draw, decoration(style, *mark_style));
            }
            #[cfg(feature = "graphite-text")]
            graphite::row(
                cx,
                Rect::new(area.x, line, area.width, 1),
                &graphite::Row {
                    selected,
                    base: self.style,
                    style,
                    bar: self
                        .highlight_symbol
                        .map(|(_, symbol_style)| decoration(style, symbol_style)),
                    icon: icon.map(|(at, draw, icon_style)| (at - area.x, draw, icon_style)),
                    text: (x - area.x, text_end - area.x, text),
                    mark: mark.map(|(mark_x, (mark, mark_style))| {
                        (
                            mark_x - area.x,
                            end.saturating_sub(self.mark_padding).saturating_sub(area.x),
                            mark.as_str(),
                            decoration(style, *mark_style),
                        )
                    }),
                },
            );
        }
    }

    fn measure(&self, avail: Size) -> Size {
        if avail.width == 0 || avail.height == 0 {
            return Size::new(0, 0);
        }
        let rows = u16::try_from(self.source.len()).unwrap_or(u16::MAX);
        Size::new(avail.width, rows.min(avail.height))
    }
}

fn cell_width(text: &str) -> u16 {
    u16::try_from(width(text)).unwrap_or(u16::MAX)
}

/// Rows per item: the item's row and `density.pad_y` blank rows after it.
fn stride(look: &Look) -> u16 {
    look.density().pad_y().unwrap_or(0).saturating_add(1)
}

fn decoration(row: Style, own: Style) -> Style {
    patch_style(Style::new().bg(row.bg), own)
}
