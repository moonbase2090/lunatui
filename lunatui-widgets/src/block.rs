// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Attrs, Color, Rect, Size, Style, clip_display_prefix, symbols::border, width};
use lunatui_theme::Theme;
use lunatui_theme::look::{FocusStyle, Glyphs, Look};

#[cfg(feature = "graphite-text")]
mod graphite;

use crate::borders::{BorderType, Borders};
use crate::padding::Padding;
use lunatui_runtime::{AccessibilityRole, ControlMetadata, HitId};

use crate::{RenderCx, Widget};

/// Horizontal alignment for block titles.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Alignment {
    /// Flush left in the title band.
    #[default]
    Left,
    /// Centered in the title band.
    Center,
    /// Flush right in the title band.
    Right,
}

/// Whether a title sits on the top or bottom edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TitlePosition {
    /// Top edge (default for [`Block::title`]).
    #[default]
    Top,
    /// Bottom edge.
    Bottom,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct TitleEntry {
    position: Option<TitlePosition>,
    text: String,
    alignment: Option<Alignment>,
    style: Option<Style>,
}

/// Bordered container with optional titles (ratatui `Block` parity).
#[derive(Clone, Debug)]
pub struct Block {
    titles: Vec<TitleEntry>,
    titles_style: Style,
    titles_alignment: Alignment,
    titles_position: TitlePosition,
    borders: Borders,
    border_style: Style,
    border_type: Option<BorderType>,
    style: Style,
    padding: Option<Padding>,
    title_inset: u16,
    control: Option<HitId>,
    focused: bool,
}

impl Default for Block {
    fn default() -> Self {
        Self::new()
    }
}

impl Block {
    /// Block with no borders.
    #[must_use]
    pub fn new() -> Self {
        Self {
            titles: Vec::new(),
            titles_style: Style::new(),
            titles_alignment: Alignment::Left,
            titles_position: TitlePosition::Top,
            borders: Borders::NONE,
            border_style: Style::new(),
            border_type: None,
            style: Style::new(),
            padding: None,
            title_inset: 0,
            control: None,
            focused: false,
        }
    }

    /// Block with all borders shown.
    #[must_use]
    pub fn bordered() -> Self {
        Self::new().borders(Borders::ALL)
    }

    /// Visible borders.
    #[must_use]
    pub fn borders(mut self, borders: Borders) -> Self {
        self.borders = borders;
        self
    }

    /// Border glyph style.
    #[must_use]
    pub fn border_style(mut self, style: Style) -> Self {
        self.border_style = style;
        self
    }

    /// Border symbol set from `border_type`.
    ///
    /// Without this call the block takes its border from the theme's `[shape]`
    /// table, starting from [`BorderType::Plain`]; with it, the theme's
    /// `border` and `radius` are ignored. `glyphs = "ascii"` applies either way.
    #[must_use]
    pub fn border_type(mut self, border_type: BorderType) -> Self {
        self.border_type = Some(border_type);
        self
    }

    /// Marks the block as the focused control, drawn in the theme's `[focus]` style.
    ///
    /// The classic look has no block focus style, so this changes nothing until a
    /// theme sets `focus.style` or `contrast = "high"`. Apps that honor
    /// `focus.visible = "keyboard"` pass `true` only after keyboard navigation.
    #[must_use]
    pub const fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Background style for the block area.
    #[must_use]
    pub fn style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Inner padding. Without it, [`Block::inner_for`] uses the theme's `[density]` padding.
    #[must_use]
    pub fn padding(mut self, padding: Padding) -> Self {
        self.padding = Some(padding);
        self
    }

    /// Default title alignment for titles without their own.
    #[must_use]
    pub fn title_alignment(mut self, alignment: Alignment) -> Self {
        self.titles_alignment = alignment;
        self
    }

    /// Default title position for [`Block::title`].
    #[must_use]
    pub fn title_position(mut self, position: TitlePosition) -> Self {
        self.titles_position = position;
        self
    }

    /// Style applied to every title line.
    #[must_use]
    pub fn title_style(mut self, style: Style) -> Self {
        self.titles_style = style;
        self
    }

    /// Adds a title using the default position.
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.titles.push(TitleEntry {
            position: None,
            text: title.into(),
            alignment: None,
            style: None,
        });
        self
    }

    /// Adds a top title with explicit alignment.
    #[must_use]
    pub fn title_top_aligned(mut self, title: impl Into<String>, alignment: Alignment) -> Self {
        self.titles.push(TitleEntry {
            position: Some(TitlePosition::Top),
            text: title.into(),
            alignment: Some(alignment),
            style: None,
        });
        self
    }

    /// Adds a title at `position` with its own alignment and style.
    ///
    /// `style` replaces [`Block::title_style`] for this title only.
    #[must_use]
    pub fn title_at(
        mut self,
        title: impl Into<String>,
        position: TitlePosition,
        alignment: Alignment,
        style: Style,
    ) -> Self {
        self.titles.push(TitleEntry {
            position: Some(position),
            text: title.into(),
            alignment: Some(alignment),
            style: Some(style),
        });
        self
    }

    /// Registers the block as a `Text` named control with id `id` when the frame has a hit map,
    /// so an agent can read its title: the first title is both the control's name and its value.
    /// A block without a title registers nothing.
    #[must_use]
    pub const fn control(mut self, id: HitId) -> Self {
        self.control = Some(id);
        self
    }

    /// Border cells kept between the left corner and left-aligned titles.
    ///
    /// The default of 0 starts the title right after the corner. With 1, a top
    /// title renders as `╭─ Title ─╮`. Centered and right-aligned titles are
    /// not moved.
    #[must_use]
    pub fn title_inset(mut self, cells: u16) -> Self {
        self.title_inset = cells;
        self
    }

    /// Content rectangle inside borders, titles, and padding.
    ///
    /// Ignores the theme; use [`Block::inner_for`] so `[density]` padding applies.
    #[must_use]
    pub fn inner(&self, area: Rect) -> Rect {
        self.inner_padded(area, self.padding.unwrap_or(Padding::ZERO))
    }

    /// Content rectangle for `theme`: like [`Block::inner`], but a block without its
    /// own [`Block::padding`] is padded by the theme's `density.pad_x` columns on
    /// each side and `density.pad_y` rows above and below. A theme without a
    /// `[density]` table gives the same rectangle as [`Block::inner`].
    #[must_use]
    pub fn inner_for(&self, area: Rect, theme: &Theme) -> Rect {
        let padding = self.padding.unwrap_or_else(|| {
            let density = theme.look().density();
            let x = density.pad_x().unwrap_or(0);
            let y = density.pad_y().unwrap_or(0);
            Padding {
                left: x,
                right: x,
                top: y,
                bottom: y,
            }
        });
        self.inner_padded(area, padding)
    }

    fn inner_padded(&self, area: Rect, padding: Padding) -> Rect {
        let mut inner = area;
        if self.borders.contains(Borders::LEFT) {
            inner.x = inner.x.saturating_add(1).min(inner.x + inner.width);
            inner.width = inner.width.saturating_sub(1);
        }
        if self.borders.contains(Borders::TOP) || self.has_title_at(TitlePosition::Top) {
            inner.y = inner.y.saturating_add(1).min(inner.y + inner.height);
            inner.height = inner.height.saturating_sub(1);
        }
        if self.borders.contains(Borders::RIGHT) {
            inner.width = inner.width.saturating_sub(1);
        }
        if self.borders.contains(Borders::BOTTOM) || self.has_title_at(TitlePosition::Bottom) {
            inner.height = inner.height.saturating_sub(1);
        }
        inner.x = inner.x.saturating_add(padding.left);
        inner.y = inner.y.saturating_add(padding.top);
        let horizontal = padding.left.saturating_add(padding.right);
        let vertical = padding.top.saturating_add(padding.bottom);
        inner.width = inner.width.saturating_sub(horizontal);
        inner.height = inner.height.saturating_sub(vertical);
        inner
    }

    /// Border glyphs and style after the theme's shape and, when focused, focus style.
    fn border_look(&self, look: &Look, cx: &RenderCx<'_>) -> (border::Set<'static>, Style) {
        let base = self.border_type.unwrap_or(BorderType::Plain);
        let mut set = match self.border_type {
            Some(explicit) if look.shape().glyphs() != Some(Glyphs::Ascii) => explicit.border_set(),
            _ => base.themed(look.shape()),
        };
        let Some(focus) = self.focused.then(|| look.focus_style()).flatten() else {
            return (set, self.border_style);
        };
        let ascii = look.glyphs() == Glyphs::Ascii;
        if set == crate::BLANK_BORDER && matches!(focus, FocusStyle::Outline | FocusStyle::Glow) {
            set = if ascii {
                crate::ASCII_BORDER
            } else {
                border::PLAIN
            };
        }
        if focus == FocusStyle::Thick {
            set = if ascii {
                crate::ASCII_BORDER
            } else {
                border::THICK
            };
        }
        let ring = cx.token(look.focus().token());
        let mut style = self.border_style.fg(ring);
        if matches!(focus, FocusStyle::Thick | FocusStyle::Glow) || ascii {
            style = style.with_attrs(style.attrs.set_bold(true));
        }
        if focus == FocusStyle::Glow
            && let Some(tint) = self.glow_tint(look, ring, cx)
        {
            style = style.bg(tint);
        }
        match focus {
            FocusStyle::Outline | FocusStyle::Thick | FocusStyle::Glow => (set, style),
            // The other styles add their own mark and keep the resting border.
            _ => (set, self.border_style),
        }
    }

    /// Focus marks drawn over the border: underline, bracket, bar and the glow tint.
    fn render_focus(&self, area: Rect, look: &Look, cx: &mut RenderCx<'_>) {
        let Some(focus) = self.focused.then(|| look.focus_style()).flatten() else {
            return;
        };
        let ascii = look.glyphs() == Glyphs::Ascii;
        let ring = cx.token(look.focus().token());
        let mark = Style::new()
            .fg(ring)
            .bg(self.style.bg)
            .with_attrs(Attrs::new().set_bold(true));
        let left = area.x;
        let right = area.x.saturating_add(area.width.saturating_sub(1));
        let bottom = area.y.saturating_add(area.height.saturating_sub(1));
        match focus {
            FocusStyle::Underline => {
                let glyph = if ascii { "=" } else { "━" };
                for x in left..=right {
                    cx.put_str(x, bottom, glyph, mark);
                }
            }
            FocusStyle::Bracket if area.width >= 2 => {
                let middle = area.y.saturating_add(area.height.saturating_sub(1) / 2);
                cx.put_str(left, middle, "[", mark);
                cx.put_str(right, middle, "]", mark);
            }
            FocusStyle::Bar => {
                let glyph = if ascii { "|" } else { "▌" };
                for y in area.y..=bottom {
                    cx.put_str(left, y, glyph, mark);
                }
            }
            _ => {}
        }
    }

    /// The glow tint: the block's background (or `surface.0`) mixed toward the
    /// focus color by `focus.glow` percent. Only RGB colors can be mixed, so in 256
    /// and 16 colors there is no tint and the bold focus border is the mark.
    fn glow_tint(&self, look: &Look, ring: Color, cx: &RenderCx<'_>) -> Option<Color> {
        let base = match self.style.bg {
            Color::Default => cx.token(lunatui_theme::Token::Surface0),
            bg => bg,
        };
        lunatui_theme::look::mix_rgb(base, ring, look.focus().glow())
    }

    fn has_title_at(&self, position: TitlePosition) -> bool {
        self.titles
            .iter()
            .any(|entry| entry.position.unwrap_or(self.titles_position) == position)
    }

    fn render_borders(
        &self,
        area: Rect,
        set: border::Set<'static>,
        border_style: Style,
        cx: &mut RenderCx<'_>,
    ) {
        let left = area.x;
        let top = area.y;
        let right = area.x.saturating_add(area.width.saturating_sub(1));
        let bottom = area.y.saturating_add(area.height.saturating_sub(1));

        if self.borders.contains(Borders::LEFT) {
            for y in top..=bottom {
                put_symbol(cx, left, y, set.vertical_left, border_style);
            }
        }
        if self.borders.contains(Borders::TOP) {
            for x in left..=right {
                put_symbol(cx, x, top, set.horizontal_top, border_style);
            }
        }
        if self.borders.contains(Borders::RIGHT) {
            for y in top..=bottom {
                put_symbol(cx, right, y, set.vertical_right, border_style);
            }
        }
        if self.borders.contains(Borders::BOTTOM) {
            for x in left..=right {
                put_symbol(cx, x, bottom, set.horizontal_bottom, border_style);
            }
        }

        let corners = [
            (Borders::LEFT | Borders::TOP, left, top, set.top_left),
            (Borders::RIGHT | Borders::TOP, right, top, set.top_right),
            (
                Borders::LEFT | Borders::BOTTOM,
                left,
                bottom,
                set.bottom_left,
            ),
            (
                Borders::RIGHT | Borders::BOTTOM,
                right,
                bottom,
                set.bottom_right,
            ),
        ];
        for (mask, x, y, sym) in corners {
            if self.borders.contains_all(mask) {
                put_symbol(cx, x, y, sym, border_style);
            }
        }
    }

    fn render_titles(&self, area: Rect, cx: &mut RenderCx<'_>) {
        self.render_titles_at(TitlePosition::Top, area, cx);
        self.render_titles_at(TitlePosition::Bottom, area, cx);
    }

    fn render_titles_at(&self, position: TitlePosition, area: Rect, cx: &mut RenderCx<'_>) {
        self.render_aligned_titles(position, Alignment::Left, area, cx);
        self.render_aligned_titles(position, Alignment::Center, area, cx);
        self.render_aligned_titles(position, Alignment::Right, area, cx);
    }

    fn render_aligned_titles(
        &self,
        position: TitlePosition,
        alignment: Alignment,
        area: Rect,
        cx: &mut RenderCx<'_>,
    ) {
        self.visit_titles(position, alignment, area, |placement| {
            put_symbol(
                cx,
                placement.x,
                placement.y,
                placement.text,
                placement.style,
            );
        });
    }

    fn visit_titles<'a>(
        &'a self,
        position: TitlePosition,
        alignment: Alignment,
        area: Rect,
        mut visit: impl FnMut(Placement<'a>),
    ) {
        let band = self.titles_band(area, position);
        if band.width == 0 {
            return;
        }
        let matching = || {
            self.titles
                .iter()
                .filter(move |entry| entry.position.unwrap_or(self.titles_position) == position)
                .filter(move |entry| entry.alignment.unwrap_or(self.titles_alignment) == alignment)
        };
        if matching().next().is_none() {
            return;
        }
        let total = || {
            matching()
                .map(|entry| title_width(entry).saturating_add(1))
                .fold(0_u16, u16::saturating_add)
                .saturating_sub(1)
        };
        let mut x = match alignment {
            Alignment::Left => band.x.saturating_add(self.title_inset.min(band.width)),
            Alignment::Center => band
                .x
                .saturating_add(band.width.saturating_sub(total()) / 2),
            Alignment::Right => band.x.saturating_add(band.width.saturating_sub(total())),
        };
        for (index, entry) in matching().enumerate() {
            if index > 0 {
                x = x.saturating_add(1);
            }
            if x >= band.x + band.width {
                break;
            }
            let remaining = band.x + band.width - x;
            let text = clip_display_prefix(&entry.text, remaining);
            let w = str_display_width(text);
            if w == 0 {
                break;
            }
            visit(Placement {
                x,
                y: band.y,
                text,
                style: entry.style.unwrap_or(self.titles_style),
            });
            x = x.saturating_add(w);
        }
    }

    #[cfg(feature = "popup")]
    pub(crate) fn render_with_title(&self, area: Rect, title: &str, cx: &mut RenderCx<'_>) {
        self.render(area, cx);
        if area.width == 0 || area.height == 0 {
            return;
        }
        let band = self.titles_band(area, self.titles_position);
        if band.width == 0 {
            return;
        }
        let x = band.x.saturating_add(self.title_inset.min(band.width));
        let text = clip_display_prefix(title, band.x + band.width - x);
        put_symbol(cx, x, band.y, text, self.titles_style);
    }

    fn register_title(&self, area: Rect, cx: &mut RenderCx<'_>) {
        let Some(id) = self.control else {
            return;
        };
        let Some(title) = self
            .titles
            .iter()
            .find(|entry| !entry.text.trim().is_empty())
        else {
            return;
        };
        cx.register_control(Some(id), area, 0, || {
            ControlMetadata::new(title.text.as_str(), AccessibilityRole::Text)
                .value(title.text.as_str())
        });
    }

    fn titles_band(&self, area: Rect, position: TitlePosition) -> Rect {
        let left_border = u16::from(self.borders.contains(Borders::LEFT));
        let right_border = u16::from(self.borders.contains(Borders::RIGHT));
        let y = match position {
            TitlePosition::Top => area.y,
            TitlePosition::Bottom => area.y.saturating_add(area.height.saturating_sub(1)),
        };
        Rect {
            x: area.x.saturating_add(left_border),
            y,
            width: area
                .width
                .saturating_sub(left_border)
                .saturating_sub(right_border),
            height: 1,
        }
    }
}

impl Widget for Block {
    fn render(&self, area: Rect, cx: &mut RenderCx<'_>) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        cx.set_style(area, self.style);
        self.register_title(area, cx);
        #[cfg(feature = "graphite-text")]
        if graphite::paint(self, area, cx) {
            return;
        }
        let look = *cx.theme().look();
        let (set, border_style) = self.border_look(&look, cx);
        self.render_borders(area, set, border_style, cx);
        self.render_focus(area, &look, cx);
        self.render_titles(area, cx);
    }

    fn measure(&self, avail: Size) -> Size {
        Size::new(2, 2).clamp(avail)
    }
}

struct Placement<'a> {
    x: u16,
    y: u16,
    text: &'a str,
    style: Style,
}

fn title_width(entry: &TitleEntry) -> u16 {
    str_display_width(&entry.text)
}

fn str_display_width(text: &str) -> u16 {
    u16::try_from(width(text)).unwrap_or(u16::MAX)
}

fn put_symbol(cx: &mut RenderCx<'_>, x: u16, y: u16, text: &str, style: Style) {
    if !text.is_empty() {
        cx.put_str(x, y, text, style);
    }
}

#[cfg(all(test, feature = "popup"))]
mod tests {
    use lunatui_core::{Cell, ClusterTable, Color, Grid, Rect, Style};
    use lunatui_theme::{Theme, Variant};

    use super::{Block, TitlePosition};
    use crate::{BorderType, RenderCx, Widget};

    fn draw(paint: impl Fn(&mut RenderCx<'_>)) -> Vec<(String, Vec<Style>)> {
        let theme = Theme::builtin(Variant::Dark);
        let mut grid = Grid::new(16, 5);
        let mut clusters = ClusterTable::new();
        let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme);
        for y in 0..5 {
            cx.put_str(0, y, "................", Style::new());
        }
        paint(&mut cx);
        (0..5)
            .map(|y| {
                let styles = (0..16)
                    .map(|x| grid.get(x, y).map(Cell::style).unwrap_or_default())
                    .collect();
                (grid.row_display(y, &clusters), styles)
            })
            .collect()
    }

    #[test]
    fn a_borrowed_title_draws_like_an_owned_one() {
        let mut compared = 0;
        for title in ["", "Deploy", "Deploy settings", "日本語ab"] {
            for position in [TitlePosition::Top, TitlePosition::Bottom] {
                for inset in 0..4 {
                    for width in 0..14 {
                        for height in 0..4 {
                            let area = Rect::new(1, 1, width, height);
                            let block = Block::bordered()
                                .border_type(BorderType::Rounded)
                                .title_position(position)
                                .title_inset(inset)
                                .title_style(Style::new().fg(Color::Rgb(9, 8, 7)));
                            let owned = block.clone().title(title);
                            let expected = draw(|cx| owned.render(area, cx));
                            let actual = draw(|cx| block.render_with_title(area, title, cx));
                            assert_eq!(
                                actual, expected,
                                "{title:?} {position:?} inset {inset} {width}x{height}"
                            );
                            compared += 1;
                        }
                    }
                }
            }
        }
        assert_eq!(compared, 4 * 2 * 4 * 14 * 4);
    }
}
