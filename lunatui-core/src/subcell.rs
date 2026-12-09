// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#[path = "subcell_octants.rs"]
mod octants;

/// Font support established by the application at startup.
///
/// Downstream code cannot list every field without `..`, because fields can be added:
///
/// ```compile_fail,E0638
/// use lunatui_core::subcell::GlyphCapabilities;
///
/// fn destructures(value: GlyphCapabilities) {
///     let GlyphCapabilities { octants: _, braille: _, blocks: _ } = value;
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct GlyphCapabilities {
    /// All octant glyphs and their legacy block aliases render correctly.
    pub octants: bool,
    /// Braille patterns render as single cells.
    pub braille: bool,
    /// Half and quarter block characters render as single cells.
    pub blocks: bool,
    legacy: LegacyGlyphCapabilities,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct LegacyGlyphCapabilities {
    diagonal_wedges: bool,
    sextants: bool,
}

impl GlyphCapabilities {
    /// Sets whether all octant glyphs and their legacy block aliases render correctly.
    #[must_use]
    pub const fn octants(mut self, value: bool) -> Self {
        self.octants = value;
        self
    }

    /// Sets whether Braille patterns render as single cells.
    #[must_use]
    pub const fn braille(mut self, value: bool) -> Self {
        self.braille = value;
        self
    }

    /// Sets whether half and quarter block characters render as single cells.
    #[must_use]
    pub const fn blocks(mut self, value: bool) -> Self {
        self.blocks = value;
        self
    }

    /// Sets whether diagonal wedges render correctly.
    #[must_use]
    pub const fn diagonal_wedges(mut self, value: bool) -> Self {
        self.legacy.diagonal_wedges = value;
        self
    }

    /// Sets whether legacy sextants and their block aliases render correctly.
    #[must_use]
    pub const fn sextants(mut self, value: bool) -> Self {
        self.legacy.sextants = value;
        self
    }

    /// Whether diagonal wedges from Symbols for Legacy Computing render correctly.
    #[must_use]
    pub const fn supports_diagonal_wedges(self) -> bool {
        self.legacy.diagonal_wedges
    }

    /// Whether legacy sextant glyphs and their block aliases render correctly.
    #[must_use]
    pub const fn supports_sextants(self) -> bool {
        self.legacy.sextants
    }
}

/// A glyph tier selected once from known font capabilities.
///
/// Downstream code must keep a wildcard arm, because new values can be added:
///
/// ```compile_fail,E0004
/// use lunatui_core::subcell::GlyphSet;
///
/// fn covers_every_value(value: GlyphSet) -> u8 {
///     match value {
///         GlyphSet::Octants => 0,
///         GlyphSet::Braille => 0,
///         GlyphSet::Blocks => 0,
///         GlyphSet::Ascii => 0,
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum GlyphSet {
    /// Exact 2×4 coverage with Unicode octants and block aliases.
    Octants,
    /// Exact 2×4 dot positions using Unicode braille patterns.
    Braille,
    /// Quarter-cell coverage, retaining only completely filled quadrants.
    Blocks,
    /// Space for an empty mask and `#` for any nonempty mask.
    #[default]
    Ascii,
}

impl GlyphSet {
    /// Choose the highest supported tier. No environment or font I/O occurs.
    #[must_use]
    pub const fn select(capabilities: GlyphCapabilities) -> Self {
        if capabilities.octants {
            Self::Octants
        } else if capabilities.braille {
            Self::Braille
        } else if capabilities.blocks {
            Self::Blocks
        } else {
            Self::Ascii
        }
    }

    /// Convert a row-major 2×4 coverage mask into one display character.
    #[must_use]
    pub fn glyph(self, mask: u8) -> char {
        match self {
            Self::Octants => octants::OCTANTS[usize::from(mask)],
            Self::Braille => {
                if mask == 0 {
                    return ' ';
                }
                let dots = (mask & 0x01)
                    | ((mask & 0x02) << 2)
                    | ((mask & 0x04) >> 1)
                    | ((mask & 0x08) << 1)
                    | ((mask & 0x10) >> 2)
                    | (mask & 0x20)
                    | (mask & 0x40)
                    | (mask & 0x80);
                char::from_u32(0x2800 + u32::from(dots)).unwrap_or(' ')
            }
            Self::Blocks => {
                const QUADRANTS: [char; 16] = [
                    ' ', '▘', '▝', '▀', '▖', '▌', '▞', '▛', '▗', '▚', '▐', '▜', '▄', '▙', '▟', '█',
                ];
                let quadrants = u8::from(mask & 0x05 == 0x05)
                    | (u8::from(mask & 0x0a == 0x0a) << 1)
                    | (u8::from(mask & 0x50 == 0x50) << 2)
                    | (u8::from(mask & 0xa0 == 0xa0) << 3);
                QUADRANTS[usize::from(quadrants)]
            }
            Self::Ascii => {
                if mask == 0 {
                    ' '
                } else {
                    '#'
                }
            }
        }
    }
}

/// Horizontal fill from the left, clamped to 0..=8 eighths of a cell.
///
/// The caller must select ASCII separately if block glyphs are unsupported.
#[must_use]
pub const fn horizontal_eighths(filled: u8) -> char {
    const GLYPHS: [char; 9] = [' ', '▏', '▎', '▍', '▌', '▋', '▊', '▉', '█'];
    GLYPHS[if filled > 8 { 8 } else { filled as usize }]
}

/// Vertical fill from the bottom, clamped to 0..=8 eighths of a cell.
#[must_use]
pub const fn vertical_eighths(filled: u8) -> char {
    const GLYPHS: [char; 9] = [' ', '▁', '▂', '▃', '▄', '▅', '▆', '▇', '█'];
    GLYPHS[if filled > 8 { 8 } else { filled as usize }]
}
