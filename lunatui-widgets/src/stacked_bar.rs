// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Color, Rect, Size, Style};

use crate::nearest_step::nearest_step;
use crate::{RenderCx, Widget};

const EIGHTHS: [char; 8] = ['▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Part {
    amount: f64,
    color: Color,
}

/// A bar split into colored parts, each as wide as its share of the whole, with a dotted tail
/// for what is left over.
///
/// Parts meet inside a cell: the cell is an eighth block in the color of the part before the
/// edge on the color of the part after it, so each edge lands to an eighth of a cell. The bar
/// fills every row of its area. The part colors are the caller's, so a bar can use a dozen
/// shades. The tail past the last part is drawn as `·` in [`empty_style`](Self::empty_style),
/// or left blank with [`dotted`](Self::dotted) set to false.
///
/// ```
/// use lunatui_core::{ClusterTable, Color, Grid, Rect};
/// use lunatui_theme::{Theme, Variant};
/// use lunatui_widgets::{RenderCx, StackedBar, Widget};
///
/// let theme = Theme::builtin(Variant::Dark);
/// let mut grid = Grid::new(8, 1);
/// let mut clusters = ClusterTable::new();
/// let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme);
/// StackedBar::new(8.0)
///     .part(2.0, Color::Rgb(0, 200, 120))
///     .part(3.0, Color::Rgb(0, 120, 200))
///     .render(Rect::new(0, 0, 8, 1), &mut cx);
/// assert_eq!(grid.row_display(0, &clusters), "     ···");
/// ```
#[derive(Clone, Debug, PartialEq)]
pub struct StackedBar {
    total: f64,
    parts: Vec<Part>,
    empty: Style,
    dotted: bool,
}

impl StackedBar {
    /// A bar whose full width stands for `total`. A `total` that is not above zero, or is NaN,
    /// draws only the tail.
    #[must_use]
    pub fn new(total: f64) -> Self {
        Self {
            total: if total > 0.0 { total } else { 0.0 },
            parts: Vec::new(),
            empty: Style::new(),
            dotted: true,
        }
    }

    /// Adds a part of `amount` in `color` after the parts already there. Negative and NaN
    /// amounts count as zero, and the part that runs past `total` is cut off at the end of the
    /// bar.
    #[must_use]
    pub fn part(mut self, amount: f64, color: Color) -> Self {
        self.parts.push(Part {
            amount: if amount > 0.0 { amount } else { 0.0 },
            color,
        });
        self
    }

    /// The style of the tail: its foreground is the dots and its background the cells behind
    /// them.
    #[must_use]
    pub const fn empty_style(mut self, style: Style) -> Self {
        self.empty = style;
        self
    }

    /// Draws `·` across the tail (the default), or leaves it blank.
    #[must_use]
    pub const fn dotted(mut self, dotted: bool) -> Self {
        self.dotted = dotted;
        self
    }

    /// The whole percentage of the bar the parts cover, never above 100.
    #[must_use]
    pub fn percent(&self) -> u8 {
        if self.total <= 0.0 {
            return 0;
        }
        let used: f64 = self.parts.iter().map(|part| part.amount).sum();
        u8::try_from(nearest_step(100, used / self.total)).unwrap_or(100)
    }

    fn edges(&self, width: u16) -> Vec<(u32, Color)> {
        let cells = f64::from(width) * 8.0;
        let mut edges = Vec::with_capacity(self.parts.len());
        let mut used = 0.0;
        let mut at = 0_u32;
        for part in &self.parts {
            used += part.amount;
            let end = if self.total > 0.0 {
                (used / self.total).min(1.0) * cells
            } else {
                0.0
            };
            #[expect(
                clippy::cast_possible_truncation,
                clippy::cast_sign_loss,
                reason = "the edge is rounded and held between zero and eight times the width"
            )]
            let end = end.round() as u32;
            if end > at {
                edges.push((end, part.color));
                at = end;
            }
        }
        edges
    }
}

impl Widget for StackedBar {
    fn render(&self, area: Rect, cx: &mut RenderCx<'_>) {
        if area.width == 0 || area.height == 0 {
            return;
        }
        let edges = self.edges(area.width);
        let empty_bg = self.empty.bg;
        let dot = self.empty;
        for x in 0..area.width {
            let start = u32::from(x) * 8;
            let end = start + 8;
            let before = edges.iter().position(|edge| edge.0 > start);
            let style_and_glyph = match before {
                None => (dot, if self.dotted { '·' } else { ' ' }),
                Some(index) => {
                    let (edge, color) = edges[index];
                    if edge >= end {
                        (Style::new().bg(color), ' ')
                    } else {
                        let next = edges.get(index + 1).map(|next| next.1);
                        let covered = usize::try_from(edge - start).unwrap_or(8);
                        let glyph = EIGHTHS[covered.saturating_sub(1).min(7)];
                        let behind = next.unwrap_or(empty_bg);
                        (Style::new().fg(color).bg(behind), glyph)
                    }
                }
            };
            let glyph = style_and_glyph.1;
            let mut text = [0_u8; 4];
            let text = glyph.encode_utf8(&mut text);
            for row in 0..area.height {
                cx.put_str(area.x + x, area.y + row, text, style_and_glyph.0);
            }
        }
    }

    fn measure(&self, avail: Size) -> Size {
        if avail.width == 0 || avail.height == 0 {
            return Size::new(0, 0);
        }
        Size::new(avail.width, 1)
    }

    fn control_range(&self) -> Option<lunatui_runtime::ControlRange> {
        Some(lunatui_runtime::ControlRange::new(
            0,
            100,
            i64::from(self.percent()),
        ))
    }
}
