// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use std::path::PathBuf;

use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_field::{Field, Form};
use lunatui_test::{assert_golden, look_sections, palette_fingerprint};
use lunatui_theme::{Theme, Token, Variant, load_bundled, theme_from_toml};
use lunatui_ui_tokens::Role;
use lunatui_widgets::{Paragraph, RenderCx, Widget};

fn golden(name: &str) -> PathBuf {
    let roles = if Role::Muted.token() == Token::TextPrimary {
        "base"
    } else {
        "graphite"
    };
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/theme_look")
        .join(format!("{name}.{}-{roles}.txt", palette_fingerprint()))
}

fn field_scene(area: Rect, grid: &mut Grid, clusters: &mut ClusterTable, theme: &Theme) {
    let mut cx = RenderCx::new(grid, clusters, theme);
    let input = Paragraph::new("ada@example.com");
    let top = Rect::new(area.x, area.y, area.width, 3);
    Field::new("Email")
        .help("We never share it")
        .body(&input)
        .focused(true)
        .render(top, &mut cx);
    let bottom = Rect::new(area.x, area.y + 4, area.width, 3);
    Field::new("Name")
        .required()
        .error("Required")
        .body(&Paragraph::new(""))
        .render(bottom, &mut cx);
}

fn form_scene(area: Rect, grid: &mut Grid, clusters: &mut ClusterTable, theme: &Theme) {
    let mut cx = RenderCx::new(grid, clusters, theme);
    let name = Paragraph::new("Ada");
    let email = Paragraph::new("ada@example.com");
    let role = Paragraph::new("Admin");
    Form::new([
        Field::new("Name").body(&name),
        Field::new("Email").body(&email),
        Field::new("Role").body(&role),
    ])
    .focus(Some(1))
    .render(area, &mut cx);
}

fn classic_scenes(theme: &Theme) -> String {
    let mut out = look_sections("field", theme, 20, 7, field_scene);
    out.push_str(&look_sections("form", theme, 26, 10, form_scene));
    out
}

#[test]
fn themes_without_look_tables_draw_as_before() -> Result<(), lunatui_theme::ThemeLoadError> {
    let builtin = Theme::builtin(Variant::Dark);
    let expected = classic_scenes(&builtin);
    assert_eq!(assert_golden(&golden("classic"), &expected), Ok(()));
    let classic = load_bundled("classic")?.for_background(Some(true));
    assert_eq!(classic_scenes(&classic), expected, "classic preset");
    let v1 = theme_from_toml("variant = \"dark\"\n[tokens]\n")?;
    assert_eq!(classic_scenes(&v1), expected, "v1 file with no tokens");
    Ok(())
}

fn themed(tables: &str) -> Theme {
    let parsed = theme_from_toml(&format!("variant = \"dark\"\n{tables}\n"));
    assert!(parsed.is_ok(), "test theme parses: {parsed:?}");
    parsed.unwrap_or_else(|_| Theme::builtin(Variant::Dark))
}

fn rows_of(
    theme: &Theme,
    width: u16,
    height: u16,
    draw: fn(Rect, &mut Grid, &mut ClusterTable, &Theme),
) -> Vec<String> {
    let mut grid = Grid::new(width, height);
    let mut clusters = ClusterTable::new();
    draw(
        Rect::new(0, 0, width, height),
        &mut grid,
        &mut clusters,
        theme,
    );
    (0..height)
        .map(|y| grid.row_display(y, &clusters))
        .collect()
}

#[test]
fn every_field_style_and_field_focus_style_matches_its_golden() {
    let mut out = String::new();
    for field in ["outlined", "filled", "underline"] {
        let theme = themed(&format!("[shape]\nfield = \"{field}\""));
        out.push_str(&look_sections(
            &format!("form field={field}"),
            &theme,
            26,
            10,
            form_scene,
        ));
        out.push_str(&look_sections(
            &format!("field field={field}"),
            &theme,
            20,
            7,
            field_scene,
        ));
    }
    for style in ["outline", "thick", "glow", "underline", "bracket", "bar"] {
        let theme = themed(&format!("[focus]\nstyle = \"{style}\"\ncolor = \"accent\""));
        out.push_str(&look_sections(
            &format!("field focus={style}"),
            &theme,
            20,
            7,
            field_scene,
        ));
    }
    assert_eq!(assert_golden(&golden("field"), &out), Ok(()));
}

#[test]
fn field_styles_mark_the_input_row() {
    let input_row = |tables: &str| {
        let snap = look_sections("f", &themed(tables), 20, 7, field_scene);
        let truecolor = snap.split("## f 256").next().unwrap_or_default().to_owned();
        truecolor
            .lines()
            .filter(|line| line.starts_with("1:"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let classic = input_row("");
    let filled = input_row("[shape]\nfield = \"filled\"");
    let surface1 = format!(
        "{:?}",
        Theme::builtin(Variant::Dark).resolve(Token::Surface1)
    );
    assert!(
        filled.contains(&surface1),
        "filled input sits on surface.1: {filled}"
    );
    assert!(!classic.contains(&surface1), "{classic}");
    let underline = input_row("[shape]\nfield = \"underline\"");
    assert_ne!(
        underline, classic,
        "the underline style changes the input row"
    );
    assert_eq!(input_row("[shape]\nfield = \"outlined\""), classic);
    let form_input = |tables: &str| {
        let snap = look_sections("f", &themed(tables), 26, 10, form_scene);
        let truecolor = snap.split("## f 256").next().unwrap_or_default().to_owned();
        truecolor
            .lines()
            .filter(|line| line.starts_with("3:"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    assert!(
        form_input("[shape]\nfield = \"filled\"").contains(&surface1),
        "a form's inputs take the field style too"
    );
    assert!(!form_input("").contains(&surface1));
}

#[test]
fn every_density_changes_the_form_gap() {
    let mut out = String::new();
    for scale in ["compact", "comfortable", "spacious"] {
        let theme = themed(&format!("[density]\nscale = \"{scale}\""));
        out.push_str(&look_sections(
            &format!("form density={scale}"),
            &theme,
            26,
            10,
            form_scene,
        ));
    }
    assert_eq!(assert_golden(&golden("density"), &out), Ok(()));
    let label_rows = |tables: &str| {
        rows_of(&themed(tables), 26, 10, form_scene)
            .iter()
            .enumerate()
            .filter(|(_, row)| {
                ["Name", "Email", "Role"]
                    .iter()
                    .any(|label| row.contains(label))
            })
            .map(|(y, _)| y)
            .collect::<Vec<_>>()
    };
    assert_eq!(label_rows("[density]\nscale = \"compact\""), [0, 2, 4]);
    assert_eq!(label_rows("[density]\nscale = \"comfortable\""), [0, 3, 6]);
    assert_eq!(label_rows("[density]\nscale = \"spacious\""), [0, 4, 8]);
    assert_eq!(label_rows(""), [0, 3, 6], "classic gap is one row");
    let fields = || Form::new([Field::new("A"), Field::new("B")]).gap(3);
    let spacious = themed("[density]\nscale = \"compact\"");
    let area = Rect::new(0, 0, 10, 20);
    assert_eq!(
        fields().layout_for(area, &spacious)[1].row.y,
        5,
        "an explicit gap wins over the theme"
    );
}
