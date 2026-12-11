// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::fmt::Write as _;

use lunatui_core::{CellWidth, ClusterTable, Grid};

/// Serializes `grid` for styled snapshot tests: text plus run-length fg/bg/attr layers.
///
/// # Examples
///
/// ```
/// use lunatui_core::{ClusterTable, Color, Grid, Style};
/// use lunatui_test::styled_snapshot;
///
/// let mut grid = Grid::new(4, 1);
/// let mut clusters = ClusterTable::new();
/// grid.put_str(0, 0, Style::new().fg(Color::Indexed(2)), "ok", &mut clusters);
/// let snap = styled_snapshot(&grid, &clusters);
/// assert!(snap.starts_with("@text\n"));
/// assert!(snap.contains("ok"));
/// ```
#[must_use]
pub fn styled_snapshot(grid: &Grid, clusters: &ClusterTable) -> String {
    let mut out = String::from("@text\n");
    out.push_str(&grid.display_text(clusters));
    out.push_str("@fg\n");
    write_color_runs(grid, &mut out, true);
    out.push_str("@bg\n");
    write_color_runs(grid, &mut out, false);
    out.push_str("@attrs\n");
    write_attr_runs(grid, &mut out);
    out
}

fn write_color_runs(grid: &Grid, out: &mut String, fg: bool) {
    for row in 0..grid.height() {
        write_color_runs_for_row(grid, out, row, fg);
    }
}

fn write_color_runs_for_row(grid: &Grid, out: &mut String, row: u16, fg: bool) {
    let mut col = 0_u16;
    while col < grid.width() {
        let Some(cell) = grid.get(col, row) else {
            break;
        };
        let span = style_span_width(grid, col, row);
        let style = cell.style();
        let color = if fg { style.fg } else { style.bg };
        let _ = writeln!(out, "{row}:{col}:{span} {color:?}");
        col += span;
    }
}

fn write_attr_runs(grid: &Grid, out: &mut String) {
    for row in 0..grid.height() {
        let mut col = 0_u16;
        while col < grid.width() {
            let Some(cell) = grid.get(col, row) else {
                break;
            };
            let span = style_span_width(grid, col, row);
            let attrs = cell.style().attrs;
            let _ = writeln!(out, "{row}:{col}:{span} {attrs:?}");
            col += span;
        }
    }
}

fn style_span_width(grid: &Grid, col: u16, row: u16) -> u16 {
    match grid.get(col, row).map(|c| c.meta().width) {
        Some(CellWidth::Two) => 2,
        _ => 1,
    }
}

/// Serializes `grid` compactly for golden files: each row's text, then one line per
/// run of cells that share a style, as `row:first-last fg bg attrs`.
///
/// # Examples
///
/// ```
/// use lunatui_core::{ClusterTable, Color, Grid, Style};
/// use lunatui_test::styled_runs;
///
/// let mut grid = Grid::new(4, 1);
/// let mut clusters = ClusterTable::new();
/// grid.put_str(0, 0, Style::new().fg(Color::Indexed(2)), "ok", &mut clusters);
/// let snap = styled_runs(&grid, &clusters);
/// assert!(snap.starts_with("ok  \n"));
/// assert!(snap.contains("0:0-1 Indexed(2) Default"));
/// ```
#[must_use]
pub fn styled_runs(grid: &Grid, clusters: &ClusterTable) -> String {
    let mut out = grid.display_text(clusters);
    if !out.ends_with('\n') {
        out.push('\n');
    }
    for row in 0..grid.height() {
        let mut start = 0_u16;
        let mut current = None;
        let mut col = 0_u16;
        while col < grid.width() {
            let Some(cell) = grid.get(col, row) else {
                break;
            };
            let style = cell.style();
            let key = (style.fg, style.bg, style.attrs);
            match current {
                Some(previous) if previous == key => {}
                Some((fg, bg, attrs)) => {
                    let _ = writeln!(out, "{row}:{start}-{} {fg:?} {bg:?} {attrs:?}", col - 1);
                    start = col;
                    current = Some(key);
                }
                None => current = Some(key),
            }
            col += style_span_width(grid, col, row);
        }
        if let Some((fg, bg, attrs)) = current {
            let _ = writeln!(out, "{row}:{start}-{} {fg:?} {bg:?} {attrs:?}", col - 1);
        }
    }
    out
}

/// Environment variable that makes [`assert_golden`] write the golden file instead of comparing.
pub const BLESS_VAR: &str = "LUNATUI_BLESS";

/// Compares `actual` with the golden file at `path`.
///
/// With `LUNATUI_BLESS=1` the file is written instead, so a reviewer sees the new
/// output in the diff. A missing file fails rather than being created silently.
/// CRLF and LF line endings compare equal, so a checkout that converts them does
/// not fail; any other difference, a final newline included, does.
///
/// # Errors
///
/// Returns a message naming the first differing line when the file differs from
/// `actual`, or saying the file is missing or could not be written.
pub fn assert_golden(path: &std::path::Path, actual: &str) -> Result<(), String> {
    if std::env::var_os(BLESS_VAR).is_some_and(|value| value == "1") {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|error| format!("create {}: {error}", parent.display()))?;
        }
        return std::fs::write(path, actual)
            .map_err(|error| format!("write {}: {error}", path.display()));
    }
    let Ok(expected) = std::fs::read_to_string(path) else {
        return Err(format!(
            "golden file {} is missing; run with {BLESS_VAR}=1 and review the new file",
            path.display()
        ));
    };
    let expected = expected.replace("\r\n", "\n");
    let actual = actual.replace("\r\n", "\n");
    if expected == actual {
        return Ok(());
    }
    let shared = expected.lines().count().min(actual.lines().count());
    let line = expected
        .lines()
        .zip(actual.lines())
        .position(|(left, right)| left != right)
        .unwrap_or(shared);
    if line == shared && expected.lines().count() == actual.lines().count() {
        return Err(format!(
            "{} differs only in its final newline (golden ends with one: {}, actual: {})\nrerun with {BLESS_VAR}=1 if the change is intended",
            path.display(),
            expected.ends_with('\n'),
            actual.ends_with('\n'),
        ));
    }
    Err(format!(
        "{} differs at line {}:\n  golden: {:?}\n  actual: {:?}\nrerun with {BLESS_VAR}=1 if the change is intended",
        path.display(),
        line + 1,
        expected.lines().nth(line).unwrap_or("<end of file>"),
        actual.lines().nth(line).unwrap_or("<end of file>"),
    ))
}
