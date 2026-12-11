// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! Field and Form under theme looks, as golden files in three color depths.
//!
//! `classic.<palette>.txt` was written from Field and Form as they were before theme
//! files had a look. Rerun with `LUNATUI_BLESS=1` and review the diff to change a golden file.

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
    assert_golden(&golden("classic"), &expected);
    let classic = load_bundled("classic")?.for_background(Some(true));
    assert_eq!(classic_scenes(&classic), expected, "classic preset");
    let v1 = theme_from_toml("variant = \"dark\"\n[tokens]\n")?;
    assert_eq!(classic_scenes(&v1), expected, "v1 file with no tokens");
    Ok(())
}
