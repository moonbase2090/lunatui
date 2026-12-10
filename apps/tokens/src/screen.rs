// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Attrs, Color, Rect, Style};
use lunatui_layout::{Constraint, Layout};
use lunatui_widgets::{
    Alignment, Axis, Block, BorderType, Chart, Dataset, GraphType, LineGauge, LogView, Marker,
    Padding, Paragraph, RenderCx, StackedBar, Table, VecSource, Widget, braille_trend,
};

use crate::session::{Count, Session};

pub(crate) const BACKGROUND: Color = Color::Rgb(5, 15, 14);
pub(crate) const INK: Color = Color::Rgb(213, 232, 226);
pub(crate) const GREEN: Color = Color::Rgb(52, 201, 140);
pub(crate) const YELLOW: Color = Color::Rgb(214, 204, 100);
pub(crate) const RED: Color = Color::Rgb(226, 98, 96);
const EDGE: Color = Color::Rgb(34, 58, 54);
const MUTED: Color = Color::Rgb(112, 143, 135);
const TRACK: Color = Color::Rgb(14, 28, 28);
const LABELS: [&str; 4] = ["Cached input", "Fresh input", "Response", "Reasoning"];
const STOPS: [[u8; 3]; 5] = [
    [52, 201, 140],
    [56, 150, 140],
    [70, 110, 150],
    [80, 96, 112],
    [54, 64, 68],
];
const TREND_CELLS: u16 = 10;

fn style(fg: Color, bg: Color) -> Style {
    Style::new().fg(fg).bg(bg)
}

fn bold(fg: Color, bg: Color) -> Style {
    style(fg, bg).with_attrs(Attrs::new().set_bold(true))
}

fn ramp(step: u16) -> Color {
    let band = (step / 10).min(3);
    let weight = step - band * 10;
    let left = STOPS[usize::from(band)];
    let right = STOPS[usize::from(band + 1)];
    let [r, g, b] = std::array::from_fn(|channel| {
        let low = u16::from(left[channel]) * (10 - weight);
        let high = u16::from(right[channel]) * weight;
        u8::try_from((low + high + 5) / 10).unwrap_or_default()
    });
    Color::Rgb(r, g, b)
}

fn pressure(used: u32, limit: u32) -> Color {
    let percent = u64::from(used) * 100 / u64::from(limit);
    match percent {
        95.. => RED,
        85..=94 => YELLOW,
        _ => GREEN,
    }
}

fn signed(delta: i64) -> String {
    let sign = match delta.cmp(&0) {
        std::cmp::Ordering::Less => "-",
        std::cmp::Ordering::Equal => "",
        std::cmp::Ordering::Greater => "+",
    };
    let amount = u32::try_from(delta.unsigned_abs()).unwrap_or(u32::MAX);
    format!("{sign}{}", Count(amount))
}

fn panel(cx: &mut RenderCx<'_>, area: Rect, title: &str) -> Rect {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(format!(" {title} "))
        .title_style(style(INK, BACKGROUND))
        .border_style(style(EDGE, BACKGROUND))
        .style(style(INK, BACKGROUND))
        .padding(Padding {
            left: 1,
            right: 1,
            ..Padding::ZERO
        });
    block.render(area, cx);
    block.inner(area)
}

fn draw_capacity(cx: &mut RenderCx<'_>, area: Rect, session: &Session) {
    let inside = panel(cx, area, "WINDOW CAPACITY");
    let Some(sample) = session.sample else {
        Paragraph::new("Waiting for usage records")
            .style(style(MUTED, BACKGROUND))
            .render(inside, cx);
        return;
    };
    let used = sample.last_token_usage.total;
    let limit = sample.model_context_window;
    let remaining = limit.map_or_else(
        || "—".to_owned(),
        |limit| Count(limit.saturating_sub(used)).to_string(),
    );
    let percent = limit.map_or_else(
        || "—".to_owned(),
        |limit| format!("{:.1}%", 100.0 * f64::from(used) / f64::from(limit)),
    );
    let values = VecSource::from_rows(vec![vec![
        Count(used).to_string(),
        limit.map_or_else(|| "—".to_owned(), |limit| Count(limit).to_string()),
        remaining,
        percent,
        Count(session.compactions).to_string(),
        session
            .burn_per_minute()
            .map_or_else(|| "—".to_owned(), |rate| rounded_count(rate).to_string()),
    ]]);
    let load = limit.map_or(INK, |limit| pressure(used, limit));
    Table::new(values, vec![Constraint::Fill(1); 6])
        .header(
            [
                "In use",
                "Limit",
                "Available",
                "Used",
                "Compactions",
                "Burn / min",
            ]
            .map(|label| (label, style(MUTED, BACKGROUND))),
        )
        .style(bold(INK, BACKGROUND))
        .cell_styles(move |_, column| {
            if column == 3 {
                bold(load, BACKGROUND)
            } else {
                Style::new()
            }
        })
        .render(
            Rect::new(inside.x, inside.y, inside.width, inside.height.min(2)),
            cx,
        );

    if let Some(limit) = limit.filter(|_| inside.height > 2) {
        let segment = f64::from(used.min(limit)) / 41.0;
        let bar = (0..=40).fold(
            StackedBar::new(f64::from(limit)).empty_style(style(EDGE, TRACK)),
            |bar, step| bar.part(segment, ramp(step)),
        );
        bar.render(
            Rect::new(inside.x, inside.y + 2, inside.width, inside.height - 2),
            cx,
        );
    }
}

#[expect(
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation,
    reason = "nonnegative token count rounded for display"
)]
fn rounded_count(value: f64) -> Count<u64> {
    Count(value.round() as u64)
}

#[expect(
    clippy::cast_precision_loss,
    reason = "bar segments use proportional screen widths"
)]
fn draw_models(cx: &mut RenderCx<'_>, area: Rect, models: &[(String, u64)]) {
    let inside = panel(cx, area, "SESSION MIX BY MODEL");
    let total = models.iter().map(|(_, count)| *count as f64).sum();
    let bar = models.iter().zip([0, 10, 20, 30, 5, 15, 25, 35]).fold(
        StackedBar::new(total).empty_style(style(EDGE, TRACK)),
        |bar, ((_, count), step)| bar.part(*count as f64, ramp(step)),
    );
    bar.render(Rect::new(inside.x, inside.y, inside.width, 1), cx);
    if inside.height > 1 {
        let labels = models
            .iter()
            .map(|(model, count)| format!("{model} {}", Count(*count)))
            .collect::<Vec<_>>()
            .join("  ·  ");
        Paragraph::new(labels).style(style(INK, BACKGROUND)).render(
            Rect::new(inside.x, inside.y + 1, inside.width, inside.height - 1),
            cx,
        );
    }
}

fn category_trend(session: &Session, index: usize) -> String {
    let values: Vec<_> = session
        .trend
        .iter()
        .map(|sample| f64::from(sample[index]))
        .collect();
    let (low, high) = values
        .iter()
        .fold((f64::INFINITY, 0.0_f64), |(low, high), value| {
            (low.min(*value), high.max(*value))
        });
    braille_trend(&values, TREND_CELLS, Some((low, high.max(low + 16.0))))
}

fn draw_breakdown(cx: &mut RenderCx<'_>, area: Rect, session: &Session) {
    let inside = panel(cx, area, "WHERE TOKENS GO");
    let Some(sample) = session.sample else {
        return;
    };
    let show_share = inside.width >= 54;
    let gauge_width = if inside.width >= 65 { 11 } else { 0 };
    let table_area = Rect::new(
        inside.x,
        inside.y,
        inside.width - gauge_width,
        inside.height,
    );
    let categories = sample.last_token_usage.categories();
    let colors = [ramp(0), ramp(10), ramp(20), ramp(30)];
    let previous = session
        .trend
        .iter()
        .rev()
        .nth(1)
        .copied()
        .unwrap_or(categories);
    let mut columns = vec![
        Constraint::Length(2),
        Constraint::Fill(1),
        Constraint::Length(10),
    ];
    let mut labels = vec!["", "Category", "Tokens"];
    let mut alignments = vec![Alignment::Left, Alignment::Left, Alignment::Right];
    if show_share {
        columns.push(Constraint::Length(8));
        labels.push("Window");
        alignments.push(Alignment::Right);
    }
    columns.extend([Constraint::Length(12), Constraint::Length(10)]);
    labels.extend(["Trend", "Change"]);
    alignments.extend([Alignment::Right, Alignment::Right]);

    let mut rows = VecSource::new();
    for (index, (label, used)) in LABELS.into_iter().zip(categories).enumerate() {
        let mut row = vec!["▪".to_owned(), label.to_owned(), Count(used).to_string()];
        if show_share {
            row.push(sample.model_context_window.map_or_else(
                || "—".to_owned(),
                |limit| format!("{:.1}%", 100.0 * f64::from(used) / f64::from(limit)),
            ));
        }
        row.push(category_trend(session, index));
        row.push(signed(i64::from(used) - i64::from(previous[index])));
        rows.push_row(row);
    }
    let trend_column = columns.len() - 2;
    Table::new(rows, columns)
        .header(
            labels
                .into_iter()
                .map(|label| (label, style(MUTED, BACKGROUND))),
        )
        .style(style(INK, BACKGROUND))
        .alignments(alignments)
        .cell_styles(|row: usize, column| {
            if column == 0 {
                Style::new().fg(colors.get(row).copied().unwrap_or(INK))
            } else if column == trend_column {
                Style::new().fg(GREEN)
            } else {
                Style::new()
            }
        })
        .render(table_area, cx);

    if let Some(limit) = sample.model_context_window.filter(|_| gauge_width != 0) {
        for (index, (used, color)) in (1..inside.height).zip(categories.into_iter().zip(colors)) {
            let permille = u64::from(used) * 1000 / u64::from(limit);
            let ratio = f32::from(u16::try_from(permille.min(1000)).unwrap_or(1000)) / 1000.0;
            LineGauge::new(ratio)
                .pixels(false)
                .filled_style(style(color, BACKGROUND))
                .unfilled_style(style(EDGE, BACKGROUND))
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

fn draw_turns(cx: &mut RenderCx<'_>, area: Rect, session: &Session) {
    let inside = panel(cx, area, "RECENT TURNS");
    let rows = session
        .history
        .iter()
        .rev()
        .take(usize::from(inside.height.saturating_sub(1)));
    let values = VecSource::from_rows(
        rows.map(|turn| {
            vec![
                Count(turn.number).to_string(),
                Count(turn.latest).to_string(),
                signed(i64::from(turn.latest) - i64::from(turn.start)),
                Count(turn.samples).to_string(),
            ]
        })
        .collect(),
    );
    Table::new(
        values,
        vec![
            Constraint::Length(8),
            Constraint::Fill(1),
            Constraint::Length(11),
            Constraint::Length(10),
        ],
    )
    .header(
        ["Turn", "In window", "Net change", "Updates"]
            .map(|label| (label, style(MUTED, BACKGROUND))),
    )
    .style(style(INK, BACKGROUND))
    .odd_row_style(style(INK, TRACK))
    .alignments(vec![
        Alignment::Left,
        Alignment::Right,
        Alignment::Right,
        Alignment::Right,
    ])
    .render(inside, cx);
}

fn scale_ceiling(peak: u32, limit: Option<u32>) -> u32 {
    let magnitude = 10_u32.pow(peak.max(1).ilog10());
    let step = magnitude.div_ceil(2);
    let rounded = peak
        .saturating_add(step / 4)
        .div_ceil(step)
        .saturating_mul(step);
    limit
        .map_or(rounded, |limit| rounded.min(limit))
        .max(peak)
        .max(1)
}

fn draw_growth(cx: &mut RenderCx<'_>, area: Rect, session: &Session) {
    let inside = panel(cx, area, "CONTEXT PER TURN");
    let shown = usize::from(inside.width.saturating_sub(8) / 2).max(2);
    let turns = session
        .history
        .iter()
        .skip(session.history.len().saturating_sub(shown));
    let peak = turns.clone().map(|turn| turn.latest).max().unwrap_or(0);
    let mut points: Vec<_> = turns
        .map(|turn| (f64::from(turn.number), f64::from(turn.latest)))
        .collect();
    let Some(&(first, _)) = points.first() else {
        return;
    };
    let single = points.len() == 1;
    let (last, latest) = points.last().copied().unwrap_or((first, 0.0));
    let limit = session
        .sample
        .and_then(|sample| sample.model_context_window);
    let ceiling = scale_ceiling(peak, limit);
    let end = last + 1.0;
    if !single {
        points.push((end, latest));
    }
    let cap = limit
        .filter(|limit| *limit <= ceiling)
        .map(|limit| [(first, f64::from(limit)), (end, f64::from(limit))]);
    let mut datasets = Vec::new();
    if !single {
        datasets.push(
            Dataset::new(&points)
                .marker(Marker::Braille)
                .style(Style::new().fg(Color::Rgb(23, 69, 54)))
                .graph_type(GraphType::StepArea),
        );
    }
    datasets.push(
        Dataset::new(&points)
            .marker(Marker::Braille)
            .style(Style::new().fg(GREEN))
            .graph_type(if single {
                GraphType::Scatter
            } else {
                GraphType::Step
            }),
    );
    if let Some(cap) = cap.as_ref() {
        datasets.push(
            Dataset::new(cap)
                .marker(Marker::Braille)
                .style(Style::new().fg(EDGE))
                .graph_type(GraphType::Line),
        );
    }
    let [first_label, last_label] = [format!("{first:.0}"), format!("{last:.0}")];
    let x_labels = [
        first_label.as_str(),
        if single { "" } else { last_label.as_str() },
    ];
    let max_label = Count(ceiling).to_string();
    let half_label = Count(ceiling / 2).to_string();
    Chart::new(&datasets)
        .background(style(INK, BACKGROUND))
        .x_axis(
            Axis::new()
                .bounds([first, end])
                .labels(&x_labels)
                .style(style(EDGE, BACKGROUND))
                .label_style(style(MUTED, BACKGROUND)),
        )
        .y_axis(
            Axis::new()
                .bounds([0.0, f64::from(ceiling)])
                .labels(&["0", &half_label, &max_label])
                .style(style(EDGE, BACKGROUND))
                .label_style(style(MUTED, BACKGROUND)),
        )
        .render(inside, cx);
}

pub(crate) fn draw(cx: &mut RenderCx<'_>, area: Rect, session: &Session, unavailable: bool) {
    Block::new().style(style(INK, BACKGROUND)).render(area, cx);
    let capacity_height = if area.height >= 30 { 6 } else { 5 };
    let outer = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(capacity_height),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .split(area);
    let [header, capacity_area, body, footer] = outer.segments.as_slice() else {
        return;
    };
    Paragraph::new(" TOKENS   /   SESSION CONTEXT")
        .style(bold(GREEN, BACKGROUND))
        .render(*header, cx);
    draw_capacity(cx, *capacity_area, session);

    if area.width >= 94 {
        let columns = Layout::horizontal([Constraint::Fill(5), Constraint::Fill(4)]).split(*body);
        if let [left, right] = columns.segments.as_slice() {
            let rows = Layout::vertical([Constraint::Length(7), Constraint::Fill(1)]).split(*left);
            if let [categories, turns] = rows.segments.as_slice() {
                draw_breakdown(cx, *categories, session);
                let models: Vec<_> = session.model_totals().collect();
                if models.len() > 1 && turns.height >= 12 {
                    let rows = Layout::vertical([Constraint::Fill(1), Constraint::Length(5)])
                        .split(*turns);
                    if let [turns, mix] = rows.segments.as_slice() {
                        draw_turns(cx, *turns, session);
                        draw_models(cx, *mix, &models);
                    }
                } else {
                    draw_turns(cx, *turns, session);
                }
            }
            let rows = Layout::vertical([Constraint::Fill(3), Constraint::Fill(2)]).split(*right);
            if let [chart, events] = rows.segments.as_slice() {
                draw_growth(cx, *chart, session);
                LogView::new(&session.events).render(panel(cx, *events, "SESSION EVENTS"), cx);
            }
        }
    } else {
        let rows = Layout::vertical([
            Constraint::Length(7),
            Constraint::Fill(3),
            Constraint::Fill(2),
        ])
        .split(*body);
        if let [categories, chart, events] = rows.segments.as_slice() {
            draw_breakdown(cx, *categories, session);
            draw_growth(cx, *chart, session);
            LogView::new(&session.events).render(panel(cx, *events, "SESSION EVENTS"), cx);
        }
    }
    let status = if unavailable {
        "LOG UNAVAILABLE • RETRYING"
    } else {
        "FOLLOWING LOG"
    };
    Paragraph::new(format!(" {status}    •    q quit"))
        .style(style(MUTED, BACKGROUND))
        .render(*footer, cx);
}
