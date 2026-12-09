// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::path::Path;
use std::time::Duration;

use lunatui_core::{Attrs, Color, Rect, Style};
use lunatui_text::{RowSource, VecSource};
use lunatui_theme::{Theme, Token, Variant};
use lunatui_widgets::{
    Alignment, Block, BorderType, Borders, Constraint, Paragraph, ProgressBar, RenderCx, Spinner,
    Table, Widget,
};

use crate::{Browser, DiskApp, State, scan::Counts};

pub(super) fn theme() -> Theme {
    let mut theme = Theme::builtin(Variant::Dark);
    for (token, color) in [
        (Token::Surface0, Color::Rgb(11, 19, 23)),
        (Token::Surface1, Color::Rgb(22, 35, 40)),
        (Token::TextPrimary, Color::Rgb(225, 241, 235)),
        (Token::TextMuted, Color::Rgb(148, 177, 176)),
        (Token::Border, Color::Rgb(47, 80, 82)),
        (Token::BorderTitle, Color::Rgb(165, 207, 198)),
        (Token::Accent, Color::Rgb(66, 221, 187)),
        (Token::Ok, Color::Rgb(171, 237, 119)),
    ] {
        theme.set_token(token, color);
    }
    theme
}

impl DiskApp {
    pub(super) fn paint(&self, area: Rect, cx: &mut RenderCx<'_>) {
        let background = Style::new().bg(cx.token(Token::Surface0));
        Block::default().style(background).render(area, cx);
        let body = Rect::new(1, 0, area.width.saturating_sub(2), area.height);
        let head = background
            .fg(cx.token(Token::Accent))
            .with_attrs(Attrs::default().set_bold(true));
        let muted = background.fg(cx.token(Token::TextMuted));
        text("Disk inventory", row(body, 0), head, cx);
        let (path, counts) = match &self.state {
            State::Scanning(scanning) => (Path::new(""), scanning.progress.counts),
            State::Ready(browser) => {
                let current = &browser.inventory.folders[browser.folder];
                (current.path.as_path(), current.counts)
            }
            State::Failed(_) => (Path::new(""), Counts::default()),
        };
        text(
            display_path(&self.root_label, path),
            row(body, 1),
            muted,
            cx,
        );
        text(
            format!(
                "{} allocated     {} files     {} folders",
                format_bytes(counts.bytes),
                counts.files,
                counts.folders
            ),
            row(body, 2),
            head,
            cx,
        );

        if body.height < 9 {
            text("q  Quit", row(body, 3), muted, cx);
            return;
        }

        let panes = Rect::new(body.x, 4, body.width, body.height - 8);
        let (folders, files) = split(panes);
        let folder_body = panel(" Folders ", folders, cx);
        let file_body = panel(" Largest files ", files, cx);
        if let State::Ready(browser) = &self.state {
            rankings(browser, folder_body, file_body, cx);
        }

        let status = row(body, body.height - 4);
        let bar = row(body, body.height - 3);
        match &self.state {
            State::Scanning(scanning) => {
                let tick =
                    u32::try_from(scanning.started.elapsed().as_millis() / 16).unwrap_or(u32::MAX);
                Spinner::new(tick / 5)
                    .style(head)
                    .render(Rect::new(status.x, status.y, status.width.min(2), 1), cx);
                let status = Rect::new(
                    status.x + 2,
                    status.y,
                    status.width.saturating_sub(2),
                    status.height,
                );
                let path = display_path(&self.root_label, &scanning.progress.current);
                text(
                    format!("Scanning {path}{}", skipped(scanning.progress.unreadable)),
                    status,
                    muted,
                    cx,
                );
                ProgressBar::new()
                    .indeterminate(tick.saturating_mul(2))
                    .render(bar, cx);
            }
            State::Ready(browser) => {
                let ok = background.fg(cx.token(Token::Ok));
                text(
                    format!(
                        "Scan finished in {}{}",
                        format_duration(browser.inventory.duration),
                        skipped(browser.inventory.unreadable)
                    ),
                    status,
                    ok,
                    cx,
                );
                ProgressBar::new().ratio(1.0).style(ok).render(bar, cx);
            }
            State::Failed(message) => {
                text(
                    format!("Scan failed. {}", safe_label(message)),
                    status,
                    background.fg(cx.token(Token::Fail)),
                    cx,
                );
            }
        }
        text(
            "↑ ↓  Select     Enter  Open     Esc  Parent     q  Quit",
            row(body, body.height - 1),
            muted,
            cx,
        );
    }
}

fn rankings(browser: &Browser, folder_area: Rect, file_area: Rect, cx: &mut RenderCx<'_>) {
    let body = Style::new()
        .fg(cx.token(Token::TextPrimary))
        .bg(cx.token(Token::Surface0));
    let header = body.fg(cx.token(Token::TextMuted));
    let selected = Style::new()
        .fg(cx.token(Token::Ok))
        .bg(cx.token(Token::Surface1));
    let folders = Table::new(
        &browser.folders,
        vec![
            Constraint::Fill(1),
            Constraint::Length(11),
            Constraint::Length(7),
            Constraint::Length(8),
        ],
    )
    .style(body)
    .header([
        ("Folder", header),
        ("Allocated", header),
        ("Share", header),
        ("Files", header),
    ])
    .alignments(vec![
        Alignment::Left,
        Alignment::Right,
        Alignment::Right,
        Alignment::Right,
    ])
    .highlight_style(selected)
    .selected((!browser.folders.is_empty()).then_some(browser.selection));
    let rows = folders.data_rows(folder_area);
    let offset = browser
        .selection
        .saturating_sub(rows / 2)
        .min(browser.folders.len().saturating_sub(rows));
    folders.offset(offset).render(folder_area, cx);

    let files = Table::new(
        &browser.files,
        vec![
            Constraint::Fill(3),
            Constraint::Fill(2),
            Constraint::Length(11),
        ],
    )
    .style(body)
    .header([
        ("File", header),
        ("  Folder", header),
        ("Allocated", header),
    ])
    .column_styles(vec![body, header, body])
    .alignments(vec![Alignment::Left, Alignment::Left, Alignment::Right]);
    files.render(file_area, cx);
    empty(&browser.folders, "No subfolders", folder_area, header, cx);
    empty(&browser.files, "No files", file_area, header, cx);
}

fn empty(source: &VecSource, label: &str, area: Rect, style: Style, cx: &mut RenderCx<'_>) {
    if source.is_empty() {
        text(label, row(area, 1), style, cx);
    }
}

fn panel(title: &str, area: Rect, cx: &mut RenderCx<'_>) -> Rect {
    let background = Style::new().bg(cx.token(Token::Surface0));
    let border = Block::default()
        .style(background)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(background.fg(cx.token(Token::Border)))
        .title_style(background.fg(cx.token(Token::BorderTitle)))
        .title(title);
    border.render(area, cx);
    border.inner(area)
}

fn split(area: Rect) -> (Rect, Rect) {
    if area.width >= 84 {
        let left = area.width / 2;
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
        area.y + index,
        area.width,
        u16::from(index < area.height),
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
        format!("   {unreadable} unreadable")
    }
}

fn format_duration(duration: Duration) -> String {
    format!("{:.2}s", duration.as_secs_f64())
}

pub(super) fn format_bytes(bytes: u64) -> String {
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
