// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::fmt::Write as _;

use lunatui_core::{ClusterTable, Color, Grid, Rect};
use lunatui_theme::{Profile, Theme, Token, Variant};

use crate::styled_runs;

/// Color depths a theme look is checked in: name and profile.
pub const LOOK_PROFILES: [(&str, Profile); 3] = [
    ("truecolor", Profile::TrueColor),
    ("256", Profile::Ansi256),
    ("16", Profile::Ansi16),
];

/// `theme` with every token replaced by its color prepared for `profile`, so a
/// widget drawn with it shows what that terminal would get.
#[must_use]
pub fn prepared_theme(theme: &Theme, profile: Profile) -> Theme {
    let palette = theme.prepare(profile);
    let mut prepared = theme.clone();
    for token in Token::all() {
        prepared.set_token(token, palette.resolve(token));
    }
    prepared
}

/// Which built-in palette this build has: `graphite` when the `graphite-tokens`
/// feature replaced the classic colors, else `base`. Golden files are kept per palette.
#[must_use]
pub fn palette_fingerprint() -> &'static str {
    if Theme::builtin(Variant::Dark).resolve(Token::Surface0) == Color::Rgb(0x1e, 0x1e, 0x2e) {
        "base"
    } else {
        "graphite"
    }
}

/// Draws `draw` into a `width` × `height` grid once per [`LOOK_PROFILES`] entry
/// and returns the [`styled_runs`] of each, under `## <scene> <profile>` headers.
pub fn look_sections(
    scene: &str,
    theme: &Theme,
    width: u16,
    height: u16,
    draw: impl Fn(Rect, &mut Grid, &mut ClusterTable, &Theme),
) -> String {
    let mut out = String::new();
    for (name, profile) in LOOK_PROFILES {
        let prepared = prepared_theme(theme, profile);
        let mut grid = Grid::new(width, height);
        let mut clusters = ClusterTable::new();
        draw(
            Rect::new(0, 0, width, height),
            &mut grid,
            &mut clusters,
            &prepared,
        );
        let _ = writeln!(out, "## {scene} {name}");
        out.push_str(&styled_runs(&grid, &clusters));
    }
    out
}
