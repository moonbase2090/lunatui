// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::Color;

use crate::look::Look;
#[cfg(feature = "color-profiles")]
use crate::profile::Profile;
use crate::token::Token;

/// Light or dark palette variant (OSC 11 probe selects the default).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Variant {
    /// Light background defaults.
    Light,
    /// Dark background defaults.
    Dark,
}

/// Resolved token colors for one variant, and the theme's [`Look`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Theme {
    variant: Variant,
    colors: [Color; Token::COUNT],
    look: Look,
    /// File token colors of a `variant = "auto"` theme, kept to rebuild it for the
    /// other background.
    auto: Option<Box<[(Token, Color)]>>,
}

/// Token colors resolved once for a terminal color profile.
#[cfg(feature = "color-profiles")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreparedPalette {
    colors: [Color; Token::COUNT],
    profile: Profile,
}

#[cfg(feature = "color-profiles")]
impl PreparedPalette {
    /// Resolve a semantic token with one array lookup.
    #[must_use]
    pub fn resolve(&self, token: Token) -> Color {
        self.colors[token.id() as usize]
    }

    /// Prepared colors in stable token-id order, for the terminal encoder.
    #[must_use]
    pub const fn colors(&self) -> &[Color; Token::COUNT] {
        &self.colors
    }

    /// The terminal profile used at preparation time.
    pub const fn profile(&self) -> Profile {
        self.profile
    }
}

impl Theme {
    /// Built-in palette for `variant`.
    #[must_use]
    pub fn builtin(variant: Variant) -> Self {
        #[cfg(feature = "graphite-tokens")]
        let colors = crate::graphite::colors(variant);
        #[cfg(all(feature = "graphite-extensions", not(feature = "graphite-tokens")))]
        let colors = {
            let mut colors = crate::graphite::colors(variant);
            colors[..8].copy_from_slice(&classic(variant));
            colors
        };
        #[cfg(not(feature = "graphite-extensions"))]
        let colors = classic(variant);
        Self {
            variant,
            colors,
            look: Look::CLASSIC,
            auto: None,
        }
    }

    /// A theme that follows the terminal background (`variant = "auto"`).
    ///
    /// It starts dark. [`Theme::for_background`] rebuilds it for a light or dark
    /// background, applying `overrides` on top of that variant's built-in palette.
    #[must_use]
    pub fn auto(overrides: Vec<(Token, Color)>) -> Self {
        let mut theme = Self::with_overrides(Variant::Dark, &overrides);
        theme.auto = Some(overrides.into_boxed_slice());
        theme
    }

    /// Whether the theme follows the terminal background.
    #[must_use]
    pub const fn is_auto(&self) -> bool {
        self.auto.is_some()
    }

    /// This theme for a background reported by the OSC 11 probe.
    ///
    /// An `auto` theme is rebuilt for the matching variant; any other theme is returned as is.
    #[must_use]
    pub fn for_background(&self, background_dark: Option<bool>) -> Self {
        let Some(overrides) = &self.auto else {
            return self.clone();
        };
        let variant = Self::variant_from_background_dark(background_dark);
        let mut theme = Self::with_overrides(variant, overrides);
        theme.auto = Some(overrides.clone());
        theme.look = self.look;
        theme
    }

    /// Shape, focus, density, elevation, control and motion settings.
    #[must_use]
    pub const fn look(&self) -> &Look {
        &self.look
    }

    /// Replaces the look.
    pub fn set_look(&mut self, look: Look) {
        self.look = look;
    }

    /// Same theme with `look`.
    #[must_use]
    pub fn with_look(mut self, look: Look) -> Self {
        self.look = look;
        self
    }

    /// Active variant.
    #[must_use]
    pub const fn variant(&self) -> Variant {
        self.variant
    }

    /// Maps OSC 11 background darkness to a variant.
    #[must_use]
    pub const fn variant_from_background_dark(background_dark: Option<bool>) -> Variant {
        match background_dark {
            Some(false) => Variant::Light,
            Some(true) | None => Variant::Dark,
        }
    }

    /// Resolves a semantic token.
    #[must_use]
    pub fn resolve(&self, token: Token) -> Color {
        self.colors[token.id() as usize]
    }

    /// Resolves a packed token id.
    #[must_use]
    pub fn resolve_id(&self, id: u32) -> Color {
        Token::from_id(id).map_or(Color::Default, |token| self.resolve(token))
    }

    /// Colors indexed by token id for the encoder.
    #[must_use]
    pub fn palette(&self) -> Vec<Color> {
        self.colors.to_vec()
    }

    /// Token palette after downsampling each color into `profile`.
    #[cfg(feature = "color-profiles")]
    #[must_use]
    pub fn palette_for(&self, profile: Profile) -> Vec<Color> {
        self.prepare(profile).colors.to_vec()
    }

    /// Prepare token colors at startup or when the theme/profile changes.
    #[cfg(feature = "color-profiles")]
    #[must_use]
    pub fn prepare(&self, profile: Profile) -> PreparedPalette {
        #[cfg(feature = "graphite-tokens")]
        let colors = if profile == Profile::Ansi16 {
            crate::graphite::ansi16(self.variant)
        } else {
            self.colors.map(|color| profile.downsample(color))
        };
        #[cfg(all(feature = "graphite-extensions", not(feature = "graphite-tokens")))]
        let colors = {
            let mut colors = self.colors.map(|color| profile.downsample(color));
            if profile == Profile::Ansi16 {
                colors[8..].copy_from_slice(&crate::graphite::ansi16(self.variant)[8..]);
            }
            colors
        };
        #[cfg(not(feature = "graphite-extensions"))]
        let colors = self.colors.map(|color| profile.downsample(color));
        PreparedPalette { colors, profile }
    }

    /// Overrides one token color.
    pub fn set_token(&mut self, token: Token, color: Color) {
        self.colors[token.id() as usize] = color;
    }

    /// Builds a theme from `variant` and optional per-token overrides.
    #[must_use]
    pub fn with_overrides(variant: Variant, overrides: &[(Token, Color)]) -> Self {
        let mut theme = Self::builtin(variant);
        for (token, color) in overrides {
            theme.set_token(*token, *color);
        }
        theme
    }
}

#[cfg(not(feature = "graphite-tokens"))]
const fn classic(variant: Variant) -> [Color; 8] {
    match variant {
        Variant::Light => [
            Color::Rgb(0xf5, 0xf5, 0xf7),
            Color::Rgb(0xe8, 0xe8, 0xed),
            Color::Rgb(0x1a, 0x1a, 0x2e),
            Color::Rgb(0x7a, 0xa2, 0xf7),
            Color::Rgb(0x9e, 0xce, 0x6a),
            Color::Rgb(0xe6, 0x9f, 0x66),
            Color::Rgb(0xf3, 0x8b, 0xa8),
            Color::Rgb(0x89, 0xb4, 0xfa),
        ],
        Variant::Dark => [
            Color::Rgb(0x1e, 0x1e, 0x2e),
            Color::Rgb(0x31, 0x32, 0x44),
            Color::Rgb(0xcd, 0xd6, 0xf4),
            Color::Rgb(0x9e, 0xce, 0x6a),
            Color::Rgb(0xa6, 0xe3, 0xa1),
            Color::Rgb(0xfa, 0xbd, 0x2f),
            Color::Rgb(0xf3, 0x8b, 0xa8),
            Color::Rgb(0xb4, 0xbc, 0xfa),
        ],
    }
}
