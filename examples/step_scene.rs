// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Rect, Style};
use lunatui_theme::Token;
use lunatui_widgets::{Axis, Block, Chart, Dataset, GraphType, RenderCx, Widget};

fn held_levels(tick: u32, base: f64, swing: f64, speed: f64, phase: f64) -> Vec<(f64, f64)> {
    let t = f64::from(tick) * speed;
    (0..28_u32)
        .map(|index| {
            let x = f64::from(index);
            let wave =
                (x * 0.22 + t + phase).sin() * 0.7 + (x * 0.61 + t * 1.7 + phase).cos() * 0.3;
            (x, (base + swing * wave).max(0.0).round())
        })
        .collect()
}

fn panel(title: &str, area: Rect, cx: &mut RenderCx<'_>) -> Rect {
    let style = Style::new()
        .fg(cx.token(Token::TextPrimary))
        .bg(cx.token(Token::Surface0));
    let block = Block::bordered()
        .title(format!(" {title} "))
        .style(style)
        .border_style(Style::new().fg(cx.token(Token::Surface1)).bg(style.bg))
        .title_style(style);
    block.render(area, cx);
    let inner = block.inner(area);
    Rect::new(
        inner.x + 1,
        inner.y,
        inner.width.saturating_sub(2),
        inner.height,
    )
}

fn steps(
    title: &str,
    graph: GraphType,
    values: &[(f64, f64)],
    unit: (&str, f64, &[&str]),
    area: Rect,
    cx: &mut RenderCx<'_>,
) {
    let plot = panel(title, area, cx);
    let style = Style::new()
        .fg(cx.token(Token::TextPrimary))
        .bg(cx.token(Token::Surface0));
    let sets = [Dataset::new(values).name(title).graph_type(graph)];
    Chart::new(&sets)
        .pixels(false)
        .background(style)
        .x_axis(
            Axis::new()
                .title("last 28 s")
                .bounds([0.0, 27.0])
                .labels(&["-28s", "-14s", "now"]),
        )
        .y_axis(
            Axis::new()
                .title(unit.0)
                .bounds([0.0, unit.1])
                .labels(unit.2),
        )
        .render(plot, cx);
}

pub(super) fn draw(cx: &mut RenderCx<'_>, area: Rect, tick: u32) {
    let top = area.height / 2;
    let queue = held_levels(tick, 12.0, 9.0, 0.045, 1.0);
    steps(
        "Queue depth",
        GraphType::Step,
        &queue,
        ("jobs", 24.0, &["0", "12", "24"]),
        Rect::new(area.x, area.y, area.width, top),
        cx,
    );
    let replicas = held_levels(tick, 5.0, 3.0, 0.03, 4.0);
    steps(
        "Replicas",
        GraphType::StepArea,
        &replicas,
        ("pods", 9.0, &["0", "4", "9"]),
        Rect::new(
            area.x,
            area.y + top,
            area.width,
            area.height.saturating_sub(top),
        ),
        cx,
    );
}
