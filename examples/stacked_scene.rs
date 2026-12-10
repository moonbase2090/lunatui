// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Color, Rect, Style};
use lunatui_theme::Token;
use lunatui_widgets::{Paragraph, RenderCx, StackedBar, Widget};

const COLORS: [Color; 4] = [
    Color::Rgb(97, 175, 239),
    Color::Rgb(152, 195, 121),
    Color::Rgb(229, 192, 123),
    Color::Rgb(198, 120, 221),
];
const ROWS: [(&str, f64, [f64; 4]); 5] = [
    ("node-a", 64.0, [22.0, 14.0, 9.0, 6.0]),
    ("node-b", 64.0, [30.0, 12.0, 11.0, 4.0]),
    ("node-c", 32.0, [10.0, 8.0, 6.0, 3.0]),
    ("build-1", 128.0, [48.0, 31.0, 22.0, 15.0]),
    ("cache", 16.0, [3.0, 4.0, 2.0, 1.0]),
];
const LEGEND: [&str; 4] = ["app", "cache", "buffers", "shared"];

fn share(tick: u32, row: u32, part: u32, base: f64) -> f64 {
    let at = f64::from(tick) * 0.05 + f64::from(row) * 1.3 + f64::from(part) * 2.1;
    base * (1.0 + 0.35 * at.sin())
}

pub(super) fn draw(cx: &mut RenderCx<'_>, area: Rect, tick: u32) {
    let text = Style::new()
        .fg(cx.token(Token::TextPrimary))
        .bg(cx.token(Token::Surface0));
    let faint = Style::new()
        .fg(cx.token(Token::TextMuted))
        .bg(cx.token(Token::Surface0));
    let label = 10;
    let value = 8;
    let bar_width = area.width.saturating_sub(label + value + 2);
    let mut legend_x = area.x + label;
    for (name, color) in LEGEND.iter().zip(COLORS) {
        let swatch = Style::new().fg(color).bg(cx.token(Token::Surface0));
        let width = u16::try_from(name.len()).unwrap_or(0) + 3;
        Paragraph::new("■")
            .style(swatch)
            .render(Rect::new(legend_x, area.y, 1, 1), cx);
        Paragraph::new(*name)
            .style(text)
            .render(Rect::new(legend_x + 2, area.y, width, 1), cx);
        legend_x += width + 2;
    }
    for (index, (name, total, bases)) in (0_u32..).zip(ROWS.iter()) {
        let y = area.y + 2 + u16::try_from(index).unwrap_or(0) * 2;
        let mut bar = StackedBar::new(*total).empty_style(faint);
        let mut used = 0.0;
        for (part, (base, color)) in (0_u32..).zip(bases.iter().zip(COLORS)) {
            let amount = share(tick, index, part, *base);
            used += amount;
            bar = bar.part(amount, color);
        }
        Paragraph::new(*name)
            .style(text)
            .render(Rect::new(area.x, y, label, 1), cx);
        bar.render(Rect::new(area.x + label, y, bar_width, 1), cx);
        Paragraph::new(format!("{:>3.0}%", used.min(*total) / total * 100.0))
            .style(text)
            .render(Rect::new(area.x + label + bar_width + 1, y, value, 1), cx);
    }
}
