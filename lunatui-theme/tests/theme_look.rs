// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use lunatui_core::Color;
use lunatui_theme::look::{
    BorderWeight, ButtonStyle, Caps, CardStyle, Contrast, Density, Easing, FieldStyle, FocusStyle,
    FocusVisible, Glyphs, Radius, ReducedMotion, SelectionStyle, Shadow, StatusStyle, SwitchStyle,
    TabsStyle,
};
use lunatui_theme::{
    Look, Theme, ThemeLoadError, Token, Variant, bundled_catalog, load_bundled, theme_from_json,
    theme_from_toml,
};

fn toml(table: &str, body: &str) -> Result<Theme, ThemeLoadError> {
    theme_from_toml(&format!("variant = \"dark\"\n[{table}]\n{body}\n"))
}

/// The error message of a load that must fail; empty when it loaded, so the
/// caller's `contains` assertion fails.
fn refused(result: Result<Theme, ThemeLoadError>) -> String {
    result
        .err()
        .map(|error| error.to_string())
        .unwrap_or_default()
}

fn json(table: &str, key: &str, value: &str) -> Result<Theme, ThemeLoadError> {
    theme_from_json(&format!(
        r#"{{"variant": "dark", "tokens": {{}}, "{table}": {{"{key}": {value}}}}}"#
    ))
}

/// Loads `table.key = "name"` from TOML and JSON for every value of a keyword and
/// checks that each reads back as that value.
fn round_trip<T: Copy + PartialEq + std::fmt::Debug>(
    table: &str,
    key: &str,
    all: &[T],
    name: fn(T) -> &'static str,
    read: fn(&Look) -> Option<T>,
) -> Result<(), ThemeLoadError> {
    assert!(all.len() >= 2, "{table}.{key} should offer a choice");
    for &value in all {
        let text = name(value);
        let from_toml = toml(table, &format!("{key} = \"{text}\""))?;
        assert_eq!(
            read(from_toml.look()),
            Some(value),
            "toml {table}.{key} = {text}"
        );
        let from_json = json(table, key, &format!("\"{text}\""))?;
        assert_eq!(
            read(from_json.look()),
            Some(value),
            "json {table}.{key} = {text}"
        );
        assert!(!from_toml.look().is_classic());
    }
    let error = refused(toml(table, &format!("{key} = \"nope\"")));
    let message = error;
    assert!(
        message.contains(&format!("{table}.{key}")) && message.contains(name(all[0])),
        "error names the key and the choices: {message}"
    );
    Ok(())
}

#[test]
fn every_shape_value_round_trips() -> Result<(), ThemeLoadError> {
    round_trip("shape", "radius", Radius::ALL, Radius::name, |l| {
        l.shape().radius()
    })?;
    round_trip(
        "shape",
        "border",
        BorderWeight::ALL,
        BorderWeight::name,
        |l| l.shape().border(),
    )?;
    round_trip("shape", "card", CardStyle::ALL, CardStyle::name, |l| {
        l.shape().card()
    })?;
    round_trip("shape", "field", FieldStyle::ALL, FieldStyle::name, |l| {
        l.shape().field()
    })?;
    round_trip("shape", "caps", Caps::ALL, Caps::name, |l| l.shape().caps())?;
    round_trip("shape", "glyphs", Glyphs::ALL, Glyphs::name, |l| {
        l.shape().glyphs()
    })
}

#[test]
fn every_focus_value_round_trips() -> Result<(), ThemeLoadError> {
    round_trip("focus", "style", FocusStyle::ALL, FocusStyle::name, |l| {
        l.focus().style()
    })?;
    round_trip(
        "focus",
        "visible",
        FocusVisible::ALL,
        FocusVisible::name,
        |l| l.focus().visible(),
    )?;
    let theme = toml("focus", "color = \"accent\"\nglow = 35\nmarker = \"▌\"")?;
    assert_eq!(theme.look().focus().color(), Some(Token::Accent));
    assert_eq!(theme.look().focus().token(), Token::Accent);
    assert_eq!(theme.look().focus().glow(), 35);
    assert_eq!(theme.look().focus().marker(), Some('▌'));
    let unset = toml("focus", "style = \"glow\"")?;
    assert_eq!(unset.look().focus().token(), Token::FocusRing);
    assert_eq!(
        unset.look().focus().glow(),
        lunatui_theme::look::DEFAULT_GLOW
    );
    Ok(())
}

#[test]
fn every_density_value_round_trips_and_sets_spacing() -> Result<(), ThemeLoadError> {
    round_trip("density", "scale", Density::ALL, Density::name, |l| {
        l.density().scale()
    })?;
    let expect = [
        (Density::Compact, (0, 0, 0)),
        (Density::Comfortable, (1, 0, 1)),
        (Density::Spacious, (2, 1, 2)),
    ];
    for (scale, (x, y, gap)) in expect {
        let theme = toml("density", &format!("scale = \"{}\"", scale.name()))?;
        let spacing = theme.look().density();
        assert_eq!(
            (spacing.pad_x(), spacing.pad_y(), spacing.gap()),
            (Some(x), Some(y), Some(gap)),
            "{scale:?}"
        );
    }
    let theme = toml(
        "density",
        "scale = \"spacious\"\npad_x = 3\npad_y = 0\ngap = 4",
    )?;
    let spacing = theme.look().density();
    assert_eq!(
        (spacing.pad_x(), spacing.pad_y(), spacing.gap()),
        (Some(3), Some(0), Some(4)),
        "explicit values win over the scale"
    );
    let classic = Look::CLASSIC;
    assert_eq!(
        (
            classic.density().pad_x(),
            classic.density().pad_y(),
            classic.density().gap()
        ),
        (None, None, None)
    );
    Ok(())
}

#[test]
fn every_elevation_value_round_trips() -> Result<(), ThemeLoadError> {
    round_trip("elevation", "shadow", Shadow::ALL, Shadow::name, |l| {
        l.elevation().shadow()
    })?;
    let theme = toml("elevation", "tone = \"surface.1\"")?;
    assert_eq!(theme.look().elevation().tone(), Some(Token::Surface1));
    Ok(())
}

#[test]
fn every_controls_value_round_trips() -> Result<(), ThemeLoadError> {
    round_trip(
        "controls",
        "button",
        ButtonStyle::ALL,
        ButtonStyle::name,
        |l| l.controls().button(),
    )?;
    round_trip(
        "controls",
        "switch",
        SwitchStyle::ALL,
        SwitchStyle::name,
        |l| l.controls().switch(),
    )?;
    round_trip("controls", "tabs", TabsStyle::ALL, TabsStyle::name, |l| {
        l.controls().tabs()
    })?;
    round_trip(
        "controls",
        "selection",
        SelectionStyle::ALL,
        SelectionStyle::name,
        |l| l.controls().selection(),
    )?;
    round_trip(
        "controls",
        "status",
        StatusStyle::ALL,
        StatusStyle::name,
        |l| l.controls().status(),
    )
}

#[test]
fn every_motion_value_round_trips() -> Result<(), ThemeLoadError> {
    round_trip("motion", "easing", Easing::ALL, Easing::name, |l| {
        l.motion().easing()
    })?;
    round_trip(
        "motion",
        "reduced",
        ReducedMotion::ALL,
        ReducedMotion::name,
        |l| l.motion().reduced(),
    )?;
    let theme = toml("motion", "fast = 60\nbase = 120\nslow = 200")?;
    let motion = theme.look().motion();
    assert_eq!(
        (motion.fast_ms(), motion.base_ms(), motion.slow_ms()),
        (60, 120, 200)
    );
    let classic = Look::CLASSIC;
    assert_eq!(
        (
            classic.motion().fast_ms(),
            classic.motion().base_ms(),
            classic.motion().slow_ms()
        ),
        (80, 160, 240)
    );
    Ok(())
}

#[test]
fn reduced_motion_overrides_the_environment_only_when_on_or_off() -> Result<(), ThemeLoadError> {
    for (value, env, expected) in [
        ("on", false, true),
        ("off", true, false),
        ("auto", true, true),
        ("auto", false, false),
    ] {
        let theme = toml("motion", &format!("reduced = \"{value}\""))?;
        assert_eq!(
            theme.look().motion().is_reduced(env),
            expected,
            "{value} env={env}"
        );
    }
    assert!(Look::CLASSIC.motion().is_reduced(true));
    assert!(!Look::CLASSIC.motion().is_reduced(false));
    Ok(())
}

#[test]
fn contrast_round_trips_and_strengthens_only_unset_marks() -> Result<(), ThemeLoadError> {
    for contrast in Contrast::ALL {
        let theme = theme_from_toml(&format!(
            "variant = \"dark\"\ncontrast = \"{}\"\n",
            contrast.name()
        ))?;
        assert_eq!(theme.look().contrast(), *contrast);
    }
    let high = theme_from_toml("variant = \"dark\"\ncontrast = \"high\"\n")?;
    assert_eq!(high.look().focus_style(), Some(FocusStyle::Thick));
    assert_eq!(high.look().focus_visible(), Some(FocusVisible::Always));
    assert_eq!(high.look().selection(), Some(SelectionStyle::Reverse));
    let explicit = theme_from_toml(
        "variant = \"dark\"\ncontrast = \"high\"\n[focus]\nstyle = \"bar\"\nvisible = \"keyboard\"\n[controls]\nselection = \"fill\"\n",
    )?;
    assert_eq!(explicit.look().focus_style(), Some(FocusStyle::Bar));
    assert_eq!(
        explicit.look().focus_visible(),
        Some(FocusVisible::Keyboard)
    );
    assert_eq!(explicit.look().selection(), Some(SelectionStyle::Fill));
    assert_eq!(Look::CLASSIC.focus_style(), None);
    assert!(theme_from_toml("variant = \"dark\"\ncontrast = \"loud\"\n").is_err());
    Ok(())
}

#[test]
fn unknown_keys_in_each_table_are_refused() {
    for table in [
        "shape",
        "focus",
        "density",
        "elevation",
        "controls",
        "motion",
    ] {
        let error = refused(toml(table, "bogus = \"x\""));
        assert!(error.contains("bogus"), "{table}: {error}");
        let error = refused(json(table, "bogus", "1"));
        assert!(error.contains("bogus"), "{table}: {error}");
    }
}

#[test]
fn unknown_tables_are_refused_but_plain_top_level_keys_still_load() -> Result<(), ThemeLoadError> {
    let error = refused(theme_from_toml(
        "variant = \"dark\"\n[shap]\nradius = \"square\"\n",
    ));
    assert!(error.contains("unknown table: shap"), "{error}");
    let error = refused(theme_from_json(
        r#"{"variant": "dark", "tokens": {}, "focs": {}}"#,
    ));
    assert!(error.contains("unknown table: focs"), "{error}");
    let theme = theme_from_toml("variant = \"dark\"\nname = \"Mine\"\n[tokens]\n")?;
    assert!(theme.look().is_classic());
    Ok(())
}

#[test]
fn values_out_of_range_are_refused() {
    for (table, body, needle) in [
        (
            "density",
            "pad_x = 9",
            "density.pad_x: 9 is over the limit of 8",
        ),
        ("density", "gap = 100", "density.gap"),
        ("focus", "glow = 101", "focus.glow"),
        ("motion", "slow = 1001", "motion.slow"),
        ("focus", "marker = \"ab\"", "focus.marker"),
        ("focus", "marker = \"中\"", "focus.marker"),
        ("focus", "marker = \"\"", "focus.marker"),
        (
            "focus",
            "color = \"nope\"",
            "focus.color: unknown token name: nope",
        ),
        ("elevation", "tone = \"#000000\"", "elevation.tone"),
        ("density", "pad_x = -1", "pad_x"),
    ] {
        let error = refused(toml(table, body));
        assert!(error.contains(needle), "{body}: {error}");
    }
}

#[test]
fn limits_are_inclusive() -> Result<(), ThemeLoadError> {
    let theme = toml("density", "pad_x = 8\npad_y = 8\ngap = 8")?;
    assert_eq!(theme.look().density().pad_x(), Some(8));
    let theme = toml("focus", "glow = 100")?;
    assert_eq!(theme.look().focus().glow(), 100);
    let theme = toml("motion", "fast = 1000")?;
    assert_eq!(theme.look().motion().fast_ms(), 1000);
    Ok(())
}

#[test]
fn ascii_glyphs_replace_unicode_caps_and_markers() -> Result<(), ThemeLoadError> {
    let theme = toml("shape", "caps = \"round\"\nglyphs = \"ascii\"")?;
    assert_eq!(theme.look().shape().caps(), Some(Caps::Ascii));
    let theme = toml("shape", "caps = \"half\"\nglyphs = \"ascii\"")?;
    assert_eq!(theme.look().shape().caps(), Some(Caps::Ascii));
    let theme = toml("shape", "caps = \"square\"\nglyphs = \"ascii\"")?;
    assert_eq!(theme.look().shape().caps(), Some(Caps::Square));
    let theme = toml("focus", "marker = \"▌\"")?;
    assert_eq!(theme.look().marker(), Some('▌'));
    let ascii = theme.look().with_glyphs(Glyphs::Ascii);
    assert_eq!(ascii.marker(), Some('>'));
    let theme = toml("focus", "marker = \"*\"")?;
    assert_eq!(theme.look().with_glyphs(Glyphs::Ascii).marker(), Some('*'));
    assert_eq!(Glyphs::for_term(Some("linux")), Glyphs::Ascii);
    assert_eq!(Glyphs::for_term(Some("dumb")), Glyphs::Ascii);
    assert_eq!(Glyphs::for_term(Some("xterm-256color")), Glyphs::Unicode);
    assert_eq!(Glyphs::for_term(None), Glyphs::Unicode);
    Ok(())
}

#[test]
fn auto_variant_follows_the_background_and_keeps_tokens_and_look() -> Result<(), ThemeLoadError> {
    let theme = theme_from_toml(
        "variant = \"auto\"\n[tokens]\n\"accent\" = \"#112233\"\n[shape]\nradius = \"rounded\"\n",
    )?;
    assert!(theme.is_auto());
    assert_eq!(theme.variant(), Variant::Dark);
    let light = theme.for_background(Some(false));
    assert_eq!(light.variant(), Variant::Light);
    assert_eq!(light.resolve(Token::Accent), Color::Rgb(0x11, 0x22, 0x33));
    assert_eq!(
        light.resolve(Token::Surface0),
        Theme::builtin(Variant::Light).resolve(Token::Surface0)
    );
    assert_eq!(light.look().shape().radius(), Some(Radius::Rounded));
    let dark = light.for_background(Some(true));
    assert_eq!(dark.variant(), Variant::Dark);
    assert_eq!(
        dark.resolve(Token::Surface0),
        Theme::builtin(Variant::Dark).resolve(Token::Surface0)
    );
    let fixed = Theme::builtin(Variant::Light);
    assert_eq!(fixed.for_background(Some(true)), fixed);
    Ok(())
}

#[test]
fn every_bundled_v1_theme_resolves_to_the_classic_look() -> Result<(), ThemeLoadError> {
    for entry in bundled_catalog() {
        let theme = load_bundled(entry.id)?;
        assert!(theme.look().is_classic(), "{}", entry.id);
    }
    assert!(Theme::builtin(Variant::Dark).look().is_classic());
    Ok(())
}

#[test]
fn classic_preset_is_the_builtin_palette_for_each_background() -> Result<(), ThemeLoadError> {
    let classic = load_bundled("classic")?;
    assert!(classic.is_auto());
    for (dark, variant) in [(Some(true), Variant::Dark), (Some(false), Variant::Light)] {
        let theme = classic.for_background(dark);
        assert_eq!(theme.variant(), variant);
        assert_eq!(theme.palette(), Theme::builtin(variant).palette());
        assert!(theme.look().is_classic());
    }
    Ok(())
}
