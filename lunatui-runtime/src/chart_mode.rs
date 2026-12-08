// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::subcell::GlyphCapabilities;
use lunatui_term::{Caps, ColorDepth, GraphicsProtocol, Multiplexer};

/// The requested renderer for a chart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum ChartRenderMode {
    /// Choose the best available automatic mode.
    #[default]
    Auto,
    /// Draw chart paths with Lumen's native vector renderer.
    LumenVector,
    /// Draw a raster via the Kitty graphics protocol.
    Kitty,
    /// Draw a raster via Sixel.
    Sixel,
    /// Draw a raster via iTerm2 inline images.
    Iterm2,
    /// Draw a 2 × 4 grid of blocks in each cell.
    Octants,
    /// Draw diagonal wedges.
    DiagonalWedges,
    /// Draw a 2 × 3 grid of blocks in each cell.
    Sextants,
    /// Draw eighth blocks with blended edges.
    BlendedEighths,
    /// Draw eighth blocks.
    PlainEighths,
    /// Draw a 2 × 4 grid of Braille dots. Available by explicit request.
    Braille,
    /// Draw two colors per cell with half blocks. Available by explicit request.
    TwoColorHalfBlocks,
}

impl ChartRenderMode {
    const MODES: [Self; 11] = [
        Self::LumenVector,
        Self::Kitty,
        Self::Sixel,
        Self::Iterm2,
        Self::Octants,
        Self::DiagonalWedges,
        Self::Sextants,
        Self::BlendedEighths,
        Self::PlainEighths,
        Self::Braille,
        Self::TwoColorHalfBlocks,
    ];

    /// Stable mode name for agent snapshots and application controls.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::LumenVector => "lumen_vector",
            Self::Kitty => "kitty",
            Self::Sixel => "sixel",
            Self::Iterm2 => "iterm2",
            Self::Octants => "octants",
            Self::DiagonalWedges => "diagonal_wedges",
            Self::Sextants => "sextants",
            Self::BlendedEighths => "blended_eighths",
            Self::PlainEighths => "plain_eighths",
            Self::Braille => "braille",
            Self::TwoColorHalfBlocks => "two_color_half_blocks",
        }
    }

    const fn bit(self) -> u16 {
        1 << self as u16
    }
}

/// What the terminal can display, independent of the renderers a widget implements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChartCapabilities {
    glyphs: GlyphCapabilities,
    graphics: GraphicsProtocol,
    lumen_vector: bool,
    kitty_placeholders: bool,
    terminal_blocks: bool,
    true_color: bool,
}

impl ChartCapabilities {
    /// Uses the existing terminal probe and conservative defaults for glyph coverage.
    ///
    /// Terminal-drawn block glyphs cover the basic block characters. Set the glyph capabilities
    /// separately when the application knows what its terminal and font can display.
    #[must_use]
    pub fn from_terminal(caps: &Caps) -> Self {
        let program = caps.identity.program.to_ascii_lowercase();
        let terminal_blocks = ["kitty", "wezterm", "ghostty"]
            .iter()
            .any(|name| program.starts_with(name));
        let multiplexer = caps.identity.multiplexer;
        let kitty_placeholders =
            caps.identity.pmux || matches!(multiplexer, Multiplexer::Tmux | Multiplexer::Both);
        let graphics = match caps.protocols.graphics {
            GraphicsProtocol::Kitty
                if !matches!(multiplexer, Multiplexer::Screen | Multiplexer::Both) =>
            {
                GraphicsProtocol::Kitty
            }
            protocol if multiplexer == Multiplexer::None && !caps.identity.pmux => protocol,
            _ => GraphicsProtocol::Unknown,
        };
        Self {
            glyphs: GlyphCapabilities::default().blocks(terminal_blocks),
            graphics,
            kitty_placeholders,
            terminal_blocks,
            true_color: caps.color == ColorDepth::TrueColor,
            ..Self::default()
        }
    }

    /// Supplies glyph coverage established by the application.
    #[must_use]
    pub const fn with_glyphs(mut self, glyphs: GlyphCapabilities) -> Self {
        self.glyphs = glyphs;
        self
    }

    /// Supplies a positive capability report from a native vector backend.
    #[must_use]
    pub const fn with_lumen_vector(mut self, enabled: bool) -> Self {
        self.lumen_vector = enabled;
        self
    }

    /// Whether the terminal draws block characters itself.
    #[must_use]
    pub const fn terminal_draws_blocks(self) -> bool {
        self.terminal_blocks
    }

    /// Whether placing a Kitty image on this connection requires Unicode placeholders.
    #[must_use]
    pub const fn kitty_needs_placeholders(self) -> bool {
        self.kitty_placeholders
    }

    /// Tests support on this terminal. The widget must also provide a suitable renderer.
    #[must_use]
    pub const fn supports(self, mode: ChartRenderMode) -> bool {
        use ChartRenderMode as Mode;
        match mode {
            Mode::Auto => true,
            Mode::LumenVector => self.lumen_vector,
            Mode::Kitty => matches!(self.graphics, GraphicsProtocol::Kitty),
            Mode::Sixel => matches!(self.graphics, GraphicsProtocol::Sixel),
            Mode::Iterm2 => matches!(self.graphics, GraphicsProtocol::Iterm2),
            Mode::Octants => self.glyphs.octants,
            Mode::DiagonalWedges => self.glyphs.diagonal_wedges,
            Mode::Sextants => self.glyphs.sextants,
            Mode::BlendedEighths => self.glyphs.blocks && self.true_color,
            Mode::PlainEighths | Mode::TwoColorHalfBlocks => self.glyphs.blocks,
            Mode::Braille => self.glyphs.braille,
        }
    }
}

/// A chart's requested mode and the modes it can render on the current terminal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChartRenderState {
    requested: ChartRenderMode,
    effective: Option<ChartRenderMode>,
    supported: u16,
}

impl ChartRenderState {
    /// Selects the requested mode or the next usable mode in order.
    ///
    /// Supply only renderers compiled in and usable on this connection. In particular, a
    /// direct Kitty renderer cannot be used when the connection requires placeholders.
    #[must_use]
    pub fn resolve(
        requested: ChartRenderMode,
        caps: ChartCapabilities,
        renderers: &[ChartRenderMode],
    ) -> Self {
        use ChartRenderMode as Mode;
        let supported = renderers
            .iter()
            .filter(|&&mode| mode != Mode::Auto && caps.supports(mode))
            .fold(0, |bits, mode| bits | mode.bit());
        let effective = Mode::MODES.into_iter().find(|&mode| {
            let eligible = if requested == Mode::Auto {
                !matches!(mode, Mode::Braille | Mode::TwoColorHalfBlocks)
            } else {
                mode.bit() >= requested.bit()
            };
            eligible && supported & mode.bit() != 0
        });
        Self {
            requested,
            effective,
            supported,
        }
    }

    /// The mode the application or agent asked for.
    #[must_use]
    pub const fn requested(self) -> ChartRenderMode {
        self.requested
    }

    /// The selected renderer. `None` means the widget uses its existing drawing path.
    #[must_use]
    pub const fn effective(self) -> Option<ChartRenderMode> {
        self.effective
    }

    /// Concrete modes the widget can render here, in preference order. Auto is always accepted.
    pub fn supported(self) -> impl Iterator<Item = ChartRenderMode> {
        ChartRenderMode::MODES
            .into_iter()
            .filter(move |mode| self.supported & mode.bit() != 0)
    }
}
