// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

mod bundled;
#[cfg(feature = "graphite-extensions")]
mod graphite;
/// Shape, focus, density, elevation, control and motion settings of a theme.
///
/// Every setting is optional; unset means the widget's own default, the `classic` look.
/// A theme is resolved once when it is loaded, so widgets read the look with a field access.
pub mod look;
#[cfg(feature = "color-profiles")]
mod profile;
mod serde;
mod theme;
mod token;

pub use bundled::{BUNDLED_COUNT, BundledTheme, bundled_catalog, bundled_meta, load_bundled};
pub use look::Look;
#[cfg(feature = "color-profiles")]
pub use profile::Profile;
pub use serde::{
    ThemeLoadError, theme_from_json, theme_from_json_strict, theme_from_toml,
    theme_from_toml_strict,
};
#[cfg(feature = "color-profiles")]
pub use theme::PreparedPalette;
pub use theme::{Theme, Variant};
pub use token::Token;
