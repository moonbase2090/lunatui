// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::collections::VecDeque;
use std::path::Path;
use std::time::Duration;

use lunatui_core::{Attrs, Color, Grid, Rect, Style};
use lunatui_look::{GradientBar, Ramp, Spark, fade_color};
use lunatui_motion::effect::{Effect, Palette};
use lunatui_motion::{BorderDraw, Ease, slide_offset};
use lunatui_text::VecSource;
use lunatui_theme::{Theme, Token, Variant};
use lunatui_widgets::{
    Alignment, Block, BorderType, Constraint, Padding, Paragraph, ProgressBar, RenderCx, Spinner,
    Table, Widget,
};

use crate::scan::{Counts, FolderRow, RankedFile, ScanEvent, TREND_CELLS, mib};
use crate::{DiskApp, Motion, State};

const METER_COLUMN: usize = 3;
/// Columns between the terminal's left and right edges and the content.
const MARGIN: u16 = 2;
/// Columns between two table columns, and before a chart drawn in a table.
const GUTTER: u16 = 2;
/// Where scan log text starts: after the elapsed time and a gutter.
const LOG_TEXT: u16 = 9;
const RAMP: [[u8; 3]; 5] = [
    [52, 201, 140],
    [56, 150, 140],
    [70, 110, 150],
    [80, 96, 112],
    [54, 64, 68],
];

pub(super) fn theme() -> Theme {
    let mut theme = Theme::builtin(Variant::Dark);
    for (token, color) in [
        (Token::Surface0, Color::Rgb(5, 15, 14)),
        (Token::Surface1, Color::Rgb(19, 42, 35)),
        (Token::TextPrimary, Color::Rgb(213, 232, 226)),
        (Token::TextMuted, Color::Rgb(112, 143, 135)),
        (Token::Border, Color::Rgb(34, 58, 54)),
        (Token::BorderTitle, Color::Rgb(213, 232, 226)),
        (Token::Accent, Color::Rgb(52, 201, 140)),
        (Token::Ok, Color::Rgb(52, 201, 140)),
        (Token::Fail, Color::Rgb(226, 98, 96)),
    ] {
        theme.set_token(token, color);
    }
    theme
}

fn look(cx: &RenderCx<'_>, token: Token) -> Style {
    Style::new()
        .fg(cx.token(token))
        .bg(cx.token(Token::Surface0))
}

#[derive(Clone, Copy)]
struct Reveal {
    phase: f32,
    background: Color,
}

impl Reveal {
    fn new(phase: f32, cx: &RenderCx<'_>) -> Self {
        Self {
            phase,
            background: cx.token(Token::Surface0),
        }
    }

    fn color(self, color: Color, phase: f32) -> Color {
        fade_color(self.background, color, phase)
    }

    fn ink(self, color: Color) -> Color {
        self.color(color, 0.35 + 0.65 * self.phase)
    }

    fn style(self, style: Style) -> Style {
        style.fg(self.ink(style.fg)).bg(self.ink(style.bg))
    }

    fn arrive(self, area: Rect) -> Rect {
        let shift = slide_offset(self.phase, 2);
        let shift = shift.min(area.height.saturating_sub(4));
        Rect::new(
            area.x,
            area.y.saturating_add(shift),
            area.width,
            area.height - shift,
        )
    }
}

type PanelEdges = [Option<(Rect, f32)>; 4];

pub(super) fn reveal_edges(grid: &mut Grid, edges: PanelEdges) {
    let palette = Palette::new([213, 232, 226], [5, 15, 14]);
    let edge =
        Effect::outline(BorderDraw::FromTop, Duration::from_secs(1), Ease::Linear).reversed();
    for (area, progress) in edges.into_iter().flatten() {
        if progress < 1.0 {
            edge.render(Duration::from_secs_f32(progress), grid, area, &palette);
        }
    }
}

impl DiskApp {
    pub(super) fn paint(&self, area: Rect, cx: &mut RenderCx<'_>) -> PanelEdges {
        Block::default()
            .style(look(cx, Token::TextPrimary))
            .render(area, cx);
        let body = Rect::new(
            area.x + MARGIN.min(area.width / 2),
            area.y,
            area.width.saturating_sub(2 * MARGIN),
            area.height,
        );
        let path = match &self.state {
            State::Ready(browser) => browser.inventory.folders[browser.folder].path.as_path(),
            _ => Path::new(""),
        };
        let counts = self.counts();
        let shown = self.motion.counts();
        let heading = look(cx, Token::TextPrimary).with_attrs(Attrs::new().set_bold(true));
        let muted = look(cx, Token::TextMuted);
        let path = display_path(&self.root_label, path);
        text("DISK", column(row(body, 0), 0, 7), heading, cx);
        let breadcrumb = Reveal::new(self.motion.folder(), cx);
        text(
            &path,
            column(
                row(body, 0),
                7 + slide_offset(breadcrumb.phase, 2),
                body.width,
            ),
            breadcrumb.style(muted),
            cx,
        );

        if body.height < 12 {
            text(
                format!(
                    "{} allocated · {} files · {} folders",
                    format_bytes(shown.bytes),
                    shown.files,
                    shown.folders
                ),
                row(body, 1),
                heading,
                cx,
            );
            self.scan_status(row(body, 2), cx);
            text("q  Quit", row(body, 3), muted, cx);
            return [None; 4];
        }

        stats(
            shown,
            self.largest_folder(),
            body,
            Reveal::new(self.motion.band(0), cx),
            cx,
        );

        self.scan_status(row(body, 5), cx);
        let mut bar_area = row(body, 6);
        if body.height >= 24 {
            bar_area.height = 2;
        }
        self.usage(counts, shown, bar_area, cx);

        // With room, a blank row separates the panels from the key help below them.
        let footer_gap = u16::from(body.height >= 30);
        let edges = self.panels(
            counts,
            Rect::new(
                body.x,
                body.y + 9,
                body.width,
                body.height - 10 - footer_gap,
            ),
            cx,
        );
        text(
            match &self.state {
                State::Ready(_) => "↑ ↓ Select    Enter Open    Esc Parent    q Quit",
                _ => "q Quit",
            },
            row(body, body.height - 1),
            muted,
            cx,
        );
        edges
    }

    fn panels(&self, counts: Counts, panes: Rect, cx: &mut RenderCx<'_>) -> PanelEdges {
        let (left, right) = split(panes);
        let expanded = panes.width >= 94 && panes.height >= 15;
        let rank_height = if expanded {
            panes.height * 2 / 3
        } else {
            left.height
        };
        let left_rank = Rect::new(left.x, left.y, left.width, rank_height);
        let right_rank = if expanded {
            Rect::new(right.x, right.y, right.width, rank_height)
        } else {
            right
        };
        let ranks = Reveal::new(self.motion.band(1).min(self.motion.folder()), cx);
        let (folders, folder_edge) = panel("FOLDERS BY SIZE", left_rank, ranks, cx);
        let (files, file_edge) = panel("LARGEST FILES", right_rank, ranks, cx);
        self.rankings(counts, folders, files, ranks, cx);

        let mut edges = [folder_edge, file_edge, None, None];
        if expanded {
            let lower = |area: Rect| {
                Rect::new(
                    area.x,
                    area.y + rank_height,
                    area.width,
                    area.height - rank_height,
                )
            };
            let detail = Reveal::new(self.motion.band(2).min(self.motion.folder()), cx);
            let events = Reveal::new(self.motion.band(3), cx);
            let (details, detail_edge) = panel("FOLDER DETAILS", lower(left), detail, cx);
            let (log, log_edge) = panel("SCAN LOG", lower(right), events, cx);
            self.inspect(details, detail, cx);
            self.events(log, events, cx);
            edges[2] = detail_edge;
            edges[3] = log_edge;
        }
        edges
    }

    fn largest_folder(&self) -> Option<&std::ffi::OsStr> {
        match &self.state {
            State::Ready(browser) => {
                let folder = &browser.inventory.folders[browser.folder];
                let &id = folder.children.first()?;
                let largest = &browser.inventory.folders[id];
                (largest.counts.bytes != 0)
                    .then(|| largest.path.file_name())
                    .flatten()
            }
            State::Scanning(scanning) => {
                let largest = scanning.progress.folders.first()?;
                (largest.counts.bytes != 0).then_some(largest.name.as_os_str())
            }
            State::Failed(_) => None,
        }
    }

    fn scan_status(&self, area: Rect, cx: &mut RenderCx<'_>) {
        match &self.state {
            State::Scanning(scanning) => {
                let tick = self.scan_tick(scanning.started.elapsed(), 80);
                let green = look(cx, Token::Accent);
                Spinner::new(tick)
                    .style(green)
                    .render(column(area, 0, 2), cx);
                let path = display_path(&self.root_label, &scanning.progress.current);
                text(
                    format!("Scanning {path}{}", skipped(scanning.progress.unreadable)),
                    column(area, 2, area.width),
                    green,
                    cx,
                );
            }
            State::Ready(browser) => text(
                format!(
                    "Scan finished in {}{}  ·  Allocated space by folder",
                    format_duration(browser.inventory.duration),
                    skipped(browser.inventory.unreadable)
                ),
                area,
                look(cx, Token::Ok),
                cx,
            ),
            State::Failed(message) => text(
                format!("Scan failed. {}", safe_label(message)),
                area,
                look(cx, Token::Fail),
                cx,
            ),
        }
    }

    fn scan_tick(&self, elapsed: Duration, period_ms: u128) -> u32 {
        if self.motion.is_reduced() {
            return 0;
        }
        u32::try_from(elapsed.as_millis() / period_ms).unwrap_or(u32::MAX)
    }

    fn usage(&self, counts: Counts, shown: Counts, area: Rect, cx: &mut RenderCx<'_>) {
        let mut amounts = Vec::new();
        let motion = match &self.state {
            State::Ready(browser) if browser.folder != 0 => None,
            _ => Some(&self.motion),
        };
        match &self.state {
            State::Scanning(scanning) => {
                amounts.extend(
                    scanning
                        .progress
                        .folders
                        .iter()
                        .take(16)
                        .map(|folder| (folder.id, folder.counts.bytes)),
                );
                if amounts.iter().all(|&(_, bytes)| bytes == 0) {
                    let tick = self.scan_tick(scanning.started.elapsed(), 24);
                    ProgressBar::new()
                        .indeterminate(tick.saturating_mul(2))
                        .style(look(cx, Token::Accent))
                        .render(area, cx);
                    return;
                }
            }
            State::Ready(browser) => amounts.extend(
                browser.inventory.folders[browser.folder]
                    .children
                    .iter()
                    .take(16)
                    .map(|&id| (id, browser.inventory.folders[id].counts.bytes)),
            ),
            State::Failed(_) => return,
        }
        amounts.retain(|&(_, bytes)| bytes != 0);
        let total = mib(counts.bytes);
        let fill = (mib(shown.bytes) / total.max(f64::MIN_POSITIVE)).min(1.0);
        let mut remainder = total * fill;
        let ramp = Ramp::new(&RAMP);
        let phase = self.motion.gradient_phase();
        let mut bar = GradientBar::new(&ramp, total, cx.token(Token::Surface0))
            .tail(cx.token(Token::Border))
            .phase(phase);
        for (index, &(id, bytes)) in (0_u16..).zip(&amounts) {
            let amount = motion
                .and_then(|motion| motion.row_share(id))
                .map_or_else(|| mib(bytes) * fill, |share| total * share);
            let amount = amount.min(remainder.max(0.0));
            let from = color_position(index, amounts.len());
            let to = color_position(index + 1, amounts.len());
            bar = bar.part(amount, from, to);
            remainder -= amount;
        }
        bar.part(remainder, 1.0, 1.0).render(area, cx);
    }

    fn rankings(
        &self,
        counts: Counts,
        folders: Rect,
        files: Rect,
        reveal: Reveal,
        cx: &mut RenderCx<'_>,
    ) {
        let rows = usize::from(folders.height.saturating_sub(1));
        match &self.state {
            State::Scanning(scanning) => {
                let preview = &scanning.progress;
                folder_table(
                    &preview.folders[..preview.folders.len().min(rows)],
                    counts,
                    FolderWindow {
                        selected: None,
                        offset: 0,
                        total: preview.folders.len(),
                        motion: Some(&self.motion),
                        sampling: (!self.motion.is_reduced()).then(|| scanning.started.elapsed()),
                    },
                    folders,
                    reveal,
                    cx,
                );
                file_table(&preview.files, Path::new(""), files, reveal, cx);
                if preview.folders.is_empty() {
                    text(
                        "Reading folders…",
                        row(folders, 1),
                        reveal.style(look(cx, Token::TextMuted)),
                        cx,
                    );
                }
                if preview.files.is_empty() {
                    text(
                        "Waiting for the first file…",
                        row(files, 1),
                        reveal.style(look(cx, Token::TextMuted)),
                        cx,
                    );
                }
            }
            State::Ready(browser) => {
                let folder = &browser.inventory.folders[browser.folder];
                let start = browser
                    .selection
                    .saturating_sub(rows / 2)
                    .min(folder.children.len().saturating_sub(rows));
                let shown: Vec<_> = folder
                    .children
                    .iter()
                    .skip(start)
                    .take(rows)
                    .map(|&id| FolderRow::new(id, &browser.inventory.folders[id]))
                    .collect();
                folder_table(
                    &shown,
                    counts,
                    FolderWindow {
                        selected: folder.children.get(browser.selection).copied(),
                        offset: start,
                        total: folder.children.len(),
                        motion: (browser.folder == 0 && start == 0).then_some(&self.motion),
                        sampling: None,
                    },
                    folders,
                    reveal,
                    cx,
                );
                file_table(&folder.files, &folder.path, files, reveal, cx);
                if shown.is_empty() {
                    text(
                        "No subfolders",
                        row(folders, 1),
                        reveal.style(look(cx, Token::TextMuted)),
                        cx,
                    );
                }
                if folder.files.is_empty() {
                    text(
                        "No files",
                        row(files, 1),
                        reveal.style(look(cx, Token::TextMuted)),
                        cx,
                    );
                }
            }
            State::Failed(_) => (),
        }
    }

    fn inspect(&self, area: Rect, reveal: Reveal, cx: &mut RenderCx<'_>) {
        let muted = reveal.style(look(cx, Token::TextMuted));
        let ink = reveal.style(look(cx, Token::TextPrimary));
        let State::Ready(browser) = &self.state else {
            if let State::Scanning(scanning) = &self.state {
                text("Reading allocated file blocks", row(area, 0), ink, cx);
                text(
                    format!(
                        "{} files read · {} folders discovered",
                        scanning.progress.counts.files, scanning.progress.counts.folders
                    ),
                    row(area, 1),
                    muted,
                    cx,
                );
            }
            return;
        };
        let folder = &browser.inventory.folders[browser.folder];
        let selected = folder.children.get(browser.selection);
        let inspected = selected.map_or(folder, |&id| &browser.inventory.folders[id]);
        text(
            display_path(&self.root_label, &inspected.path),
            row(area, 0),
            reveal.style(look(cx, Token::Accent)),
            cx,
        );
        text(
            format!(
                "{} allocated · {} files · {} subfolders",
                format_bytes(inspected.counts.bytes),
                inspected.counts.files,
                inspected.counts.folders
            ),
            row(area, 1),
            ink,
            cx,
        );
        if let Some(&id) = inspected.children.first() {
            let child = &browser.inventory.folders[id];
            let child_name = child.path.file_name().unwrap_or(child.path.as_os_str());
            text(
                format!(
                    "Top subfolder   {}  ·  {}",
                    safe_label(&child_name.to_string_lossy()),
                    format_bytes(child.counts.bytes)
                ),
                row(area, 2),
                muted,
                cx,
            );
        }
        let ranked = Rect::new(
            area.x,
            area.y + 4,
            area.width,
            area.height.saturating_sub(4),
        );
        if !inspected.files.is_empty() {
            file_table(&inspected.files, &inspected.path, ranked, reveal, cx);
        }
    }

    fn events(&self, area: Rect, reveal: Reveal, cx: &mut RenderCx<'_>) {
        let ink = reveal.style(look(cx, Token::TextPrimary));
        let muted = reveal.style(look(cx, Token::TextMuted));
        let events: &VecDeque<ScanEvent> = match &self.state {
            State::Scanning(scanning) => {
                let path = display_path(&self.root_label, &scanning.progress.current);
                text(
                    format!("Now reading {path}"),
                    row(area, 0),
                    reveal.style(look(cx, Token::Accent)),
                    cx,
                );
                &scanning.progress.events
            }
            State::Ready(browser) => {
                let ok = reveal.style(look(cx, Token::Ok));
                let line = row(area, 0);
                text(
                    format_duration(browser.inventory.duration),
                    column(line, 0, LOG_TEXT),
                    ok,
                    cx,
                );
                text("Scan complete", column(line, LOG_TEXT, area.width), ok, cx);
                &browser.inventory.events
            }
            State::Failed(_) => return,
        };
        let max_rows = area.height.saturating_sub(2);
        for (index, event) in (1_u16..).zip(events.iter().rev().take(usize::from(max_rows))) {
            text(
                format_duration(event.elapsed),
                column(row(area, index), 0, LOG_TEXT),
                muted,
                cx,
            );
            text(
                format!(
                    "{}  ·  {} files  ·  {}",
                    safe_label(&event.folder.to_string_lossy()),
                    event.counts.files,
                    format_bytes(event.counts.bytes)
                ),
                column(row(area, index), LOG_TEXT, area.width),
                ink,
                cx,
            );
        }
        if events.len() < usize::from(area.height.saturating_sub(1)) {
            let index = u16::try_from(events.len()).unwrap_or_default() + 1;
            let line = row(area, index);
            text("0.00s", column(line, 0, LOG_TEXT), muted, cx);
            text(
                "Scan started",
                column(line, LOG_TEXT, area.width),
                muted,
                cx,
            );
        }
    }
}

fn stats(
    counts: Counts,
    top: Option<&std::ffi::OsStr>,
    area: Rect,
    reveal: Reveal,
    cx: &mut RenderCx<'_>,
) {
    let muted = reveal.style(look(cx, Token::TextMuted));
    let heading = reveal
        .style(look(cx, Token::TextPrimary))
        .with_attrs(Attrs::new().set_bold(true));
    let values = [
        ("ALLOCATED", format_bytes(counts.bytes)),
        ("FILES", counts.files.to_string()),
        ("FOLDERS", counts.folders.to_string()),
        (
            "LARGEST FOLDER",
            top.map_or_else(|| "—".into(), |name| safe_label(&name.to_string_lossy())),
        ),
    ];
    let width = area.width / 4;
    for (index, (label, value)) in (0_u16..).zip(values) {
        let x = index * width;
        text(label, column(row(area, 2), x, width), muted, cx);
        text(value, column(row(area, 3), x, width), heading, cx);
    }
}

fn color_position(index: u16, count: usize) -> f32 {
    let last = u16::try_from(count.saturating_sub(1).clamp(1, 15)).unwrap_or(15);
    f32::from(index.min(last)) / f32::from(last)
}

#[derive(Clone, Copy)]
struct FolderWindow<'a> {
    selected: Option<usize>,
    offset: usize,
    total: usize,
    motion: Option<&'a Motion>,
    sampling: Option<Duration>,
}

fn folder_table(
    folders: &[FolderRow],
    counts: Counts,
    window: FolderWindow<'_>,
    area: Rect,
    reveal: Reveal,
    cx: &mut RenderCx<'_>,
) {
    let ink = reveal.style(look(cx, Token::TextPrimary));
    let muted = reveal.style(look(cx, Token::TextMuted));
    let trends = area.width >= 43;
    let meters = area.width >= 62;
    let columns = folder_columns(trends, meters);
    let selected = folders
        .iter()
        .position(|folder| Some(folder.id) == window.selected);
    let ramp = Ramp::new(&RAMP);
    let phase = window.motion.map_or(0.0, Motion::gradient_phase);
    let mut styles = Vec::with_capacity(folders.len());
    let source = VecSource::from_rows(
        folders
            .iter()
            .enumerate()
            .map(|(index, folder)| {
                let share = u128::from(folder.counts.bytes) * 100 / u128::from(counts.bytes.max(1));
                let name = safe_label(&folder.name.to_string_lossy());
                let mut row = vec![
                    if selected == Some(index) {
                        "▎"
                    } else {
                        "▪"
                    }
                    .into(),
                    name,
                    format_bytes(folder.counts.bytes),
                    format!("{share}%"),
                    folder.counts.files.to_string(),
                ];
                if trends {
                    row.extend([String::new(), String::new()]);
                }
                let rank = u16::try_from(window.offset + index).unwrap_or(u16::MAX);
                let color = reveal.ink(lunatui_look::cycle(
                    &ramp,
                    color_position(rank, window.total),
                    phase,
                ));
                let mut row_styles = folder_styles(selected == Some(index), color, reveal, cx);
                if meters {
                    row.insert(METER_COLUMN, String::new());
                    row_styles.insert(METER_COLUMN, Style::new());
                }
                styles.push(row_styles);
                row
            })
            .collect(),
    );
    let style = |row: usize, column: usize| {
        styles
            .get(row)
            .and_then(|cells| cells.get(column))
            .copied()
            .unwrap_or_default()
    };
    let table = Table::new(
        &source,
        columns.iter().map(|&(width, _, _)| width).collect(),
    )
    .style(ink)
    .alignments(columns.iter().map(|&(_, _, alignment)| alignment).collect())
    .cell_styles(style)
    .highlight_style(Style::new().bg(reveal.ink(cx.token(Token::Surface1))))
    .selected(selected);
    let headings = table
        .clone()
        .header(columns.iter().map(|&(_, title, _)| (title, muted)));
    let positions = folder_positions(folders, window.motion, area.height.saturating_sub(1));
    if positions
        .iter()
        .enumerate()
        .any(|(index, &position)| index + 1 != usize::from(position))
    {
        headings.render(row(area, 0), cx);
        for (index, &position) in positions.iter().enumerate().rev() {
            table.clone().offset(index).render(row(area, position), cx);
        }
    } else {
        headings.render(area, cx);
    }
    if trends {
        let charts = FolderCharts {
            ramp: &ramp,
            phase,
            window,
            bytes: counts.bytes,
            reveal,
            meter: meters.then(|| table.column_areas(area)[METER_COLUMN]),
            trend: table.column_areas(area)[columns.len() - 1],
        };
        charts.render(folders, positions, cx);
    }
}

fn folder_styles(selected: bool, color: Color, reveal: Reveal, cx: &RenderCx<'_>) -> Vec<Style> {
    let accent = reveal.ink(cx.token(Token::Accent));
    let swatch = if selected { accent } else { color };
    let name = Style::new()
        .fg(reveal.ink(cx.token(Token::TextPrimary)))
        .with_attrs(Attrs::new().set_bold(selected));
    let secondary = Style::new().fg(reveal.ink(cx.token(Token::TextMuted)));
    vec![
        Style::new().fg(swatch),
        name,
        name,
        secondary,
        secondary,
        Style::new(),
        Style::new().fg(accent),
    ]
}

fn folder_positions(folders: &[FolderRow], motion: Option<&Motion>, visible: u16) -> Vec<u16> {
    let mut positions = Vec::with_capacity(folders.len());
    for (index, folder) in (0_u16..).zip(folders) {
        let rank = motion.and_then(|motion| motion.row_rank(folder.id));
        let preferred = rank.map_or(index, |rank| {
            (0..visible)
                .find(|&slot| rank < f64::from(slot) + 0.5)
                .unwrap_or(visible.saturating_sub(1))
        });
        let nearest = if positions.contains(&(preferred + 1)) {
            (0..visible)
                .filter(|slot| !positions.contains(&(slot + 1)))
                .min_by_key(|slot| preferred.abs_diff(*slot))
                .unwrap_or(preferred)
        } else {
            preferred
        };
        positions.push(nearest + 1);
    }
    positions
}

/// The folder table's columns. Folder names and the share meter split the spare width two
/// to one, so a wide panel grows the meter instead of leaving a gap after each name. The scan
/// chart follows a gutter, with its label where the chart starts.
fn folder_columns(trends: bool, meters: bool) -> Vec<(Constraint, &'static str, Alignment)> {
    let mut columns = vec![
        (Constraint::Length(2), "", Alignment::Left),
        (
            Constraint::Fill(if meters { 2 } else { 1 }),
            "Folder",
            Alignment::Left,
        ),
        (Constraint::Length(10), "Allocated", Alignment::Right),
        (Constraint::Length(6), "Share", Alignment::Right),
        (Constraint::Length(8), "Files", Alignment::Right),
    ];
    if trends {
        columns.extend([
            (Constraint::Length(GUTTER), "", Alignment::Left),
            (Constraint::Length(TREND_CELLS), "Scan I/O", Alignment::Left),
        ]);
    }
    if meters {
        columns.insert(METER_COLUMN, (Constraint::Fill(1), "", Alignment::Left));
    }
    columns
}

struct FolderCharts<'a> {
    ramp: &'a Ramp,
    phase: f32,
    window: FolderWindow<'a>,
    bytes: u64,
    reveal: Reveal,
    meter: Option<Rect>,
    trend: Rect,
}

impl FolderCharts<'_> {
    fn render(&self, folders: &[FolderRow], positions: Vec<u16>, cx: &mut RenderCx<'_>) {
        let track = self.reveal.ink(cx.token(Token::Border));
        for (index, (folder, position)) in folders.iter().zip(positions).enumerate().rev() {
            let ground = if self.window.selected == Some(folder.id) {
                self.reveal.ink(cx.token(Token::Surface1))
            } else {
                cx.token(Token::Surface0)
            };
            let (samples, scroll) = self.window.sampling.map_or_else(
                || (folder.activity.samples(), 1.0),
                |elapsed| folder.activity.sliding_samples(elapsed),
            );
            Spark::new(self.ramp, &samples, ground)
                .least_span(16.0)
                .scroll(scroll)
                .phase(self.phase)
                .render(column(row(self.trend, position), 0, TREND_CELLS), cx);
            if let Some(meter) = self.meter {
                let share = self
                    .window
                    .motion
                    .and_then(|motion| motion.row_share(folder.id))
                    .unwrap_or_else(|| mib(folder.counts.bytes) / mib(self.bytes.max(1)));
                let rank = u16::try_from(self.window.offset + index).unwrap_or(u16::MAX);
                let from = color_position(rank, self.window.total);
                let to = color_position(rank.saturating_add(1), self.window.total);
                GradientBar::new(self.ramp, 1.0, ground)
                    .part(share, from, to)
                    .phase(self.phase)
                    .tail(track)
                    .render(
                        column(row(meter, position), 2, meter.width.saturating_sub(3)),
                        cx,
                    );
            }
        }
    }
}

fn file_table(
    files: &[RankedFile],
    folder: &Path,
    area: Rect,
    reveal: Reveal,
    cx: &mut RenderCx<'_>,
) {
    let ink = reveal.style(look(cx, Token::TextPrimary));
    let muted = reveal.style(look(cx, Token::TextMuted));
    let source = VecSource::from_rows(
        files
            .iter()
            .take(usize::from(area.height))
            .map(|file| {
                let path = file.path.strip_prefix(folder).unwrap_or(&file.path);
                let name = path.file_name().unwrap_or(path.as_os_str());
                let parent = path.parent().unwrap_or_else(|| Path::new(""));
                let location = if parent.as_os_str().is_empty() {
                    "·".into()
                } else {
                    safe_label(&parent.to_string_lossy())
                };
                vec![
                    safe_label(&name.to_string_lossy()),
                    format!("  {location}"),
                    format_bytes(file.bytes),
                    format_duration(file.found),
                ]
            })
            .collect(),
    );
    let mut widths = vec![
        Constraint::Fill(5),
        Constraint::Fill(4),
        Constraint::Length(11),
    ];
    let mut headers = vec![("File", muted), ("  Folder", muted), ("Allocated", muted)];
    if area.width >= 54 {
        widths.push(Constraint::Length(8));
        headers.push(("Found", muted));
    }
    Table::new(&source, widths)
        .style(ink)
        .header(headers)
        .column_styles(vec![ink, muted, ink, muted])
        .alignments(vec![
            Alignment::Left,
            Alignment::Left,
            Alignment::Right,
            Alignment::Right,
        ])
        .render(area, cx);
}

fn panel(
    title: &str,
    area: Rect,
    reveal: Reveal,
    cx: &mut RenderCx<'_>,
) -> (Rect, Option<(Rect, f32)>) {
    let area = reveal.arrive(area);
    let edge = look(cx, Token::Border);
    let border = Block::bordered()
        .style(look(cx, Token::TextPrimary))
        .border_type(BorderType::Rounded)
        .border_style(edge.fg(reveal.color(edge.fg, reveal.phase)))
        .title_style(reveal.style(look(cx, Token::BorderTitle)))
        .padding(Padding {
            left: 1,
            right: 1,
            ..Padding::ZERO
        })
        .title(format!(" {title} "));
    border.render(area, cx);
    (
        border.inner(area),
        (reveal.phase < 1.0).then_some((area, reveal.phase)),
    )
}

fn split(area: Rect) -> (Rect, Rect) {
    if area.width >= 94 || (area.height < 8 && area.width >= 54) {
        let share = if area.width >= 116 { 57 } else { 53 };
        let left = area.width * share / 100;
        return (
            Rect::new(area.x, area.y, left, area.height),
            Rect::new(
                area.x + left + 1,
                area.y,
                area.width - left - 1,
                area.height,
            ),
        );
    }
    let rows = area.height / 2;
    (
        Rect::new(area.x, area.y, area.width, rows),
        Rect::new(area.x, area.y + rows, area.width, area.height - rows),
    )
}

fn row(area: Rect, index: u16) -> Rect {
    Rect::new(
        area.x,
        area.y.saturating_add(index),
        area.width,
        u16::from(index < area.height),
    )
}

fn column(area: Rect, x: u16, width: u16) -> Rect {
    Rect::new(
        area.x.saturating_add(x),
        area.y,
        width.min(area.width.saturating_sub(x)),
        area.height,
    )
}

fn text(value: impl Into<String>, area: Rect, style: Style, cx: &mut RenderCx<'_>) {
    Paragraph::new(value).style(style).render(area, cx);
}

fn display_path(root: &str, path: &Path) -> String {
    if path.as_os_str().is_empty() {
        root.to_owned()
    } else {
        format!("{root}/{}", safe_label(&path.to_string_lossy()))
    }
}

pub(super) fn safe_label(label: &str) -> String {
    label
        .chars()
        .map(|ch| if ch.is_control() { '�' } else { ch })
        .collect()
}

fn skipped(unreadable: usize) -> String {
    if unreadable == 0 {
        String::new()
    } else {
        format!("  ·  {unreadable} unreadable")
    }
}

fn format_duration(duration: Duration) -> String {
    format!("{:.2}s", duration.as_secs_f64())
}

fn format_bytes(bytes: u64) -> String {
    for (unit, base) in [
        ("TiB", 1 << 40),
        ("GiB", 1 << 30),
        ("MiB", 1 << 20),
        ("KiB", 1 << 10),
    ] {
        if bytes >= base {
            return format!("{}.{:01} {unit}", bytes / base, (bytes % base) * 10 / base);
        }
    }
    format!("{bytes} B")
}
