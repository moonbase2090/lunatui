// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! Button under theme looks, as golden files in three color depths.
//!
//! `classic.<palette>.txt` was written from Button as it was before theme files had
//! a look. Rerun with `LUNATUI_BLESS=1` and review the diff to change a golden file.

use std::path::PathBuf;

use lunatui_button::{Button, Variant as ButtonVariant, WidgetState};
use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_test::{assert_golden, look_sections, palette_fingerprint};
use lunatui_theme::{Theme, Token, Variant, load_bundled, theme_from_toml};
use lunatui_ui_tokens::Role;
use lunatui_widgets::{RenderCx, Widget};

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

const ROWS: [(ButtonVariant, WidgetState); 6] = [
    (ButtonVariant::Default, WidgetState::Normal),
    (ButtonVariant::Default, WidgetState::Focused),
    (ButtonVariant::Secondary, WidgetState::Normal),
    (ButtonVariant::Outline, WidgetState::Normal),
    (ButtonVariant::Outline, WidgetState::Focused),
    (ButtonVariant::Ghost, WidgetState::Normal),
];

fn button_scene(area: Rect, grid: &mut Grid, clusters: &mut ClusterTable, theme: &Theme) {
    let mut cx = RenderCx::new(grid, clusters, theme);
    for (row, (variant, state)) in (0_u16..).zip(ROWS) {
        Button::new("Save")
            .variant(variant)
            .state(state)
            .render(Rect::new(area.x, area.y + row, area.width, 1), &mut cx);
    }
}

fn classic_scenes(theme: &Theme) -> String {
    look_sections("button", theme, 10, 6, button_scene)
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

fn rows_of(theme: &Theme) -> Vec<String> {
    let mut grid = Grid::new(10, 6);
    let mut clusters = ClusterTable::new();
    button_scene(Rect::new(0, 0, 10, 6), &mut grid, &mut clusters, theme);
    (0..6).map(|y| grid.row_display(y, &clusters)).collect()
}

#[test]
fn every_button_style_caps_and_focus_style_matches_its_golden() {
    let mut out = String::new();
    for button in ["solid", "soft", "outline", "ghost"] {
        let theme = themed(&format!("[controls]\nbutton = \"{button}\""));
        out.push_str(&look_sections(
            &format!("button button={button}"),
            &theme,
            10,
            6,
            button_scene,
        ));
    }
    for caps in ["round", "half", "square", "ascii"] {
        let theme = themed(&format!("[shape]\ncaps = \"{caps}\""));
        out.push_str(&look_sections(
            &format!("button caps={caps}"),
            &theme,
            10,
            6,
            button_scene,
        ));
    }
    for style in ["outline", "thick", "glow", "underline", "bracket", "bar"] {
        let theme = themed(&format!("[focus]\nstyle = \"{style}\""));
        out.push_str(&look_sections(
            &format!("button focus={style}"),
            &theme,
            10,
            6,
            button_scene,
        ));
    }
    let ascii = themed("[shape]\ncaps = \"round\"\nglyphs = \"ascii\"\n[focus]\nstyle = \"bar\"");
    out.push_str(&look_sections(
        "button caps=round glyphs=ascii focus=bar",
        &ascii,
        10,
        6,
        button_scene,
    ));
    assert_eq!(assert_golden(&golden("button"), &out), Ok(()));
}

#[test]
fn caps_frame_filled_buttons_and_shape_outline_brackets() {
    // Rows: primary, primary focused, secondary, outline, outline focused, ghost.
    let half = rows_of(&themed("[shape]\ncaps = \"half\""));
    assert_eq!(half[0], "▐  Save  ▌");
    assert_eq!(half[3], "▕  Save  ▏");
    assert_eq!(half[5], "   Save   ", "ghost buttons have no caps");
    let round = rows_of(&themed("[shape]\ncaps = \"round\""));
    assert_eq!(round[0], "\u{e0b6}  Save  \u{e0b4}");
    let ascii = rows_of(&themed("[shape]\ncaps = \"round\"\nglyphs = \"ascii\""));
    assert_eq!(ascii[0], "(  Save  )");
    assert_eq!(ascii[3], "(  Save  )");
    let square = rows_of(&themed("[shape]\ncaps = \"square\""));
    assert_eq!(square[0], "   Save   ");
    assert_eq!(square[3], "[  Save  ]");
}

#[test]
fn focus_styles_replace_the_classic_focus_fill() {
    let bracket = rows_of(&themed("[focus]\nstyle = \"bracket\""));
    assert_eq!(bracket[1], "[  Save  ]");
    assert_eq!(
        bracket[0], "   Save   ",
        "only the focused button is marked"
    );
    let bar = rows_of(&themed("[focus]\nstyle = \"bar\""));
    assert_eq!(bar[1], "▌  Save   ");
    let outline = rows_of(&themed("[focus]\nstyle = \"outline\""));
    assert_eq!(outline[1], "[  Save  ]");
}
