// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Attrs, Color, Rect, Style};
use lunatui_layout::{Constraint, Layout};
use lunatui_widgets::{
    Alignment, Axis, Block, BorderType, Chart, Dataset, GraphType, LineGauge, Marker, Padding,
    Paragraph, RenderCx, StackedBar, Table, VecSource, Widget, braille_trend,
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
const STOPS: [[u32; 3]; 5] = [
    [52, 201, 140],
    [56, 150, 140],
    [70, 110, 150],
    [80, 96, 112],
    [54, 64, 68],
];
const SELECTED: Color = Color::Rgb(14, 32, 30);
const TREND_CELLS: u16 = 10;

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

fn ramp(index: usize, count: usize) -> Color {
    let segments = STOPS.len() - 1;
    let span = count.saturating_sub(1).max(1);
    let scaled = (index.min(span) * segments * 1000) / span;
    let low = (scaled / 1000).min(segments - 1);
    let t = u32::try_from(scaled - low * 1000).unwrap_or(0);
    let mix = |channel: usize| {
        let (x, y) = (
            i64::from(STOPS[low][channel]),
            i64::from(STOPS[low + 1][channel]),
        );
        u8::try_from((x * 1000 + (y - x) * i64::from(t) + 500) / 1000).unwrap_or(255)
    };
    Color::Rgb(mix(0), mix(1), mix(2))
}

fn row_color(index: usize, count: usize, row: &Row, load: Load) -> Color {
    if index == 0 && load != Load::Nominal && matches!(row, Row::App(_)) {
        return load_color(load);
    }
    ramp(index, count)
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
    let used_ratio = mib(reading.used) / mib(reading.total).max(1.0);
    let top = model.rows.iter().find_map(|row| match row {
        Row::App(app) => Some(app),
        _ => None,
    });
    let top_text = top.map_or_else(
        || "—".to_owned(),
        |app| {
            format!(
                "{} {:.0}% of used",
                app.name,
                100.0 * mib(app.bytes) / mib(reading.used).max(1.0)
            )
        },
    );
    let cells = [
        (
            "USED",
            format!(
                "{:.1} GB of {:.0}",
                gigabytes(reading.used),
                gigabytes(reading.total)
            ),
            INK,
        ),
        (
            "FREE",
            format!(
                "{:.1} GB",
                gigabytes(reading.total.saturating_sub(reading.used))
            ),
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
    for (cell, (label, value, color)) in columns.segments.iter().zip(cells) {
        text(
            cx,
            Rect::new(cell.x, cell.y, cell.width, 1),
            label,
            style(MUTED, BACKGROUND),
        );
        text(
            cx,
            Rect::new(cell.x, cell.y + 1, cell.width, 1),
            &value,
            style(color, BACKGROUND),
        );
    }
}

fn capacity(cx: &mut RenderCx<'_>, area: Rect, model: &Model) {
    let Some(reading) = model.latest.as_ref() else {
        return;
    };
    let load = model.load.unwrap_or(Load::Nominal);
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
    let bar = model.rows.iter().enumerate().fold(
        StackedBar::new(mib(reading.total)).empty_style(style(EDGE, BACKGROUND)),
        |bar, (index, row)| {
            bar.part(
                mib(model.shown(row)),
                row_color(index, model.rows.len(), row, load),
            )
        },
    );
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

fn app_cells(model: &Model, visible: usize, load: Load) -> (VecSource, Vec<Vec<Style>>) {
    let mut rows = VecSource::new();
    let mut looks: Vec<Vec<Style>> = Vec::new();
    for (index, row) in model.rows.iter().take(visible).enumerate() {
        let selected = index == model.selected;
        let name = row.name();
        let series = model.series(name);
        let low = series.iter().copied().fold(f64::INFINITY, f64::min);
        let high = series.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let is_app = matches!(row, Row::App(_));
        let trend = if series.len() > 1 {
            format!(
                "  {}",
                braille_trend(
                    &series,
                    TREND_CELLS,
                    Some((low, low + (high - low).max(16.0))),
                )
            )
        } else {
            String::new()
        };
        let share = 100.0 * mib(row.bytes()) / mib(model.denominator).max(1.0);
        let (delta, delta_color) = if is_app {
            delta_text(model.delta(name))
        } else {
            (String::new(), MUTED)
        };
        rows.push_row(vec![
            format!("{} ■ {name}", if selected { "▌" } else { " " }),
            String::new(),
            gb(row.bytes()),
            format!("{share:.0}%"),
            String::new(),
            trend,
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
            if selected && load != Load::Nominal {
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
    visible: usize,
) {
    let (name_width, bar_width) = columns;
    let load = model.load.unwrap_or(Load::Nominal);
    let largest = model
        .rows
        .iter()
        .map(|row| model.shown(row))
        .max()
        .unwrap_or(1);
    for (index, row) in model.rows.iter().take(visible).enumerate() {
        let y = inside.y + 1 + u16::try_from(index).unwrap_or(0);
        let swatch = row_color(index, model.rows.len(), row, load);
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
    }
}

fn apps(cx: &mut RenderCx<'_>, area: Rect, model: &Model) {
    let inside = panel(cx, area, "Apps by memory");
    let load = model.load.unwrap_or(Load::Nominal);
    let inspect = 6.min(inside.height / 3);
    let rows_height = u16::try_from(model.rows.len() + 1).unwrap_or(u16::MAX);
    let table_area = Rect::new(
        inside.x,
        inside.y,
        inside.width,
        rows_height.min(inside.height.saturating_sub(inspect + 1)),
    );
    let bar_width = 11.min(inside.width / 4);
    let fixed = bar_width + 9 + 7 + 2 + TREND_CELLS + 2 + 8;
    let name_width = inside.width.saturating_sub(fixed);
    let visible = usize::from(table_area.height.saturating_sub(1));
    let (rows, looks) = app_cells(model, visible, load);
    Table::new(
        rows,
        vec![
            Constraint::Fill(1),
            Constraint::Length(bar_width),
            Constraint::Length(9),
            Constraint::Length(7),
            Constraint::Length(2),
            Constraint::Length(TREND_CELLS + 2),
            Constraint::Length(8),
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
    app_bars(cx, inside, (name_width, bar_width), model, visible);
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
            let (sign, amount) = if change < 0 {
                ("-", -change)
            } else {
                ("+", change)
            };
            let detail = format!(
                "{word} · {sign}{:.1} GB in {seconds:.1} s",
                f64::from(i32::try_from(amount >> 20).unwrap_or(i32::MAX)) / 1024.0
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

fn totals(cx: &mut RenderCx<'_>, area: Rect, model: &Model) {
    let inside = panel(
        cx,
        area,
        &format!("Total memory · last {TOTAL_WINDOW_SECONDS} s"),
    );
    let points: Vec<(f64, f64)> = model.total.iter().copied().collect();
    let (Some(&(first, _)), Some(&(last, _))) = (points.first(), points.last()) else {
        return;
    };
    let total = model
        .latest
        .as_ref()
        .map_or(1.0, |reading| gigabytes(reading.total).max(1.0));
    let low_used = points.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let high_used = points.iter().map(|p| p.1).fold(f64::NEG_INFINITY, f64::max);
    let floor = (low_used - 1.0).floor().max(0.0);
    let ceiling = (high_used + 1.0).ceil().min(total).max(floor + 2.0);
    let end = last.max(first + 1.0);
    let ceiling_label = format!("{ceiling:.0}");
    let floor_label = format!("{floor:.0}");
    let half_label = format!("{:.0}", f64::midpoint(floor, ceiling));
    let sets = [
        Dataset::new(&points)
            .marker(Marker::Block)
            .style(style(Color::Rgb(22, 78, 62), BACKGROUND))
            .graph_type(GraphType::StepArea),
        Dataset::new(&points)
            .marker(Marker::Block)
            .style(style(GREEN, BACKGROUND))
            .graph_type(GraphType::Step),
    ];
    Chart::new(&sets)
        .pixels(false)
        .background(style(INK, BACKGROUND))
        .x_axis(
            Axis::new()
                .bounds([first, end])
                .labels(&["-20 s", "now"])
                .style(style(MUTED, BACKGROUND)),
        )
        .y_axis(
            Axis::new()
                .bounds([floor, ceiling])
                .labels(&[&floor_label, &half_label, &ceiling_label])
                .style(style(MUTED, BACKGROUND)),
        )
        .render(inside, cx);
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

pub(crate) fn draw(cx: &mut RenderCx<'_>, area: Rect, model: &Model, clock: &str) {
    Block::new().style(style(INK, BACKGROUND)).render(area, cx);
    let area = Rect::new(
        area.x + 2.min(area.width / 20),
        area.y,
        area.width.saturating_sub(4.min(area.width / 10)),
        area.height,
    );
    let wanted = u16::try_from(model.rows.len()).unwrap_or(12) + 1 + 4 + 2;
    let spare = area.height.saturating_sub(2 + 3 + 4 + 1 + wanted).min(3);
    let gap = |index: u16| Constraint::Length(u16::from(spare > index));
    let outer = Layout::vertical([
        Constraint::Length(2),
        gap(0),
        Constraint::Length(3),
        gap(1),
        Constraint::Length(4),
        gap(2),
        Constraint::Fill(1),
        Constraint::Length(1),
    ])
    .split(area);
    let [top, _, strip, _, bar, _, body, footer] = outer.segments.as_slice() else {
        return;
    };
    header(cx, *top, model);
    stats(cx, *strip, model);
    capacity(cx, *bar, model);
    if area.width >= 90 {
        let columns = Layout::horizontal([Constraint::Fill(13), Constraint::Fill(8)]).split(*body);
        if let [left, right] = columns.segments.as_slice() {
            apps(cx, *left, model);
            let stack = Layout::vertical([Constraint::Fill(3), Constraint::Fill(2)]).split(*right);
            if let [chart, log] = stack.segments.as_slice() {
                totals(cx, *chart, model);
                events(cx, *log, model);
            }
        }
    } else {
        apps(cx, *body, model);
    }
    let note = if model.unavailable {
        "memory unavailable · retrying"
    } else {
        "↑↓ select   q quit"
    };
    text(cx, *footer, note, style(MUTED, BACKGROUND));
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
