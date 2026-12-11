// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::collections::BTreeMap;

use lunatui_core::Color;
use serde::Deserialize;

use crate::look::{
    BorderWeight, ButtonStyle, Caps, CardStyle, Contrast, Controls, Density, Easing, Elevation,
    FieldStyle, Focus, FocusStyle, FocusVisible, Glyphs, Look, MAX_MOTION_MS, MAX_SPACING, Motion,
    Radius, ReducedMotion, SelectionStyle, Shadow, Shape, Spacing, StatusStyle, SwitchStyle,
    TabsStyle,
};
use crate::theme::{Theme, Variant};
use crate::token::Token;

/// Error loading a theme file.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ThemeLoadError {
    message: String,
}

impl ThemeLoadError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl std::fmt::Display for ThemeLoadError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.message)
    }
}

impl std::error::Error for ThemeLoadError {}

#[derive(Debug, Deserialize)]
struct ThemeFile {
    variant: String,
    #[serde(default)]
    tokens: BTreeMap<String, String>,
    contrast: Option<String>,
    shape: Option<ShapeFile>,
    focus: Option<FocusFile>,
    density: Option<DensityFile>,
    elevation: Option<ElevationFile>,
    controls: Option<ControlsFile>,
    motion: Option<MotionFile>,
    #[serde(flatten)]
    other: BTreeMap<String, Extra>,
}

/// A top-level key the format does not define. Plain values are ignored, as they
/// always were; a table is refused, because it is most likely a misspelled section.
#[derive(Debug)]
enum Extra {
    Table,
    Value,
}

impl<'de> Deserialize<'de> for Extra {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;
        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = Extra;
            fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                formatter.write_str("any value")
            }
            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<Extra, A::Error> {
                while map
                    .next_entry::<serde::de::IgnoredAny, serde::de::IgnoredAny>()?
                    .is_some()
                {}
                Ok(Extra::Table)
            }
            fn visit_seq<A: serde::de::SeqAccess<'de>>(
                self,
                mut seq: A,
            ) -> Result<Extra, A::Error> {
                while seq.next_element::<serde::de::IgnoredAny>()?.is_some() {}
                Ok(Extra::Value)
            }
            fn visit_bool<E>(self, _: bool) -> Result<Extra, E> {
                Ok(Extra::Value)
            }
            fn visit_i64<E>(self, _: i64) -> Result<Extra, E> {
                Ok(Extra::Value)
            }
            fn visit_u64<E>(self, _: u64) -> Result<Extra, E> {
                Ok(Extra::Value)
            }
            fn visit_f64<E>(self, _: f64) -> Result<Extra, E> {
                Ok(Extra::Value)
            }
            fn visit_str<E>(self, _: &str) -> Result<Extra, E> {
                Ok(Extra::Value)
            }
            fn visit_unit<E>(self) -> Result<Extra, E> {
                Ok(Extra::Value)
            }
        }
        deserializer.deserialize_any(Visitor)
    }
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ShapeFile {
    radius: Option<String>,
    border: Option<String>,
    card: Option<String>,
    field: Option<String>,
    caps: Option<String>,
    glyphs: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct FocusFile {
    style: Option<String>,
    color: Option<String>,
    glow: Option<u16>,
    visible: Option<String>,
    marker: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct DensityFile {
    scale: Option<String>,
    pad_x: Option<u16>,
    pad_y: Option<u16>,
    gap: Option<u16>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ElevationFile {
    shadow: Option<String>,
    tone: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ControlsFile {
    button: Option<String>,
    switch: Option<String>,
    tabs: Option<String>,
    selection: Option<String>,
    status: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct MotionFile {
    fast: Option<u16>,
    base: Option<u16>,
    slow: Option<u16>,
    easing: Option<String>,
    reduced: Option<String>,
}

/// Loads a theme from JSON.
///
/// # Errors
///
/// Returns [`ThemeLoadError`] when the JSON or token entries are invalid.
pub fn theme_from_json(source: &str) -> Result<Theme, ThemeLoadError> {
    let file: ThemeFile = serde_json::from_str(source)
        .map_err(|error| ThemeLoadError::new(format!("json: {error}")))?;
    build_theme(&file, false)
}

/// Loads a theme from TOML.
///
/// # Errors
///
/// Returns [`ThemeLoadError`] when the TOML or token entries are invalid.
pub fn theme_from_toml(source: &str) -> Result<Theme, ThemeLoadError> {
    let file: ThemeFile =
        toml::from_str(source).map_err(|error| ThemeLoadError::new(format!("toml: {error}")))?;
    build_theme(&file, false)
}

/// Loads a theme from TOML and requires the eight base file tokens to be present.
///
/// # Errors
///
/// Returns [`ThemeLoadError`] when the TOML is invalid or any token is missing.
pub fn theme_from_toml_strict(source: &str) -> Result<Theme, ThemeLoadError> {
    let file: ThemeFile =
        toml::from_str(source).map_err(|error| ThemeLoadError::new(format!("toml: {error}")))?;
    build_theme(&file, true)
}

/// Loads a theme from JSON and requires the eight base file tokens to be present.
///
/// # Errors
///
/// Returns [`ThemeLoadError`] when the JSON is invalid or any token is missing.
pub fn theme_from_json_strict(source: &str) -> Result<Theme, ThemeLoadError> {
    let file: ThemeFile = serde_json::from_str(source)
        .map_err(|error| ThemeLoadError::new(format!("json: {error}")))?;
    build_theme(&file, true)
}

fn build_theme(file: &ThemeFile, require_all_tokens: bool) -> Result<Theme, ThemeLoadError> {
    let variant = parse_variant(&file.variant)?;
    if let Some((name, _)) = file
        .other
        .iter()
        .find(|(_, value)| matches!(value, Extra::Table))
    {
        return Err(ThemeLoadError::new(format!(
            "unknown table: {name} (expected one of: tokens shape focus density elevation controls motion)"
        )));
    }
    if require_all_tokens {
        for token in Token::file_required() {
            let name = token.name();
            if !file.tokens.contains_key(name) {
                return Err(ThemeLoadError::new(format!("missing token: {name}")));
            }
        }
    }
    let mut overrides = Vec::with_capacity(file.tokens.len());
    for (name, hex) in &file.tokens {
        let token = Token::from_name(name)
            .ok_or_else(|| ThemeLoadError::new(format!("unknown token name: {name}")))?;
        overrides.push((token, parse_hex_color(hex)?));
    }
    let look = Look {
        shape: file
            .shape
            .as_ref()
            .map(shape)
            .transpose()?
            .unwrap_or_default(),
        focus: file
            .focus
            .as_ref()
            .map(focus)
            .transpose()?
            .unwrap_or_default(),
        density: file
            .density
            .as_ref()
            .map(density)
            .transpose()?
            .unwrap_or_default(),
        elevation: file
            .elevation
            .as_ref()
            .map(elevation)
            .transpose()?
            .unwrap_or_default(),
        controls: file
            .controls
            .as_ref()
            .map(controls)
            .transpose()?
            .unwrap_or_default(),
        motion: file
            .motion
            .as_ref()
            .map(motion)
            .transpose()?
            .unwrap_or_default(),
        contrast: keyword(
            file.contrast.as_deref(),
            "contrast",
            Contrast::from_name,
            Contrast::choices,
        )?,
    };
    let mut theme = match variant {
        FileVariant::Fixed(variant) => Theme::with_overrides(variant, &overrides),
        FileVariant::Auto => Theme::auto(overrides),
    };
    theme.set_look(look);
    Ok(theme)
}

enum FileVariant {
    Fixed(Variant),
    Auto,
}

fn parse_variant(text: &str) -> Result<FileVariant, ThemeLoadError> {
    match text {
        "light" => Ok(FileVariant::Fixed(Variant::Light)),
        "dark" => Ok(FileVariant::Fixed(Variant::Dark)),
        "auto" => Ok(FileVariant::Auto),
        other => Err(ThemeLoadError::new(format!(
            "unknown variant: {other} (expected one of: light dark auto)"
        ))),
    }
}

fn keyword<T>(
    text: Option<&str>,
    key: &str,
    parse: fn(&str) -> Option<T>,
    choices: fn() -> &'static str,
) -> Result<Option<T>, ThemeLoadError> {
    text.map(|text| {
        parse(text).ok_or_else(|| {
            ThemeLoadError::new(format!(
                "unknown {key}: {text} (expected one of: {})",
                choices().trim_end()
            ))
        })
    })
    .transpose()
}

fn token_ref(text: Option<&str>, key: &str) -> Result<Option<Token>, ThemeLoadError> {
    text.map(|name| {
        Token::from_name(name)
            .ok_or_else(|| ThemeLoadError::new(format!("{key}: unknown token name: {name}")))
    })
    .transpose()
}

fn bounded(value: Option<u16>, key: &str, max: u16) -> Result<Option<u16>, ThemeLoadError> {
    match value {
        Some(value) if value > max => Err(ThemeLoadError::new(format!(
            "{key}: {value} is over the limit of {max}"
        ))),
        value => Ok(value),
    }
}

fn shape(file: &ShapeFile) -> Result<Shape, ThemeLoadError> {
    Ok(Shape {
        radius: keyword(
            file.radius.as_deref(),
            "shape.radius",
            Radius::from_name,
            Radius::choices,
        )?,
        border: keyword(
            file.border.as_deref(),
            "shape.border",
            BorderWeight::from_name,
            BorderWeight::choices,
        )?,
        card: keyword(
            file.card.as_deref(),
            "shape.card",
            CardStyle::from_name,
            CardStyle::choices,
        )?,
        field: keyword(
            file.field.as_deref(),
            "shape.field",
            FieldStyle::from_name,
            FieldStyle::choices,
        )?,
        caps: keyword(
            file.caps.as_deref(),
            "shape.caps",
            Caps::from_name,
            Caps::choices,
        )?,
        glyphs: keyword(
            file.glyphs.as_deref(),
            "shape.glyphs",
            Glyphs::from_name,
            Glyphs::choices,
        )?,
    })
}

fn focus(file: &FocusFile) -> Result<Focus, ThemeLoadError> {
    let marker = match file.marker.as_deref() {
        None => None,
        Some(text) => {
            let mut chars = text.chars();
            match (chars.next(), chars.next()) {
                (Some(marker), None) if lunatui_core::width(text) == 1 => Some(marker),
                _ => {
                    return Err(ThemeLoadError::new(format!(
                        "focus.marker: expected one single-width character, got {text:?}"
                    )));
                }
            }
        }
    };
    Ok(Focus {
        style: keyword(
            file.style.as_deref(),
            "focus.style",
            FocusStyle::from_name,
            FocusStyle::choices,
        )?,
        color: token_ref(file.color.as_deref(), "focus.color")?,
        glow: bounded(file.glow, "focus.glow", 100)?.map(|glow| u8::try_from(glow).unwrap_or(100)),
        visible: keyword(
            file.visible.as_deref(),
            "focus.visible",
            FocusVisible::from_name,
            FocusVisible::choices,
        )?,
        marker,
    })
}

fn density(file: &DensityFile) -> Result<Spacing, ThemeLoadError> {
    Ok(Spacing {
        scale: keyword(
            file.scale.as_deref(),
            "density.scale",
            Density::from_name,
            Density::choices,
        )?,
        pad_x: bounded(file.pad_x, "density.pad_x", MAX_SPACING)?,
        pad_y: bounded(file.pad_y, "density.pad_y", MAX_SPACING)?,
        gap: bounded(file.gap, "density.gap", MAX_SPACING)?,
    })
}

fn elevation(file: &ElevationFile) -> Result<Elevation, ThemeLoadError> {
    Ok(Elevation {
        shadow: keyword(
            file.shadow.as_deref(),
            "elevation.shadow",
            Shadow::from_name,
            Shadow::choices,
        )?,
        tone: token_ref(file.tone.as_deref(), "elevation.tone")?,
    })
}

fn controls(file: &ControlsFile) -> Result<Controls, ThemeLoadError> {
    Ok(Controls {
        button: keyword(
            file.button.as_deref(),
            "controls.button",
            ButtonStyle::from_name,
            ButtonStyle::choices,
        )?,
        switch: keyword(
            file.switch.as_deref(),
            "controls.switch",
            SwitchStyle::from_name,
            SwitchStyle::choices,
        )?,
        tabs: keyword(
            file.tabs.as_deref(),
            "controls.tabs",
            TabsStyle::from_name,
            TabsStyle::choices,
        )?,
        selection: keyword(
            file.selection.as_deref(),
            "controls.selection",
            SelectionStyle::from_name,
            SelectionStyle::choices,
        )?,
        status: keyword(
            file.status.as_deref(),
            "controls.status",
            StatusStyle::from_name,
            StatusStyle::choices,
        )?,
    })
}

fn motion(file: &MotionFile) -> Result<Motion, ThemeLoadError> {
    Ok(Motion {
        fast: bounded(file.fast, "motion.fast", MAX_MOTION_MS)?,
        base: bounded(file.base, "motion.base", MAX_MOTION_MS)?,
        slow: bounded(file.slow, "motion.slow", MAX_MOTION_MS)?,
        easing: keyword(
            file.easing.as_deref(),
            "motion.easing",
            Easing::from_name,
            Easing::choices,
        )?,
        reduced: keyword(
            file.reduced.as_deref(),
            "motion.reduced",
            ReducedMotion::from_name,
            ReducedMotion::choices,
        )?,
    })
}

fn parse_hex_color(text: &str) -> Result<Color, ThemeLoadError> {
    let hex = text.strip_prefix('#').unwrap_or(text);
    if hex.len() != 6 {
        return Err(ThemeLoadError::new(format!("expected #RRGGBB, got {text}")));
    }
    let red = parse_hex_byte(
        hex.get(0..2)
            .ok_or_else(|| ThemeLoadError::new("short hex"))?,
    )?;
    let green = parse_hex_byte(
        hex.get(2..4)
            .ok_or_else(|| ThemeLoadError::new("short hex"))?,
    )?;
    let blue = parse_hex_byte(
        hex.get(4..6)
            .ok_or_else(|| ThemeLoadError::new("short hex"))?,
    )?;
    Ok(Color::Rgb(red, green, blue))
}

fn parse_hex_byte(pair: &str) -> Result<u8, ThemeLoadError> {
    u8::from_str_radix(pair, 16)
        .map_err(|error| ThemeLoadError::new(format!("hex byte {pair}: {error}")))
}
