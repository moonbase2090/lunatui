// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use lunatui_core::{ClusterTable, Color, Grid, Style};
use lunatui_term::ColorMode;
use lunatui_test::{assert_golden, diff_matches, styled_snapshot};

#[test]
fn styled_snapshot_grid_matches_the_oracle() {
    let mut grid = Grid::new(4, 1);
    let mut clusters = ClusterTable::new();
    grid.put_str(
        0,
        0,
        Style::new().fg(Color::Indexed(1)),
        "ab",
        &mut clusters,
    );
    let snap = styled_snapshot(&grid, &clusters);
    assert!(snap.starts_with("@text\n"));
    assert!(snap.contains("ab"));
    assert!(snap.contains("Indexed(1)"));
    let blank = Grid::new(grid.width(), grid.height());
    let result = diff_matches(&blank, &grid, &clusters, ColorMode::TrueColor);
    assert_eq!(
        result.map_or_else(|err| err.to_string(), |()| String::new()),
        ""
    );
}

#[test]
fn wide_and_combining_snapshot_matches_the_oracle() {
    let mut grid = Grid::new(8, 2);
    let mut clusters = ClusterTable::new();
    let style = Style::new().bg(Color::Rgb(8, 8, 8));
    grid.put_str(0, 0, style, "日本", &mut clusters);
    grid.put_str(0, 1, style, "e\u{301}x", &mut clusters);
    let _snap = styled_snapshot(&grid, &clusters);
    let blank = Grid::new(grid.width(), grid.height());
    let result = diff_matches(&blank, &grid, &clusters, ColorMode::TrueColor);
    assert_eq!(
        result.map_or_else(|err| err.to_string(), |()| String::new()),
        ""
    );
}

fn golden_file(name: &str, content: &str) -> Result<std::path::PathBuf, String> {
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    std::fs::write(&path, content).map_err(|error| error.to_string())?;
    Ok(path)
}

#[test]
fn a_golden_checked_out_with_crlf_endings_matches_lf_output() -> Result<(), String> {
    let path = golden_file("crlf-same.txt", "## scene\r\n0: abc\r\n")?;
    assert_eq!(assert_golden(&path, "## scene\n0: abc\n"), Ok(()));
    Ok(())
}

#[test]
fn a_crlf_golden_still_fails_on_a_changed_line() -> Result<(), String> {
    let path = golden_file("crlf-changed.txt", "## scene\r\n0: abc\r\n")?;
    let error = assert_golden(&path, "## scene\n0: xyz\n")
        .err()
        .unwrap_or_default();
    assert!(error.contains("line 2"), "{error}");
    assert!(
        error.contains("\"0: abc\"") && error.contains("\"0: xyz\""),
        "{error}"
    );
    Ok(())
}

#[test]
fn a_golden_fails_when_only_the_final_newline_differs() -> Result<(), String> {
    let path = golden_file("crlf-newline.txt", "## scene\r\n0: abc\r\n")?;
    let error = assert_golden(&path, "## scene\n0: abc")
        .err()
        .unwrap_or_default();
    assert!(error.contains("final newline"), "{error}");
    Ok(())
}
