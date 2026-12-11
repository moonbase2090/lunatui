// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::symbols::border;
use lunatui_theme::look::{BorderWeight, Glyphs, Radius, Shape};

/// Which edges of a [`Block`](crate::Block) draw a border.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Borders(u8);

impl Borders {
    /// Top edge.
    pub const TOP: Self = Self(0b0001);
    /// Right edge.
    pub const RIGHT: Self = Self(0b0010);
    /// Bottom edge.
    pub const BOTTOM: Self = Self(0b0100);
    /// Left edge.
    pub const LEFT: Self = Self(0b1000);
    /// All four edges.
    pub const ALL: Self = Self(0b1111);
    /// No edges.
    pub const NONE: Self = Self(0);

    /// Whether `self` includes `edge`.
    #[must_use]
    pub const fn contains(self, edge: Self) -> bool {
        self.0 & edge.0 != 0
    }

    /// Whether `self` includes every flag in `mask`.
    #[must_use]
    pub const fn contains_all(self, mask: Self) -> bool {
        self.0 & mask.0 == mask.0
    }

    #[must_use]
    const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

impl core::ops::BitOr for Borders {
    type Output = Self;

    fn bitor(self, rhs: Self) -> Self::Output {
        self.union(rhs)
    }
}

/// Border glyph set (ratatui `BorderType` parity).
///
/// Downstream code must keep a wildcard arm, because new values can be added:
///
/// ```compile_fail,E0004
/// use lunatui_widgets::BorderType;
///
/// fn covers_every_value(value: BorderType) -> u8 {
///     match value {
///         BorderType::Plain => 0,
///         BorderType::Rounded => 0,
///         BorderType::Double => 0,
///         BorderType::Thick => 0,
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum BorderType {
    /// `symbols::border::PLAIN`.
    #[default]
    Plain,
    /// `symbols::border::ROUNDED`.
    Rounded,
    /// `symbols::border::DOUBLE`.
    Double,
    /// `symbols::border::THICK`.
    Thick,
}

impl BorderType {
    /// Resolves this type to a symbol set.
    #[must_use]
    pub const fn border_set(self) -> border::Set<'static> {
        match self {
            Self::Plain => border::PLAIN,
            Self::Rounded => border::ROUNDED,
            Self::Double => border::DOUBLE,
            Self::Thick => border::THICK,
        }
    }
}

/// `+-|` border set for terminals without box drawing (`TERM=linux`, `dumb`).
pub const ASCII_BORDER: border::Set<'static> = border::Set {
    top_left: "+",
    top_right: "+",
    bottom_left: "+",
    bottom_right: "+",
    vertical_left: "|",
    vertical_right: "|",
    horizontal_top: "-",
    horizontal_bottom: "-",
};

/// Blank border set: the border cells stay so layout does not move, but draw nothing.
pub const BLANK_BORDER: border::Set<'static> = border::Set {
    top_left: " ",
    top_right: " ",
    bottom_left: " ",
    bottom_right: " ",
    vertical_left: " ",
    vertical_right: " ",
    horizontal_top: " ",
    horizontal_bottom: " ",
};

impl BorderType {
    /// The border set a theme's `[shape]` gives a widget whose own default is `self`.
    ///
    /// Unset `border` and `radius` keep this type's weight and corners, so a theme
    /// without a `[shape]` table returns this type's set unchanged. `radius` only
    /// changes thin borders: thick and double lines have no rounded corners.
    /// [`Glyphs::Ascii`] turns every drawn set into [`ASCII_BORDER`].
    #[must_use]
    pub fn themed(self, shape: &Shape) -> border::Set<'static> {
        let weight = shape.border().unwrap_or(match self {
            Self::Thick => BorderWeight::Thick,
            Self::Double => BorderWeight::Double,
            _ => BorderWeight::Thin,
        });
        let radius = shape.radius().unwrap_or(match self {
            Self::Rounded => Radius::Rounded,
            _ => Radius::Square,
        });
        let set = match (weight, radius) {
            (BorderWeight::None, _) => return BLANK_BORDER,
            (BorderWeight::Thick, _) => border::THICK,
            (BorderWeight::Double, _) => border::DOUBLE,
            (_, Radius::Rounded) => border::ROUNDED,
            _ => border::PLAIN,
        };
        if shape.glyphs() == Some(Glyphs::Ascii) {
            ASCII_BORDER
        } else {
            set
        }
    }
}
