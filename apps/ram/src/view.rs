// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Attrs, Color, Rect, Style};
use lunatui_layout::{Constraint, Layout};
use lunatui_look::{Area, GradientBar, Ramp, Spark, fade_color};
use lunatui_widgets::{
    Alignment, Block, BorderType, LineGauge, Padding, Paragraph, RenderCx, Table, VecSource, Widget,
};

use crate::model::{
    APP_WINDOW_SECONDS, CRIT_PERCENT as CRIT, EventKind, HIGH_PERCENT as HIGH, Load, Model, Row,
    TOTAL_WINDOW_SECONDS, gigabytes, mib,
};

pub(crate) const BACKGROUND: Color = Color::Rgb(5, 15, 14);
const EDGE: Color = Color::Rgb(34, 58, 54);
pub(crate) const INK: Color = Color::Rgb(213, 232, 226);
const MUTED: Color = Color::Rgb(112, 143, 135);
const GREEN: Color = Color::Rgb(52, 201, 140);
const YELLOW: Color = Color::Rgb(214, 204, 100);
const RED: Color = Color::Rgb(226, 98, 96);
const COOL: [[u8; 3]; 4] = [[56, 150, 140], [70, 110, 150], [80, 96, 112], [54, 64, 68]];
pub(crate) const SELECTED: Color = Color::Rgb(14, 32, 30);
const TREND_CELLS: u16 = 12;
/// Columns between two table columns, and after a chart drawn in a table.
const GUTTER: u16 = 2;
/// Columns between panels placed side by side.
const PANEL_GAP: u16 = 1;
/// Cells the app names keep before the share bars start to take the spare width.
const NAME_CELLS: u16 = 24;

fn style(fg: Color, bg: Color) -> Style {
    Style::new().fg(fg).bg(bg)
}

fn bold(fg: Color, bg: Color) -> Style {
    style(fg, bg).with_attrs(Attrs::new().set_bold(true))
}

fn text(cx: &mut RenderCx<'_>, area: Rect, line: &str, look: Style) {
    Paragraph::new(line).style(look).render(area, cx);
}

fn load_color(load: Load) -> Color {
    match load {
        Load::Nominal => GREEN,
        Load::High => YELLOW,
        Load::Crit => RED,
    }
}

const HEAD: u16 = 2;
const SWAY: f32 = 0.7;
const SWING: f32 = 0.09;

struct Look {
    ramp: Ramp,
    phase: f32,
    spans: Vec<(f32, f32)>,
}

impl Look {
    fn new(model: &Model) -> Self {
        let warning = model.warning().clamp(0.0, 2.0);
        let first = if warning <= 1.0 {
            fade_color(GREEN, YELLOW, warning)
        } else {
            fade_color(YELLOW, RED, warning - 1.0)
        };
        let [r, g, b] = match first {
            Color::Rgb(r, g, b) => [r, g, b],
            _ => [52, 201, 140],
        };
        let mut stops = vec![[r, g, b]];
        stops.extend_from_slice(&COOL);
        let order = model.order();
        let sum: u64 = order
            .iter()
            .map(|row| model.shown(&model.rows[*row]) >> 20)
            .sum::<u64>()
            .max(1);
        let mut spans = vec![(0.0, 0.0); model.rows.len()];
        let mut before = 0;
        let places = order.len().max(1) as u64;
        for (place, row) in order.into_iter().enumerate() {
            let amount = model.shown(&model.rows[row]) >> 20;
            let (rank_from, rank_to) = (
                fraction_of(place as u64, places),
                fraction_of(place as u64 + 1, places),
            );
            let (share_from, share_to) =
                (fraction_of(before, sum), fraction_of(before + amount, sum));
            spans[row] = (
                f32::midpoint(rank_from, share_from),
                f32::midpoint(rank_to, share_to),
            );
            before += amount;
        }
        let phase = if model.reduced {
            0.0
        } else {
            SWING * (1.0 - (model.now.as_secs_f32() * SWAY).cos())
        };
        Self {
            ramp: Ramp::new(&stops),
            phase,
            spans,
        }
    }

    fn middle(&self, row: usize) -> f32 {
        self.spans
            .get(row)
            .map_or(0.0, |(from, to)| f32::midpoint(*from, *to))
    }

    fn color(&self, row: usize) -> Color {
        let (from, to) = self.spans.get(row).copied().unwrap_or((0.0, 0.0));
        lunatui_look::cycle(&self.ramp, from + 0.3 * (to - from), self.phase)
    }
}

fn fraction_of(part: u64, whole: u64) -> f32 {
    let permille = (part.saturating_mul(1000) / whole.max(1)).min(1000);
    f32::from(u16::try_from(permille).unwrap_or(1000)) / 1000.0
}

fn panel(cx: &mut RenderCx<'_>, area: Rect, title: &str) -> Rect {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(format!(" {} ", title.to_uppercase()))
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

fn fraction(part: u64, whole: u64) -> f32 {
    let permille = (part >> 10) * 1000 / (whole >> 10).max(1);
    f32::from(u16::try_from(permille.min(1000)).unwrap_or(1000)) / 1000.0
}

fn gb(bytes: u64) -> String {
    format!("{:.2} GB", gigabytes(bytes))
}

fn header(cx: &mut RenderCx<'_>, area: Rect, model: &Model) {
    let load = model.load.unwrap_or(Load::Nominal);
    let total = model.latest.as_ref().map_or(0, |reading| reading.total);
    text(
        cx,
        Rect::new(area.x, area.y, area.width, 1),
        &if model.machine.is_empty() {
            format!("MEMORY  /  {:.0} GB", gigabytes(total).round())
        } else {
            format!(
                "MEMORY  /  {} · {:.0} GB",
                model.machine,
                gigabytes(total).round()
            )
        },
        bold(INK, BACKGROUND),
    );
    let word = format!("● {}", load.word().to_uppercase());
    let width = u16::try_from(word.chars().count()).unwrap_or(0);
    text(
        cx,
        Rect::new(area.x + area.width.saturating_sub(width), area.y, width, 1),
        &word,
        bold(load_color(load), BACKGROUND),
    );
}

fn stats(cx: &mut RenderCx<'_>, area: Rect, model: &Model) {
    let Some(reading) = model.latest.as_ref() else {
        text(cx, area, "Reading memory…", style(MUTED, BACKGROUND));
        return;
    };
    let load = model.load.unwrap_or(Load::Nominal);
    let used = model.shown_used();
    let used_ratio = mib(used) / mib(reading.total).max(1.0);
    let top = model.rows.iter().find_map(|row| match row {
        Row::App(app) => Some((app, model.shown(row))),
        _ => None,
    });
    let top_text = top.map_or_else(
        || "—".to_owned(),
        |(app, bytes)| {
            format!(
                "{} {:.0}% of used",
                app.name,
                100.0 * mib(bytes) / mib(used).max(1.0)
            )
        },
    );
    let cells = [
        (
            "USED",
            format!(
                "{:.1} GB of {:.0}",
                gigabytes(used),
                gigabytes(reading.total)
            ),
            INK,
        ),
        (
            "FREE",
            format!("{:.1} GB", gigabytes(reading.total.saturating_sub(used))),
            INK,
        ),
        (
            "LOAD",
            format!("{} {:.0}%", load.word(), 100.0 * used_ratio),
            load_color(load),
        ),
        ("TOP APP", top_text, INK),
    ];
    let columns = Layout::horizontal([
        Constraint::Fill(2),
        Constraint::Fill(2),
        Constraint::Fill(2),
        Constraint::Fill(3),
    ])
    .split(area);
    for (index, (cell, (label, value, color))) in columns.segments.iter().zip(cells).enumerate() {
        let shift = if index == 0 { 0 } else { 2.min(cell.width) };
        let (x, width) = (cell.x + shift, cell.width - shift);
        if index > 0 {
            for row in 0..2 {
                text(
                    cx,
                    Rect::new(cell.x, cell.y + row, 1, 1),
                    "│",
                    style(EDGE, BACKGROUND),
                );
            }
        }
        text(
            cx,
            Rect::new(x, cell.y, width, 1),
            label,
            style(MUTED, BACKGROUND),
        );
        text(
            cx,
            Rect::new(x, cell.y + 1, width, 1),
            &value,
            style(color, BACKGROUND),
        );
    }
}

fn capacity(cx: &mut RenderCx<'_>, area: Rect, model: &Model, look: &Look) {
    let Some(reading) = model.latest.as_ref() else {
        return;
    };
    text(
        cx,
        Rect::new(area.x, area.y, area.width, 1),
        "IN USE, BY APP",
        style(MUTED, BACKGROUND),
    );
    let label = format!("{:.0} GB", gigabytes(reading.total));
    let width = u16::try_from(label.len()).unwrap_or(0);
    text(
        cx,
        Rect::new(area.x + area.width.saturating_sub(width), area.y, width, 1),
        &label,
        style(MUTED, BACKGROUND),
    );
    let mut bar = GradientBar::new(&look.ramp, mib(reading.total), BACKGROUND)
        .phase(look.phase)
        .tail(EDGE);
    let order = model.order();
    for (place, row) in order.iter().enumerate() {
        let (from, to) = look.spans[*row];
        bar = bar.part(mib(model.shown(&model.rows[*row])), from, to);
        if place + 1 < order.len() {
            bar = bar.gap(mib(reading.total) / 900.0, BACKGROUND);
        }
    }
    bar.render(
        Rect::new(
            area.x,
            area.y + 1,
            area.width,
            2.min(area.height.saturating_sub(1)),
        ),
        cx,
    );
    if area.height >= 4 {
        for (percent, label, color) in [(HIGH, "high ▲", YELLOW), (CRIT, "crit ▲", RED)] {
            let width = u16::try_from(label.chars().count()).unwrap_or(0);
            let tick = u16::try_from(u32::from(area.width) * percent / 100).unwrap_or(0);
            let x = area.x + tick.saturating_sub(width.saturating_sub(1));
            text(
                cx,
                Rect::new(x, area.y + 3, width, 1),
                label,
                style(color, BACKGROUND),
            );
        }
    }
}

fn delta_text(delta: Option<i128>) -> (String, Color) {
    const NOTICE: i128 = 50 * 1024 * 1024;
    match delta {
        Some(change) if change >= NOTICE => (
            format!(
                "▲ +{:.1}",
                f64::from(i32::try_from(change >> 20).unwrap_or(i32::MAX)) / 1024.0
            ),
            YELLOW,
        ),
        Some(change) if -change >= NOTICE => (
            format!(
                "▼ -{:.1}",
                f64::from(i32::try_from((-change) >> 20).unwrap_or(i32::MAX)) / 1024.0
            ),
            GREEN,
        ),
        _ => ("·".to_owned(), MUTED),
    }
}

fn app_cells(
    model: &Model,
    order: &[usize],
    visible: usize,
    load: Load,
) -> (VecSource, Vec<Vec<Style>>) {
    let mut rows = VecSource::new();
    let mut looks: Vec<Vec<Style>> = vec![Vec::new()];
    rows.push_row(vec![String::new(); 7]);
    for (place, &index) in order.iter().take(visible).enumerate() {
        let row = &model.rows[index];
        let selected = index == model.selected;
        let name = row.name();
        let is_app = matches!(row, Row::App(_));
        let share = 100.0 * mib(model.shown(row)) / mib(model.denominator).max(1.0);
        let (delta, delta_color) = if is_app {
            delta_text(model.delta(name))
        } else {
            (String::new(), MUTED)
        };
        rows.push_row(vec![
            format!("{} ■ {name}", if selected { "▌" } else { " " }),
            String::new(),
            gb(model.shown(row)),
            format!("{share:.0}%"),
            String::new(),
            String::new(),
            delta,
        ]);
        let ink = if selected {
            bold(INK, BACKGROUND)
        } else {
            style(INK, BACKGROUND)
        };
        let mut cells = vec![
            ink,
            style(MUTED, BACKGROUND),
            if place == 0 && is_app && load != Load::Nominal {
                bold(load_color(load), BACKGROUND)
            } else {
                ink
            },
            style(MUTED, BACKGROUND),
            style(MUTED, BACKGROUND),
            style(GREEN, BACKGROUND),
            style(delta_color, BACKGROUND),
        ];
        if selected {
            for cell in &mut cells {
                *cell = cell.bg(SELECTED);
            }
        }
        looks.push(cells);
    }
    (rows, looks)
}

fn app_bars(
    cx: &mut RenderCx<'_>,
    inside: Rect,
    columns: (u16, u16),
    model: &Model,
    look: &Look,
    order: &[usize],
) {
    let (name_width, bar_width) = columns;
    let largest = model
        .rows
        .iter()
        .map(|row| model.shown(row))
        .max()
        .unwrap_or(1);
    let spark_x = inside.x + name_width + bar_width + 9 + 7 + 2;
    let slide = model.sample_fraction();
    for (place, &index) in order.iter().enumerate() {
        let row = &model.rows[index];
        let y = inside.y + HEAD + u16::try_from(place).unwrap_or(0);
        let swatch = look.color(index);
        let ground = if index == model.selected {
            SELECTED
        } else {
            BACKGROUND
        };
        text(
            cx,
            Rect::new(inside.x + 2, y, 1, 1),
            "■",
            style(swatch, ground),
        );
        if bar_width > 1 {
            LineGauge::new(fraction(model.shown(row), largest))
                .pixels(false)
                .filled_style(style(swatch, ground))
                .unfilled_style(style(EDGE, ground))
                .render(
                    Rect::new(inside.x + name_width + 1, y, bar_width - 2, 1),
                    cx,
                );
        }
        let series = model.series(row.name());
        if series.len() > 2 {
            Spark::new(&look.ramp, &series, ground)
                .least_span(16.0)
                .scroll(slide)
                .phase(look.phase + look.middle(index))
                .render(Rect::new(spark_x, y, TREND_CELLS, 1), cx);
        }
    }
}

fn apps(cx: &mut RenderCx<'_>, area: Rect, model: &Model, look: &Look) {
    let inside = panel(cx, area, "Apps by memory");
    let load = model.load.unwrap_or(Load::Nominal);
    let inspect = 6.min(inside.height / 3);
    let rows_height = u16::try_from(model.rows.len()).unwrap_or(u16::MAX) + HEAD;
    let table_area = Rect::new(
        inside.x,
        inside.y,
        inside.width,
        rows_height.min(inside.height.saturating_sub(inspect + 1)),
    );
    // Past room for the names, the share bars take a third of the spare width, so a wide
    // panel grows the bars instead of leaving a gap after each name.
    let others = 9 + 7 + 2 + TREND_CELLS + GUTTER + 7;
    let base = 9.min(inside.width / 4);
    let spare = inside.width.saturating_sub(base + others + NAME_CELLS);
    let bar_width = base + spare / 3;
    let fixed = bar_width + others;
    let name_width = inside.width.saturating_sub(fixed);
    let visible = usize::from(table_area.height.saturating_sub(HEAD));
    let order = model.order();
    if let Some(place) = order
        .iter()
        .take(visible)
        .position(|row| *row == model.selected)
    {
        Block::new().style(style(INK, SELECTED)).render(
            Rect::new(
                inside.x,
                inside.y + HEAD + u16::try_from(place).unwrap_or(0),
                inside.width,
                1,
            ),
            cx,
        );
    }
    let (rows, looks) = app_cells(model, &order, visible, load);
    Table::new(
        rows,
        vec![
            Constraint::Fill(1),
            Constraint::Length(bar_width),
            Constraint::Length(9),
            Constraint::Length(7),
            Constraint::Length(2),
            Constraint::Length(TREND_CELLS + GUTTER),
            Constraint::Length(7),
        ],
    )
    .header(
        ["APP", " ", "USED", "SHARE", " ", "LAST 4 S", "Δ"]
            .map(|label| (label, style(MUTED, BACKGROUND))),
    )
    .style(style(INK, BACKGROUND))
    .alignments(vec![
        Alignment::Left,
        Alignment::Left,
        Alignment::Right,
        Alignment::Right,
        Alignment::Left,
        Alignment::Left,
        Alignment::Left,
    ])
    .cell_styles(move |row: usize, col: usize| {
        looks
            .get(row)
            .and_then(|cells| cells.get(col))
            .copied()
            .unwrap_or_default()
    })
    .render(table_area, cx);
    text(
        cx,
        Rect::new(inside.x, inside.y + 1, inside.width, 1),
        &"─".repeat(usize::from(inside.width)),
        style(EDGE, BACKGROUND),
    );
    app_bars(
        cx,
        inside,
        (name_width, bar_width),
        model,
        look,
        &order[..visible.min(order.len())],
    );
    if inspect >= 2 {
        inspector(
            cx,
            Rect::new(
                inside.x,
                inside.y + table_area.height,
                inside.width,
                inspect,
            ),
            model,
        );
    }
}

fn inspector(cx: &mut RenderCx<'_>, area: Rect, model: &Model) {
    let Some(row) = model.rows.get(model.selected) else {
        return;
    };
    let used = model.latest.as_ref().map_or(1, |reading| reading.used);
    let line = |y: u16, label: &str, value: &str, color: Color, cx: &mut RenderCx<'_>| {
        if y < area.height {
            text(
                cx,
                Rect::new(area.x, area.y + y, 8, 1),
                label,
                style(MUTED, BACKGROUND),
            );
            text(
                cx,
                Rect::new(area.x + 9, area.y + y, area.width.saturating_sub(9), 1),
                value,
                style(color, BACKGROUND),
            );
        }
    };
    let share = 100.0 * mib(row.bytes()) / mib(used).max(1.0);
    match row {
        Row::App(app) => {
            line(
                0,
                "INSPECT",
                &format!(
                    "{}  {} process{} · {} · {share:.0}% of used",
                    app.name,
                    app.processes,
                    if app.processes == 1 { "" } else { "es" },
                    gb(app.bytes)
                ),
                INK,
                cx,
            );
            line(
                2,
                "LARGEST",
                &format!("one process holds {}", gb(app.largest)),
                YELLOW,
                cx,
            );
            let each = app.bytes / u64::from(app.processes.max(1));
            line(4, "AVERAGE", &format!("{} per process", gb(each)), INK, cx);
            let series = model.series(&app.name);
            let peak = series.iter().copied().fold(0.0, f64::max);
            line(
                5,
                "PEAK",
                &format!(
                    "{:.2} GB over the last {} s",
                    peak / 1024.0,
                    APP_WINDOW_SECONDS
                ),
                INK,
                cx,
            );
            let change = model.delta(&app.name).unwrap_or(0);
            let seconds = model.seconds_covered(&app.name);
            let word = if change >= 50 * 1024 * 1024 {
                "growing"
            } else if -change >= 50 * 1024 * 1024 {
                "shrinking"
            } else {
                "steady"
            };
            let tenths = (change.abs() * 10 + (512 << 20)) >> 30;
            let sign = match (tenths, change < 0) {
                (0, _) => "",
                (_, true) => "-",
                (_, false) => "+",
            };
            let detail = format!(
                "{word} · {sign}{:.1} GB in {seconds:.1} s",
                f64::from(i32::try_from(tenths).unwrap_or(i32::MAX)) / 10.0
            );
            line(
                3,
                "TREND",
                &detail,
                if word == "steady" { MUTED } else { YELLOW },
                cx,
            );
        }
        Row::Other(bytes) | Row::System(bytes) => {
            line(
                0,
                "INSPECT",
                &format!("{}  {} · {share:.0}% of used", row.name(), gb(*bytes)),
                INK,
                cx,
            );
        }
    }
}

fn totals(cx: &mut RenderCx<'_>, area: Rect, model: &Model, look: &Look) {
    let inside = panel(
        cx,
        area,
        &format!("Total memory · last {TOTAL_WINDOW_SECONDS} s"),
    );
    let values: Vec<f64> = model.total.iter().map(|point| point.1).collect();
    if values.len() < 3 || inside.height < 4 || inside.width < 12 {
        return;
    }
    let total = model
        .latest
        .as_ref()
        .map_or(1.0, |reading| gigabytes(reading.total).max(1.0));
    let low_used = values.iter().copied().fold(f64::INFINITY, f64::min);
    let high_used = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let floor = (low_used - 1.0).floor().max(0.0);
    let ceiling = (high_used + 1.0).ceil().min(total).max(floor + 2.0);
    let gutter = 4;
    let plot = Rect::new(
        inside.x + gutter,
        inside.y,
        inside.width - gutter,
        inside.height - 1,
    );
    for (y, value) in [
        (plot.y, ceiling),
        (plot.y + plot.height / 2, f64::midpoint(floor, ceiling)),
        (plot.y + plot.height - 1, floor),
    ] {
        text(
            cx,
            Rect::new(inside.x, y, gutter, 1),
            &format!("{value:.0}"),
            style(MUTED, BACKGROUND),
        );
    }
    Area::new(&look.ramp, &values, (floor, ceiling), BACKGROUND)
        .scroll(model.sample_fraction())
        .phase(look.phase)
        .render(plot, cx);
    let label_y = inside.y + inside.height - 1;
    text(
        cx,
        Rect::new(plot.x, label_y, 5, 1),
        "-20 s",
        style(MUTED, BACKGROUND),
    );
    text(
        cx,
        Rect::new(plot.x + plot.width - 3, label_y, 3, 1),
        "now",
        style(MUTED, BACKGROUND),
    );
}

fn events(cx: &mut RenderCx<'_>, area: Rect, model: &Model) {
    let inside = panel(cx, area, "Events");
    for (index, event) in model
        .events
        .iter()
        .take(usize::from(inside.height))
        .enumerate()
    {
        let y = inside.y + u16::try_from(index).unwrap_or(0);
        let (mark, color) = match event.kind {
            EventKind::Growth => ("▲", YELLOW),
            EventKind::Shrink => ("▼", GREEN),
            EventKind::Start => ("+", GREEN),
            EventKind::Quit => ("×", MUTED),
            EventKind::Level => ("●", YELLOW),
        };
        text(
            cx,
            Rect::new(inside.x, y, 8, 1),
            &event.at,
            style(MUTED, BACKGROUND),
        );
        text(
            cx,
            Rect::new(inside.x + 9, y, 1, 1),
            mark,
            style(color, BACKGROUND),
        );
        text(
            cx,
            Rect::new(inside.x + 11, y, inside.width.saturating_sub(11), 1),
            &event.text,
            style(INK, BACKGROUND),
        );
    }
}

pub(crate) struct Plan {
    pub(crate) top: Rect,
    pub(crate) strip: Rect,
    pub(crate) bar: Rect,
    pub(crate) apps: Rect,
    pub(crate) chart: Option<Rect>,
    pub(crate) events: Option<Rect>,
    pub(crate) footer: Rect,
}

pub(crate) fn plan(area: Rect, model: &Model) -> Option<Plan> {
    let wanted = u16::try_from(model.rows.len()).unwrap_or(12) + HEAD + 6 + 2;
    let spare = area.height.saturating_sub(2 + 3 + 4 + 1 + wanted).min(3);
    let gap = |index: u16| Constraint::Length(u16::from(spare > index));
    // With room, a blank row separates the panels from the key help below them.
    let outer = Layout::vertical([
        Constraint::Length(2),
        gap(0),
        Constraint::Length(3),
        gap(1),
        Constraint::Length(4),
        gap(2),
        Constraint::Fill(1),
        Constraint::Length(u16::from(area.height >= 30)),
        Constraint::Length(1),
    ])
    .split(area);
    let [top, _, strip, _, bar, _, body, _, footer] = outer.segments.as_slice() else {
        return None;
    };
    let wide = area.width >= 90;
    if !wide {
        return Some(Plan {
            top: *top,
            strip: *strip,
            bar: *bar,
            apps: *body,
            chart: None,
            events: None,
            footer: *footer,
        });
    }
    let columns = Layout::horizontal([Constraint::Fill(7), Constraint::Fill(4)])
        .spacing(PANEL_GAP.cast_signed())
        .split(*body);
    let [left, right] = columns.segments.as_slice() else {
        return None;
    };
    let stack = Layout::vertical([Constraint::Fill(3), Constraint::Fill(2)]).split(*right);
    let [chart, log] = stack.segments.as_slice() else {
        return None;
    };
    Some(Plan {
        top: *top,
        strip: *strip,
        bar: *bar,
        apps: *left,
        chart: Some(*chart),
        events: Some(*log),
        footer: *footer,
    })
}

pub(crate) fn content(area: Rect) -> Rect {
    Rect::new(
        area.x + 2.min(area.width / 20),
        area.y,
        area.width.saturating_sub(4.min(area.width / 10)),
        area.height,
    )
}

pub(crate) fn draw(cx: &mut RenderCx<'_>, area: Rect, model: &Model, clock: &str) {
    Block::new().style(style(INK, BACKGROUND)).render(area, cx);
    let area = content(area);
    let Some(plan) = plan(area, model) else {
        return;
    };
    let look = Look::new(model);
    header(cx, plan.top, model);
    stats(cx, plan.strip, model);
    capacity(cx, plan.bar, model, &look);
    apps(cx, plan.apps, model, &look);
    if let Some(chart) = plan.chart {
        totals(cx, chart, model, &look);
    }
    if let Some(log) = plan.events {
        events(cx, log, model);
    }
    let footer = plan.footer;
    let note = if model.unavailable {
        "memory unavailable · retrying"
    } else {
        "↑↓ select   q quit"
    };
    text(cx, footer, note, style(MUTED, BACKGROUND));
    let width = u16::try_from(clock.len()).unwrap_or(0);
    text(
        cx,
        Rect::new(
            footer.x + footer.width.saturating_sub(width),
            footer.y,
            width,
            1,
        ),
        clock,
        style(MUTED, BACKGROUND),
    );
}
