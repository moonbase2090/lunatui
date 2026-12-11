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
    assert_golden(&golden("classic"), &expected);
    let classic = load_bundled("classic")?.for_background(Some(true));
    assert_eq!(classic_scenes(&classic), expected, "classic preset");
    let v1 = theme_from_toml("variant = \"dark\"\n[tokens]\n")?;
    assert_eq!(classic_scenes(&v1), expected, "v1 file with no tokens");
    Ok(())
}
