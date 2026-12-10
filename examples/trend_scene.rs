// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Attrs, Rect, Style};
use lunatui_layout::Constraint;
use lunatui_theme::Token;
use lunatui_widgets::{Alignment, RenderCx, Table, VecSource, Widget, braille_trend};

const SERVICES: [(&str, f64, f64, f64); 8] = [
    ("api-gateway", 180.0, 40.0, 0.7),
    ("auth", 95.0, 14.0, 1.1),
    ("billing", 340.0, 90.0, 0.5),
    ("checkout", 410.0, 120.0, 0.9),
    ("images", 230.0, 60.0, 1.3),
    ("ledger", 265.0, 35.0, 0.6),
    ("search", 145.0, 50.0, 1.7),
    ("sessions", 60.0, 10.0, 0.8),
];

fn latency(tick: u32, index: u32, base: f64, swing: f64, pace: f64, back: u32) -> f64 {
    let at = (f64::from(tick) - f64::from(back)) * 0.09 * pace + f64::from(index);
    base + swing * (at.sin() * 0.7 + (at * 2.3).cos() * 0.3)
}

pub(super) fn draw(cx: &mut RenderCx<'_>, area: Rect, tick: u32) {
    let text = Style::new()
        .fg(cx.token(Token::TextPrimary))
        .bg(cx.token(Token::Surface0));
    let header = text.with_attrs(Attrs::new().set_bold(true));
    let trend = Style::new()
        .fg(cx.token(Token::Accent))
        .bg(cx.token(Token::Surface0));
    let mut rows = Vec::new();
    let mut styles = Vec::new();
    for (index, (name, base, swing, pace)) in (0_u32..).zip(SERVICES.iter()) {
        let history: Vec<f64> = (0..48_u32)
            .map(|back| latency(tick, index, *base, *swing, *pace, 47 - back))
            .collect();
        let now = history.last().copied().unwrap_or(0.0);
        rows.push(vec![
            (*name).to_string(),
            format!("{now:.0}  "),
            braille_trend(&history, 24, None),
        ]);
        styles.push(vec![text, text, trend]);
    }
    Table::new(
        VecSource::from_rows(rows),
        vec![
            Constraint::Length(16),
            Constraint::Length(10),
            Constraint::Length(26),
        ],
    )
    .header(["Service", "p95 ms  ", "Last 48 s"].map(|title| (title, header)))
    .style(text)
    .alignments(vec![Alignment::Left, Alignment::Right, Alignment::Left])
    .cell_styles(styles)
    .render(area, cx);
}
