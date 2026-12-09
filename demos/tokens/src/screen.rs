// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Attrs, Color, Rect, Style};
use lunatui_layout::{Constraint, Layout};
use lunatui_widgets::{
    Alignment, Axis, Block, BorderType, Chart, Dataset, GraphType, LineGauge, LogView, Marker,
    Padding, Paragraph, RenderCx, StackedBar, Table, VecSource, Widget,
};

use crate::session::{Count, Session};

const BACKGROUND: Color = Color::Rgb(9, 16, 25);
pub(crate) const PANEL: Color = Color::Rgb(14, 25, 36);
const EDGE: Color = Color::Rgb(44, 66, 82);
pub(crate) const INK: Color = Color::Rgb(223, 237, 239);
const MUTED: Color = Color::Rgb(149, 177, 185);
const MINT: Color = Color::Rgb(102, 241, 176);
const LABELS: [&str; 4] = ["Cached input", "Fresh input", "Response", "Reasoning"];
const COLORS: [Color; 4] = [
    Color::Rgb(45, 152, 169),
    MINT,
    Color::Rgb(148, 174, 253),
    Color::Rgb(238, 204, 130),
];

fn style(fg: Color, bg: Color) -> Style {
    Style::new().fg(fg).bg(bg)
}

fn panel(cx: &mut RenderCx<'_>, area: Rect, title: &str) -> Rect {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(format!(" {title} "))
        .title_style(style(INK, PANEL).with_attrs(Attrs::new().set_bold(true)))
        .border_style(style(EDGE, PANEL))
        .style(style(INK, PANEL))
        .padding(Padding {
            left: 1,
            right: 1,
            ..Padding::ZERO
        });
    block.render(area, cx);
    block.inner(area)
}

fn draw_capacity(cx: &mut RenderCx<'_>, area: Rect, session: &Session) {
    let inside = panel(cx, area, "Window capacity");
    let Some(sample) = session.sample else {
        Paragraph::new("Waiting for usage records")
            .style(style(MUTED, PANEL))
            .render(inside, cx);
        return;
    };
    let used = sample.last_token_usage.total;
    let limit = sample.model_context_window;
    let used_text = Count(used).to_string();
    let limit_text = limit.map_or_else(|| "—".to_owned(), |limit| Count(limit).to_string());
    let remaining = limit.map_or_else(
        || "—".to_owned(),
        |limit| Count(limit.saturating_sub(used)).to_string(),
    );
    let percent = limit.map_or_else(
        || "—".to_owned(),
        |limit| format!("{:.1}%", 100.0 * f64::from(used) / f64::from(limit)),
    );
    let values = VecSource::from_rows(vec![vec![used_text, limit_text, remaining, percent]]);
    let columns = vec![Constraint::Fill(1); 4];
    let labels = ["In use", "Limit", "Available", "Used"].map(|label| (label, style(MUTED, PANEL)));
    Table::new(values, columns)
        .header(labels)
        .style(style(INK, PANEL).with_attrs(Attrs::new().set_bold(true)))
        .render(
            Rect::new(inside.x, inside.y, inside.width, inside.height.min(2)),
            cx,
        );

    if let Some(limit) = limit.filter(|_| inside.height > 3) {
        let bar = sample
            .last_token_usage
            .categories()
            .into_iter()
            .zip(COLORS)
            .fold(
                StackedBar::new(f64::from(limit)).empty_style(style(EDGE, PANEL)),
                |bar, (amount, color)| bar.part(f64::from(amount), color),
            );
        bar.render(
            Rect::new(inside.x, inside.y + 3, inside.width, inside.height - 3),
            cx,
        );
    }
}

fn draw_breakdown(cx: &mut RenderCx<'_>, area: Rect, session: &Session) {
    let inside = panel(cx, area, "Where tokens go");
    let Some(sample) = session.sample else {
        return;
    };
    let gauges = (inside.width >= 45).then_some(12);
    let gauge_width = gauges.unwrap_or(0);
    let table_area = Rect::new(
        inside.x,
        inside.y,
        inside.width - gauge_width,
        inside.height,
    );
    let mut rows = VecSource::new();
    for (label, tokens) in LABELS.into_iter().zip(sample.last_token_usage.categories()) {
        let share = sample.model_context_window.map_or_else(
            || "—".to_owned(),
            |limit| format!("{:.1}%", 100.0 * f64::from(tokens) / f64::from(limit)),
        );
        rows.push_row(vec![format!("▪ {label}"), Count(tokens).to_string(), share]);
    }
    Table::new(
        rows,
        vec![
            Constraint::Fill(1),
            Constraint::Length(10),
            Constraint::Length(10),
        ],
    )
    .header(["Category", "Tokens", "Window"].map(|label| (label, style(MUTED, PANEL))))
    .style(style(INK, PANEL))
    .alignments(vec![Alignment::Left, Alignment::Right, Alignment::Right])
    .cell_styles(|row: usize, col: usize| {
        if col == 0 {
            Style::new().fg(COLORS.get(row).copied().unwrap_or(INK))
        } else {
            Style::new()
        }
    })
    .render(table_area, cx);
    if let Some(limit) = sample.model_context_window.filter(|_| gauges.is_some()) {
        for (index, (tokens, color)) in
            (1..inside.height).zip(sample.last_token_usage.categories().into_iter().zip(COLORS))
        {
            let ratio = f32::from(
                u16::try_from(u64::from(tokens) * 1000 / u64::from(limit)).unwrap_or(u16::MAX),
            ) / 1000.0;
            LineGauge::new(ratio)
                .pixels(false)
                .filled_style(style(color, PANEL))
                .unfilled_style(style(EDGE, PANEL))
                .render(
                    Rect::new(
                        inside.x + table_area.width + 1,
                        inside.y + index,
                        gauge_width - 1,
                        1,
                    ),
                    cx,
                );
        }
    }
}

fn draw_growth(cx: &mut RenderCx<'_>, area: Rect, session: &Session) {
    let inside = panel(cx, area, "Context per turn");
    let mut points: Vec<_> = session
        .history
        .iter()
        .map(|&(turn, used)| (f64::from(turn), f64::from(used)))
        .collect();
    let Some(&(first, _)) = points.first() else {
        return;
    };
    let single = points.len() == 1;
    let (last, latest) = points.last().copied().unwrap_or((first, 0.0));
    let max = session
        .history
        .iter()
        .map(|point| point.1)
        .max()
        .unwrap_or(1);
    let limit = session
        .sample
        .and_then(|sample| sample.model_context_window);
    let ceiling = limit.unwrap_or(max).max(max).max(1);
    let end = last + 1.0;
    if !single {
        points.push((end, latest));
    }
    let cap = limit.map(|limit| [(first, f64::from(limit)), (end, f64::from(limit))]);
    let mut datasets = vec![
        Dataset::new(&points)
            .marker(Marker::Braille)
            .style(Style::new().fg(MINT))
            .graph_type(if single {
                GraphType::Scatter
            } else {
                GraphType::Step
            }),
    ];
    if !single {
        datasets.insert(
            0,
            Dataset::new(&points)
                .marker(Marker::Braille)
                .style(Style::new().fg(Color::Rgb(32, 82, 77)))
                .graph_type(GraphType::StepArea),
        );
    }
    if let Some(cap) = cap.as_ref() {
        datasets.push(
            Dataset::new(cap)
                .marker(Marker::Braille)
                .style(Style::new().fg(EDGE))
                .graph_type(GraphType::Line),
        );
    }
    let [first_label, last_label] = [format!("{first:.0}"), format!("{last:.0}")];
    let x_labels = if single {
        [first_label.as_str(), ""]
    } else {
        [first_label.as_str(), last_label.as_str()]
    };
    let max_label = Count(ceiling).to_string();
    Chart::new(&datasets)
        .background(style(INK, PANEL))
        .x_axis(
            Axis::new()
                .bounds([first, end])
                .labels(&x_labels)
                .style(style(EDGE, PANEL)),
        )
        .y_axis(
            Axis::new()
                .bounds([0.0, f64::from(ceiling)])
                .labels(&["0", &max_label])
                .style(style(EDGE, PANEL)),
        )
        .render(inside, cx);
}

pub(crate) fn draw(cx: &mut RenderCx<'_>, area: Rect, session: &Session, unavailable: bool) {
    Block::new().style(style(INK, BACKGROUND)).render(area, cx);
    let outer = Layout::vertical([
        Constraint::Length(2),
        Constraint::Length(7),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .split(area);
    let [header, capacity_area, body, footer] = outer.segments.as_slice() else {
        return;
    };
    Paragraph::new("  TOKENS  /  SESSION CONTEXT")
        .style(style(MINT, BACKGROUND).with_attrs(Attrs::new().set_bold(true)))
        .render(*header, cx);
    draw_capacity(cx, *capacity_area, session);

    if area.width >= 88 {
        let columns = Layout::horizontal([Constraint::Fill(4), Constraint::Fill(6)]).split(*body);
        if let [left, right] = columns.segments.as_slice() {
            let rows = Layout::vertical([Constraint::Length(8), Constraint::Fill(1)]).split(*left);
            if let [categories, events] = rows.segments.as_slice() {
                draw_breakdown(cx, *categories, session);
                LogView::new(&session.events).render(panel(cx, *events, "Session events"), cx);
            }
            draw_growth(cx, *right, session);
        }
    } else {
        let rows = Layout::vertical([
            Constraint::Length(7),
            Constraint::Fill(2),
            Constraint::Fill(1),
        ])
        .split(*body);
        if let [categories, chart, events] = rows.segments.as_slice() {
            draw_breakdown(cx, *categories, session);
            draw_growth(cx, *chart, session);
            LogView::new(&session.events).render(panel(cx, *events, "Session events"), cx);
        }
    }
    let status = if unavailable {
        "LOG UNAVAILABLE • RETRYING"
    } else {
        "FOLLOWING LOG"
    };
    Paragraph::new(format!("  {status}    •    q quit"))
        .style(style(MUTED, BACKGROUND))
        .render(*footer, cx);
}
