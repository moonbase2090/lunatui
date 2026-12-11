// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::time::Duration;

use lunatui_core::{Attrs, Color, Grid, Rect, Style};
use lunatui_layout::{Constraint, Flex, Layout};
use lunatui_look::{Area, GradientBar, Ramp, Spark};
use lunatui_motion::{
    BorderDraw, Ease,
    effect::{Effect, Palette},
    slide_offset,
};
use lunatui_widgets::{
    Alignment, Block, BorderType, LogView, Padding, Paragraph, RenderCx, Table, VecSource, Widget,
};

use crate::{
    presentation::{CHART_TURNS, Frame},
    session::{Count, LogStatus, Session},
};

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
const CATEGORY_TONES: [f32; 4] = [0.0, 0.18, 0.38, 0.65];

fn style(fg: Color, bg: Color) -> Style {
    Style::new().fg(fg).bg(bg)
}

fn bold(fg: Color, bg: Color) -> Style {
    style(fg, bg).with_attrs(Attrs::new().set_bold(true))
}

fn pressure(used: f64, limit: u32) -> Color {
    let percent = used * 100.0 / f64::from(limit);
    if percent >= 95.0 {
        RED
    } else if percent >= 85.0 {
        YELLOW
    } else {
        GREEN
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

fn panel(cx: &mut RenderCx<'_>, mut area: Rect, title: &str, progress: f32) -> (Rect, Rect) {
    if progress <= 0.0 {
        let empty = Rect::new(area.x, area.y, 0, 0);
        return (empty, empty);
    }
    let slide = slide_offset(progress, 2).min(area.height);
    area.y += slide;
    area.height -= slide;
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
    (block.inner(area), area)
}

fn draw_capacity(
    cx: &mut RenderCx<'_>,
    inside: Rect,
    session: &Session,
    frame: &Frame<'_>,
    ramp: &Ramp,
) {
    let Some(sample) = session.sample else {
        Paragraph::new("Waiting for usage records")
            .style(style(MUTED, BACKGROUND))
            .render(inside, cx);
        return;
    };
    let used = frame.used;
    let limit = sample.model_context_window;
    let remaining = limit.map_or_else(
        || "—".to_owned(),
        |limit| rounded_count((f64::from(limit) - used).max(0.0)).to_string(),
    );
    let percent = limit.map_or_else(
        || "—".to_owned(),
        |limit| format!("{:.1}%", 100.0 * used / f64::from(limit)),
    );
    let values = VecSource::from_rows(vec![vec![
        rounded_count(used).to_string(),
        limit.map_or_else(|| "—".to_owned(), |limit| Count(limit).to_string()),
        remaining,
        percent,
        Count(session.compactions).to_string(),
        frame
            .burn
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
        GradientBar::new(ramp, f64::from(limit), BACKGROUND)
            .part(used, 0.0, 0.68)
            .phase(frame.phase)
            .tail(EDGE)
            .render(Rect::new(inside.x, inside.y + 2, inside.width, 1), cx);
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

fn draw_models(cx: &mut RenderCx<'_>, inside: Rect, frame: &Frame<'_>, ramp: &Ramp) {
    let total = frame.models.iter().map(|(_, amount)| *amount).sum();
    let bar = frame
        .models
        .iter()
        .zip([0.0, 0.3, 0.55, 0.8, 0.1, 0.4, 0.65, 0.85])
        .fold(
            GradientBar::new(ramp, total, BACKGROUND).phase(frame.phase),
            |bar, ((_, amount), corner)| bar.part(*amount, corner, (corner + 0.14).min(1.0)),
        );
    bar.render(
        Rect::new(inside.x, inside.y, inside.width, inside.height.min(1)),
        cx,
    );
    if inside.height > 1 {
        let labels = frame
            .models
            .iter()
            .map(|(model, count)| format!("{model} {}", rounded_count(*count)))
            .collect::<Vec<_>>()
            .join("  ·  ");
        Paragraph::new(labels).style(style(INK, BACKGROUND)).render(
            Rect::new(inside.x, inside.y + 1, inside.width, inside.height - 1),
            cx,
        );
    }
}

fn draw_breakdown(
    cx: &mut RenderCx<'_>,
    inside: Rect,
    session: &Session,
    frame: &Frame<'_>,
    ramp: &Ramp,
) {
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
    let categories = frame.categories;
    let colors = CATEGORY_TONES.map(|tone| lunatui_look::cycle(ramp, tone, 0.0));
    let previous = session
        .trend
        .iter()
        .rev()
        .nth(1)
        .copied()
        .unwrap_or_else(|| sample.last_token_usage.categories());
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
        let count = rounded_count(used);
        let mut row = vec!["▪".to_owned(), label.to_owned(), count.to_string()];
        if show_share {
            row.push(sample.model_context_window.map_or_else(
                || "—".to_owned(),
                |limit| format!("{:.1}%", 100.0 * used / f64::from(limit)),
            ));
        }
        row.push(String::new());
        let current = i64::try_from(count.0).unwrap_or(i64::MAX);
        row.push(signed(current - i64::from(previous[index])));
        rows.push_row(row);
    }
    let trend_column = columns.len() - 2;
    let trend = Layout::horizontal(columns.iter().copied())
        .flex(Flex::Legacy)
        .split(table_area)
        .segments[trend_column];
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
            } else {
                Style::new()
            }
        })
        .render(table_area, cx);

    let gauge = Rect::new(
        table_area.x + table_area.width + u16::from(gauge_width != 0),
        table_area.y,
        gauge_width.saturating_sub(1),
        table_area.height,
    );
    draw_category_plots(cx, [trend, gauge], sample.model_context_window, frame, ramp);
}

fn draw_category_plots(
    cx: &mut RenderCx<'_>,
    [trend, gauge]: [Rect; 2],
    limit: Option<u32>,
    frame: &Frame<'_>,
    ramp: &Ramp,
) {
    let mut values = Vec::new();
    for (index, used) in frame
        .categories
        .into_iter()
        .take(usize::from(trend.height.saturating_sub(1)))
        .enumerate()
    {
        let row = u16::try_from(index).unwrap_or_default() + 1;
        let y = trend.y + row;
        frame.trend(
            index,
            usize::from(trend.width).saturating_mul(2),
            &mut values,
        );
        Spark::new(ramp, &values, BACKGROUND)
            .least_span(16.0)
            .phase(frame.phase + CATEGORY_TONES[index])
            .render(Rect::new(trend.x, y, trend.width, 1), cx);
        if let Some(limit) = limit.filter(|_| gauge.width != 0) {
            let tone = CATEGORY_TONES[index];
            GradientBar::new(ramp, f64::from(limit), BACKGROUND)
                .part(used, tone, tone + 0.20)
                .phase(frame.phase)
                .tail(EDGE)
                .render(Rect::new(gauge.x, y, gauge.width, 1), cx);
        }
    }
}

fn draw_turns(cx: &mut RenderCx<'_>, inside: Rect, session: &Session, frame: &Frame<'_>) {
    let rows = session
        .history
        .iter()
        .rev()
        .take(usize::from(inside.height.saturating_sub(1)));
    let values = VecSource::from_rows(
        rows.enumerate()
            .map(|(index, turn)| {
                let current = if index == 0 {
                    rounded_count(frame.used).0
                } else {
                    u64::from(turn.latest)
                };
                vec![
                    Count(turn.number).to_string(),
                    Count(current).to_string(),
                    signed(i64::try_from(current).unwrap_or(i64::MAX) - i64::from(turn.start)),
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

fn draw_growth(
    cx: &mut RenderCx<'_>,
    inside: Rect,
    session: &Session,
    frame: &Frame<'_>,
    ramp: &Ramp,
) {
    if inside.width <= 10 || inside.height <= 1 {
        return;
    }
    let Some(first) = session
        .history
        .get(session.history.len().saturating_sub(CHART_TURNS))
    else {
        return;
    };
    let last = session.history.back().unwrap_or(first);
    let axis = 9;
    let plot = Rect::new(
        inside.x + axis,
        inside.y,
        inside.width - axis,
        inside.height - 1,
    );
    let mut values = Vec::new();
    frame.chart(usize::from(plot.width).saturating_mul(2), &mut values);
    let limit = session
        .sample
        .and_then(|sample| sample.model_context_window);
    let peak = values.iter().copied().fold(frame.used, f64::max);
    let ceiling = scale_ceiling(
        u32::try_from(rounded_count(peak).0).unwrap_or(u32::MAX),
        limit,
    );
    let row_style = style(MUTED, BACKGROUND);
    for (row, value) in [
        (0, ceiling),
        (plot.height / 2, ceiling / 2),
        (plot.height - 1, 0),
    ] {
        Paragraph::new(Count(value).to_string())
            .style(row_style)
            .render(Rect::new(inside.x, inside.y + row, axis - 1, 1), cx);
    }
    Area::new(ramp, &values, (0.0, f64::from(ceiling)), BACKGROUND)
        .phase(frame.phase)
        .fill_fade(0.38)
        .render(plot, cx);

    let captions = Rect::new(plot.x, plot.y + plot.height, plot.width, 1);
    Paragraph::new(format!("Turn {}", first.number))
        .style(row_style)
        .render(captions, cx);
    if last.number != first.number && captions.width >= 24 {
        let label = format!("Turn {}", last.number);
        let width = u16::try_from(label.len())
            .unwrap_or(captions.width)
            .min(captions.width);
        Paragraph::new(label).style(row_style).render(
            Rect::new(captions.x + captions.width - width, captions.y, width, 1),
            cx,
        );
    }
}

const TITLES: [&str; 6] = [
    "WINDOW CAPACITY",
    "WHERE TOKENS GO",
    "CONTEXT PER TURN",
    "RECENT TURNS",
    "SESSION EVENTS",
    "SESSION MIX BY MODEL",
];

pub(crate) fn draw(
    cx: &mut RenderCx<'_>,
    area: Rect,
    session: &Session,
    frame: &Frame<'_>,
    log_status: LogStatus,
) -> [Option<Rect>; 6] {
    Block::new().style(style(INK, BACKGROUND)).render(area, cx);
    let capacity_height = if area.height >= 30 { 6 } else { 5 };
    let outer = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(capacity_height),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .split(area);
    let [header, capacity, body, footer] = outer.segments.as_slice() else {
        return [None; 6];
    };
    Paragraph::new(" TOKENS   /   SESSION CONTEXT")
        .style(bold(GREEN, BACKGROUND))
        .render(*header, cx);
    let status = match log_status {
        LogStatus::Following => "FOLLOWING LOG",
        LogStatus::Retrying => "LOG UNAVAILABLE • RETRYING",
        LogStatus::Missing => "NO SESSION LOG",
        LogStatus::Unreadable => "SESSION LOG UNREADABLE",
    };
    Paragraph::new(format!(" {status}    •    q quit"))
        .style(style(MUTED, BACKGROUND))
        .render(*footer, cx);
    if matches!(log_status, LogStatus::Missing | LogStatus::Unreadable) {
        let (inner, _) = panel(cx, *capacity, "SESSION LOG", 1.0);
        let message = if log_status == LogStatus::Missing {
            "No local session log found."
        } else {
            "Could not read the local session log."
        };
        Paragraph::new(format!(
            "{message}\nOpen a readable session JSONL file with tokens <path>."
        ))
        .style(style(INK, BACKGROUND))
        .render(inner, cx);
        return [None; 6];
    }

    let mut panels = [Some(*capacity), None, None, None, None, None];
    if area.width >= 94 {
        let columns = Layout::horizontal([Constraint::Fill(5), Constraint::Fill(4)]).split(*body);
        if let [left, right] = columns.segments.as_slice() {
            let rows = Layout::vertical([Constraint::Length(7), Constraint::Fill(1)]).split(*left);
            if let [categories, turns] = rows.segments.as_slice() {
                panels[1] = Some(*categories);
                panels[3] = Some(*turns);
                if frame.models.len() > 1 && turns.height >= 12 {
                    let rows = Layout::vertical([Constraint::Fill(1), Constraint::Length(5)])
                        .split(*turns);
                    if let [turns, mix] = rows.segments.as_slice() {
                        panels[3] = Some(*turns);
                        panels[5] = Some(*mix);
                    }
                }
            }
            let rows = Layout::vertical([Constraint::Fill(3), Constraint::Fill(2)]).split(*right);
            if let [chart, events] = rows.segments.as_slice() {
                panels[2] = Some(*chart);
                panels[4] = Some(*events);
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
            panels[1] = Some(*categories);
            panels[2] = Some(*chart);
            panels[4] = Some(*events);
        }
    }
    let ramp = Ramp::new(&STOPS);
    for (index, (slot, title)) in panels.iter_mut().zip(TITLES).enumerate() {
        let Some(area) = *slot else { continue };
        let (inner, painted) = panel(cx, area, title, frame.reveal(index));
        *slot = Some(painted);
        if inner.width == 0 || inner.height == 0 {
            continue;
        }
        match index {
            0 => draw_capacity(cx, inner, session, frame, &ramp),
            1 => draw_breakdown(cx, inner, session, frame, &ramp),
            2 => draw_growth(cx, inner, session, frame, &ramp),
            3 => draw_turns(cx, inner, session, frame),
            4 => LogView::new(&session.events).render(inner, cx),
            _ => draw_models(cx, inner, frame, &ramp),
        }
    }
    panels
}

pub(crate) fn fade_panels(grid: &mut Grid, panels: [Option<Rect>; 6], frame: &Frame<'_>) {
    let duration = Duration::from_secs(1);
    let palette = Palette::new([213, 232, 226], [5, 15, 14]);
    let fade = Effect::fade(BACKGROUND, duration, Ease::Linear).reversed();
    let border = Effect::outline(BorderDraw::FromTop, duration, Ease::Linear).reversed();
    for (index, area) in panels.into_iter().enumerate() {
        let progress = frame.reveal(index);
        if let Some(area) = area.filter(|_| progress < 1.0) {
            let elapsed = duration.mul_f32(progress);
            fade.render(elapsed, grid, area, &palette);
            border.render(elapsed, grid, area, &palette);
        }
    }
}
