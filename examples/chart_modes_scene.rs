// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::subcell::GlyphCapabilities;
use lunatui_core::{Rect, Style};
use lunatui_runtime::{ChartCapabilities, ChartRenderConfig, ChartRenderMode as Mode};
use lunatui_term::{Caps, ColorDepth};
use lunatui_theme::Token;
use lunatui_widgets::{
    Axis, Block, Chart, Dataset, GraphType, PieChart, PieSlice, RenderCx, Sparkline, Widget,
};

pub(super) fn config() -> ChartRenderConfig {
    let glyphs = GlyphCapabilities::default()
        .octants(true)
        .diagonal_wedges(true)
        .sextants(true)
        .blocks(true)
        .braille(true);
    let mut terminal = Caps::default();
    terminal.color = ColorDepth::TrueColor;
    ChartRenderConfig::new(
        Mode::Auto,
        ChartCapabilities::from_terminal(&terminal).with_glyphs(glyphs),
    )
}

pub(super) fn draw(cx: &mut RenderCx<'_>, area: Rect, tick: u32) {
    let surface = Style::new()
        .fg(cx.token(Token::TextPrimary))
        .bg(cx.token(Token::Surface0));
    Block::new().style(surface).render(area, cx);
    let top = area.height / 3;
    let half = area.width / 2;
    let phase = f64::from(tick % 72) * std::f64::consts::TAU / 72.0;
    let points: Vec<_> = (0..48)
        .map(|step| {
            let x = f64::from(step);
            let y = 5.0 + 3.2 * (x * 0.18 + phase).sin() + (x * 0.49 + phase).cos();
            (x, y)
        })
        .collect();
    let series = [Dataset::new(&points)
        .graph_type(GraphType::Line)
        .style(Style::new().fg(cx.token(Token::Accent)))];
    for (mode, title, x, y) in [
        (Mode::Octants, " Octants ", 0, 0),
        (Mode::DiagonalWedges, " Diagonal wedges ", half, 0),
        (Mode::Sextants, " Sextants ", 0, top),
        (Mode::Braille, " Braille ", half, top),
    ] {
        let tile = Rect::new(area.x + x, area.y + y, half, top);
        let inner = panel(cx, tile, title, surface);
        Chart::new(&series)
            .chart_render_mode(mode)
            .background(surface)
            .x_axis(Axis::new().bounds([0.0, 47.0]))
            .y_axis(Axis::new().bounds([0.0, 10.0]))
            .render(inner, cx);
    }
    let third = area.width / 3;
    let y = area.y + top * 2;
    let height = area.height - top * 2;
    let samples: Vec<_> = (0..third.saturating_sub(2))
        .map(|column| 12 + (u64::from(column) * 17 + u64::from(tick)) % 74)
        .collect();
    for (mode, title, x) in [
        (Mode::BlendedEighths, " Blended eighths ", 0),
        (Mode::PlainEighths, " Plain eighths ", third),
    ] {
        let inner = panel(cx, Rect::new(area.x + x, y, third, height), title, surface);
        Sparkline::new(&samples[..])
            .max(86)
            .chart_render_mode(mode)
            .style(surface.fg(cx.token(Token::Ok)))
            .render(inner, cx);
    }
    let inner = panel(
        cx,
        Rect::new(area.x + third * 2, y, area.width - third * 2, height),
        " Two-color half blocks ",
        surface,
    );
    PieChart::new([
        PieSlice::new("Read", 50.0),
        PieSlice::new("Write", 30.0),
        PieSlice::new("Other", 20.0),
    ])
    .start_angle(phase.to_degrees())
    .chart_render_mode(Mode::TwoColorHalfBlocks)
    .render(inner, cx);
}

fn panel(cx: &mut RenderCx<'_>, area: Rect, title: &str, surface: Style) -> Rect {
    let panel = Block::bordered()
        .title(title)
        .style(surface)
        .border_style(surface.fg(cx.token(Token::TextMuted)))
        .title_style(surface);
    panel.render(area, cx);
    panel.inner(area)
}
