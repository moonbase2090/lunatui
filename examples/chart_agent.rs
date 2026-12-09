// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("README.md")]

use std::env;
use std::error::Error;
use std::io::{self, Write};
use std::thread;
use std::time::{Duration, Instant};

use lunatui_core::subcell::GlyphCapabilities;
use lunatui_core::{Attrs, ClusterTable, Grid, Rect, Size, Style};
use lunatui_runtime::{
    AccessibilityRole as Role, Action, Agent, AgentControl, ChartCapabilities, ChartRenderConfig,
    ChartRenderMode as Mode, HitId, HitMap, Selector, Snapshot,
};
use lunatui_term::{ColorMode, Encoder};
use lunatui_theme::{Theme, Token, Variant};
use lunatui_widgets::{
    Axis, Block, BorderType, Chart, Dataset, GraphType, Heatmap, HeatmapCell, HeatmapRow, Marker,
    NamedControl, Paragraph, RenderCx, Sparkline, Widget,
};

const WIDTH: u16 = 120;
const HEIGHT: u16 = 36;
const SERVICES: [&str; 6] = ["edge", "auth", "search", "billing", "queue", "storage"];
const HOURS: [&str; 12] = [
    "00", "02", "04", "06", "08", "10", "12", "14", "16", "18", "20", "22",
];

enum Step {
    Cell(&'static str),
    Mode(&'static str, Mode),
}

const STEPS: [(u32, Step); 4] = [
    (45, Step::Cell("2,7")),
    (105, Step::Cell("4,3")),
    (165, Step::Mode("CPU", Mode::Braille)),
    (225, Step::Mode("Requests", Mode::Braille)),
];

#[derive(Clone, Copy)]
struct State {
    cpu: Mode,
    requests: Mode,
    selected: Option<HeatmapCell>,
}

fn cpu_points() -> Vec<(f64, f64)> {
    (0..48)
        .map(|x| {
            let t = f64::from(x);
            let load = 46.0 + 22.0 * (t / 5.0).sin() + 12.0 * (t / 2.3).cos();
            let spike = if (30..36).contains(&x) { 18.0 } else { 0.0 };
            (t, (load + spike).clamp(0.0, 100.0))
        })
        .collect()
}

fn request_samples() -> Vec<u64> {
    (0_u64..62)
        .map(|x| 40 + (x * 37 % 23) + if (40..46).contains(&x) { 30 } else { 0 })
        .collect()
}

fn errors() -> [[Option<u64>; 12]; 6] {
    std::array::from_fn(|row| {
        std::array::from_fn(|column| {
            if row == 5 && column == 10 {
                return None;
            }
            let base = (row * 13 + column * 7) % 29;
            let incident = if row == 2 && (6..9).contains(&column) {
                60
            } else {
                0
            };
            Some(u64::try_from(4 + base + incident).unwrap_or(0))
        })
    })
}

fn heatmap_act(state: &mut State, action: &Action) -> lunatui_runtime::Outcome {
    let samples = errors();
    let rows: [HeatmapRow<'_>; 6] =
        std::array::from_fn(|row| HeatmapRow::new(SERVICES[row], &samples[row]));
    Heatmap::new(&rows)
        .column_labels(&HOURS)
        .range(0..=100)
        .act(&mut state.selected, action)
}

fn panel(cx: &mut RenderCx<'_>, area: Rect, title: &str, style: Style) -> Rect {
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .title(title)
        .style(style)
        .border_style(style.fg(cx.token(Token::Accent)));
    block.render(area, cx);
    block.inner(area)
}

fn draw(
    grid: &mut Grid,
    clusters: &mut ClusterTable,
    theme: &Theme,
    state: State,
    log: &[String],
) -> HitMap {
    *grid = Grid::new(WIDTH, HEIGHT);
    let mut hits = HitMap::new();
    let glyphs = GlyphCapabilities::default().braille(true);
    let config =
        ChartRenderConfig::new(Mode::Auto, ChartCapabilities::default().with_glyphs(glyphs));
    let mut cx = RenderCx::new(grid, clusters, theme)
        .chart_render_config(config)
        .hit_map(&mut hits);
    let ground = Style::new()
        .fg(cx.token(Token::TextPrimary))
        .bg(cx.token(Token::Surface0));
    let raised = ground.bg(cx.token(Token::Surface1));
    Block::new()
        .style(ground)
        .render(Rect::new(0, 0, WIDTH, HEIGHT), &mut cx);
    Paragraph::new(" LUNATUI  /  service health, read and driven by an agent")
        .style(raised.with_attrs(Attrs::new().set_bold(true)))
        .render(Rect::new(0, 0, WIDTH, 1), &mut cx);

    let points = cpu_points();
    let datasets = [Dataset::new(&points)
        .name("cpu")
        .graph_type(GraphType::Line)
        .marker(Marker::Dot)
        .style(Style::new().fg(cx.token(Token::Accent)))];
    let chart = Chart::new(&datasets)
        .x_axis(Axis::new().bounds([0.0, 47.0]))
        .y_axis(Axis::new().bounds([0.0, 100.0]))
        .legend_position(None)
        .chart_render_mode(state.cpu);
    let inner = panel(&mut cx, Rect::new(1, 2, 66, 13), "CPU %", ground);
    NamedControl::new(HitId(1), Role::Chart, &chart)
        .name("CPU")
        .render(inner, &mut cx);

    let samples = request_samples();
    let sparkline = Sparkline::new(&samples)
        .pixels(false)
        .style(ground.fg(cx.token(Token::Ok)))
        .chart_render_mode(state.requests);
    let inner = panel(&mut cx, Rect::new(1, 15, 66, 5), "Requests / s", ground);
    NamedControl::new(HitId(2), Role::Chart, &sparkline)
        .name("Requests")
        .render(inner, &mut cx);

    let readings = errors();
    let rows: [HeatmapRow<'_>; 6] =
        std::array::from_fn(|row| HeatmapRow::new(SERVICES[row], &readings[row]));
    let map = Heatmap::new(&rows)
        .column_labels(&HOURS)
        .cell_size(Size::new(4, 2))
        .range(0..=100)
        .selected(state.selected);
    let inner = panel(&mut cx, Rect::new(1, 20, 66, 15), "Errors by hour", ground);
    NamedControl::new(HitId(3), Role::Heatmap, &map)
        .name("Errors")
        .render(inner, &mut cx);

    let inner = panel(&mut cx, Rect::new(68, 2, 51, 33), "Agent", ground);
    let muted = ground.fg(cx.token(Token::TextMuted));
    for (row, line) in log.iter().enumerate() {
        let Ok(y) = u16::try_from(row) else { break };
        if y >= inner.height {
            break;
        }
        let style = if line.starts_with('>') {
            ground.with_attrs(Attrs::new().set_bold(true))
        } else {
            muted
        };
        Paragraph::new(line.as_str()).style(style).render(
            Rect::new(inner.x + 1, inner.y + y, inner.width - 1, 1),
            &mut cx,
        );
    }
    hits
}

fn role(control: &AgentControl) -> &'static str {
    match control.role {
        Role::Chart => "chart",
        Role::Heatmap => "heatmap",
        _ => "other",
    }
}

fn mode(control: &AgentControl) -> String {
    control.chart_render_mode.map_or_else(
        || "no render mode".to_owned(),
        |state| {
            format!(
                "requested {}, effective {}",
                state.requested().name(),
                state.effective().map_or("none", Mode::name)
            )
        },
    )
}

fn line_of(control: &AgentControl, key: &str) -> String {
    control
        .value
        .as_deref()
        .unwrap_or("")
        .lines()
        .find(|line| line.starts_with(key))
        .unwrap_or("")
        .to_owned()
}

type Fallible<T> = Result<T, Box<dyn Error>>;

fn read(snapshot: &Snapshot, role: Role, name: &str) -> Fallible<AgentControl> {
    snapshot
        .find(Selector::new(role, name))
        .map_err(|error| format!("{name}: {error:?}"))?
        .cloned()
        .ok_or_else(|| format!("no {name} control").into())
}

fn first_read(hits: &HitMap) -> Fallible<Vec<String>> {
    let snapshot = Agent::snapshot(hits, None);
    let mut lines = vec!["> snapshot".to_owned()];
    for control in snapshot.controls() {
        lines.push(format!("  {:<9}{}", control.name, role(control)));
        lines.push(format!("    {}", mode(control)));
        let actions: Vec<&str> = control.actions.iter().map(|a| a.name()).collect();
        lines.push(format!("    {}", actions.join(", ")));
    }
    let errors = read(&snapshot, Role::Heatmap, "Errors")?;
    lines.push(format!("    Errors {}", line_of(&errors, "selected:")));
    lines.push(String::new());
    Ok(lines)
}

fn run(tick: u32) -> Fallible<(Grid, ClusterTable, HitMap)> {
    let theme = Theme::builtin(Variant::Dark);
    let mut grid = Grid::new(WIDTH, HEIGHT);
    let mut clusters = ClusterTable::new();
    let mut state = State {
        cpu: Mode::Auto,
        requests: Mode::Auto,
        selected: None,
    };
    let mut log = Vec::new();
    let hits = draw(&mut grid, &mut clusters, &theme, state, &log);
    log = first_read(&hits)?;
    let mut hits = draw(&mut grid, &mut clusters, &theme, state, &log);
    for (at, step) in &STEPS {
        if *at > tick {
            break;
        }
        let mut agent = Agent::new();
        let (role, name, action, call) = match step {
            Step::Cell(cell) => (
                Role::Heatmap,
                "Errors",
                Action::SetValue((*cell).to_owned()),
                format!("> Errors set_value \"{cell}\""),
            ),
            Step::Mode(name, mode) => (
                Role::Chart,
                *name,
                Action::SetChartRenderMode(*mode),
                format!("> {name} set_chart_render_mode {}", mode.name()),
            ),
        };
        agent
            .act(&hits, Selector::new(role, name), action)
            .map_err(|error| format!("{name}: {error:?}"))?;
        let request = agent.take().ok_or("no queued request")?;
        let outcome = match step {
            Step::Cell(_) => heatmap_act(&mut state, &request.action),
            Step::Mode("CPU", _) => request
                .apply(&mut state.cpu, request.context())
                .into_value()
                .ok_or("the mode was not applied")?,
            Step::Mode(_, _) => request
                .apply(&mut state.requests, request.context())
                .into_value()
                .ok_or("the mode was not applied")?,
        };
        log.push(call);
        hits = draw(&mut grid, &mut clusters, &theme, state, &log);
        let control = read(&Agent::snapshot(&hits, None), role, name)?;
        match step {
            Step::Cell(_) => {
                log.push(format!(
                    "  {outcome:?}: {}  {}",
                    line_of(&control, "selected:"),
                    line_of(&control, "reading:")
                ));
            }
            Step::Mode(..) => log.push(format!("  {outcome:?}: {}", mode(&control))),
        }
        hits = draw(&mut grid, &mut clusters, &theme, state, &log);
    }
    Ok((grid, clusters, hits))
}

fn main() -> Fallible<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let flag = |name: &str, default: u32| -> u32 {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .and_then(|v| v.parse().ok())
            .unwrap_or(default)
    };
    let tick = flag("--tick", 299);
    if args.iter().any(|a| a == "--agent") {
        let (_, _, hits) = run(tick)?;
        Agent::snapshot(&hits, None).write_json(io::stdout().lock())?;
        return Ok(());
    }
    if args.iter().any(|a| a == "--snapshot") {
        let (grid, clusters, _) = run(tick)?;
        if args.iter().any(|a| a == "--ansi") {
            let mut encoder = Encoder::new();
            io::stdout().write_all(encoder.encode_diff(
                &Grid::new(WIDTH, HEIGHT),
                &grid,
                &clusters,
                ColorMode::TrueColor,
            ))?;
        } else {
            print!("{}", grid.display_text(&clusters));
        }
        return Ok(());
    }
    let frames = flag("--frames", 300);
    let period = Duration::from_secs(1) / 30;
    let mut previous = Grid::new(WIDTH, HEIGHT);
    let mut encoder = Encoder::new();
    let mut out = io::stdout().lock();
    out.write_all(b"\x1b[?1049h\x1b[?25l")?;
    let started = Instant::now();
    for tick in 0..frames {
        let (grid, clusters, _) = run(tick)?;
        let mut frame = b"\x1b[?2026h".to_vec();
        frame.extend_from_slice(encoder.encode_diff(
            &previous,
            &grid,
            &clusters,
            ColorMode::TrueColor,
        ));
        frame.extend_from_slice(b"\x1b[?2026l");
        out.write_all(&frame)?;
        out.flush()?;
        previous = grid;
        let due = started + period * (tick + 1);
        thread::sleep(due.saturating_duration_since(Instant::now()));
    }
    out.write_all(b"\x1b[0m\x1b[?25h\x1b[?1049l")?;
    out.flush()?;
    Ok(())
}
