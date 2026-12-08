// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! One chart drawn in a requested render mode, for side-by-side captures. Plain eighths use a
//! sparkline and two-color half blocks a pie chart; every other mode uses a line chart.
//!
//! `cargo run --release -p lunatui --features image-presenter --example chart_modes -- --mode sextants`
//! The footer shows the requested mode and the mode the chart actually used. Press q to quit.

use std::io;

use lunatui::{App, ControlFlow, RunOptions, is_quit, run};
use lunatui_core::{ClusterTable, Grid, Rect, Style};
use lunatui_runtime::{ChartRenderMode, RenderFrame};
use lunatui_term::Event;
use lunatui_theme::{Theme, Token, Variant};
use lunatui_widgets::{
    Axis, Block, Chart, Dataset, GraphType, Paragraph, PieChart, PieSlice, RenderCx, Sparkline,
    Widget,
};

const WIDTH: u16 = 72;
const HEIGHT: u16 = 22;
const MODES: [ChartRenderMode; 12] = [
    ChartRenderMode::Auto,
    ChartRenderMode::LumenVector,
    ChartRenderMode::Kitty,
    ChartRenderMode::Sixel,
    ChartRenderMode::Iterm2,
    ChartRenderMode::Octants,
    ChartRenderMode::DiagonalWedges,
    ChartRenderMode::Sextants,
    ChartRenderMode::BlendedEighths,
    ChartRenderMode::PlainEighths,
    ChartRenderMode::Braille,
    ChartRenderMode::TwoColorHalfBlocks,
];

fn main() -> io::Result<()> {
    let mut args = std::env::args().skip(1);
    let mut mode = ChartRenderMode::Auto;
    while let Some(arg) = args.next() {
        if arg == "--mode" {
            let name = args.next().unwrap_or_default();
            mode = MODES
                .into_iter()
                .find(|m| m.name() == name)
                .ok_or_else(|| io::Error::other(format!("unknown mode {name:?}")))?;
        }
    }
    run(
        Screen { mode, used: None },
        RunOptions::new(WIDTH, HEIGHT).chart_render_mode(mode),
    )
}

struct Screen {
    mode: ChartRenderMode,
    used: Option<ChartRenderMode>,
}

fn wave(index: u32, base: f64, swing: f64, phase: f64) -> f64 {
    let x = f64::from(index);
    (base + swing * ((x * 0.22 + phase).sin() * 0.7 + (x * 0.61 + phase * 1.7).cos() * 0.3))
        .max(0.0)
}

#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the value is clamped to 0..=500 first"
)]
fn sample(value: f64) -> u64 {
    value.clamp(0.0, 500.0).round() as u64
}

fn trace(base: f64, swing: f64, phase: f64) -> Vec<(f64, f64)> {
    (0..64_u32)
        .map(|i| (f64::from(i), wave(i, base, swing, phase)))
        .collect()
}

impl Screen {
    fn draw(&mut self, area: Rect, cx: &mut RenderCx<'_>) {
        let style = Style::new()
            .fg(cx.token(Token::TextPrimary))
            .bg(cx.token(Token::Surface0));
        Block::default().style(style).render(area, cx);
        let plot = Rect::new(2, 1, WIDTH - 4, HEIGHT - 4);
        let state = match self.mode {
            // Sparklines draw plain eighths; pie charts draw two-color half blocks.
            ChartRenderMode::PlainEighths => {
                let samples: Vec<u64> = (0..u32::from(plot.width))
                    .map(|i| sample(wave(i, 330.0, 150.0, 0.0)))
                    .collect();
                Sparkline::new(&samples)
                    .max(500)
                    .style(style)
                    .render_chart(plot, cx)
            }
            ChartRenderMode::TwoColorHalfBlocks => PieChart::new([
                PieSlice::new("api", 46.0),
                PieSlice::new("web", 31.0),
                PieSlice::new("jobs", 23.0),
            ])
            .legend(true)
            .render_chart(plot, cx),
            _ => {
                let requests = trace(330.0, 150.0, 0.0);
                let p95 = trace(190.0, 80.0, 2.0);
                let sets = [
                    Dataset::new(&requests)
                        .name("requests")
                        .graph_type(GraphType::Line),
                    Dataset::new(&p95)
                        .name("p95 ms")
                        .graph_type(GraphType::Line),
                ];
                Chart::new(&sets)
                    .pixels(true)
                    .background(style)
                    .x_axis(
                        Axis::new()
                            .bounds([0.0, 63.0])
                            .labels(&["-60s", "-30s", "now"]),
                    )
                    .y_axis(
                        Axis::new()
                            .bounds([0.0, 500.0])
                            .labels(&["0", "250", "500"]),
                    )
                    .render_chart(plot, cx)
            }
        };
        self.used = state.effective();
        let used = self.used.map_or("existing path", ChartRenderMode::name);
        Paragraph::new(format!("requested {}  used {used}", self.mode.name()))
            .style(style)
            .render(Rect::new(3, HEIGHT - 2, WIDTH - 6, 1), cx);
    }
}

impl App for Screen {
    fn update(&mut self, event: &Event) -> ControlFlow {
        if is_quit(event) {
            ControlFlow::Break
        } else {
            ControlFlow::Continue
        }
    }

    fn render(&mut self, grid: &mut Grid, area: Rect, clusters: &mut ClusterTable) {
        let theme = Theme::builtin(Variant::Dark);
        self.draw(area, &mut RenderCx::new(grid, clusters, &theme));
    }

    fn render_frame(&mut self, frame: &mut RenderFrame<'_>, area: Rect) {
        let theme = Theme::builtin(Variant::Dark);
        let charts = frame.chart_render_config();
        let (grid, clusters, images) = frame.parts();
        self.draw(
            area,
            &mut RenderCx::new(grid, clusters, &theme)
                .image_sink(images)
                .chart_render_config(charts),
        );
    }
}
