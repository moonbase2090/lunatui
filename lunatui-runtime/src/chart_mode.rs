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
    /// Draw a raster via Sixel. When the terminal reports no Sixel support but
    /// does report iTerm2 inline images, the raster is drawn with those instead.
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

    /// Whether this mode sends raster images through a terminal graphics protocol.
    #[must_use]
    pub const fn is_raster(self) -> bool {
        matches!(self, Self::Kitty | Self::Sixel | Self::Iterm2)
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
    color: ColorDepth,
}

impl ChartCapabilities {
    /// Uses the existing terminal probe and known built-in glyphs for the reported version.
    ///
    /// Set the glyph capabilities separately when the application knows what its terminal and
    /// font can display, including when built-in glyph rendering is disabled.
    #[must_use]
    pub fn from_terminal(caps: &Caps) -> Self {
        let program = caps.identity.program.to_ascii_lowercase();
        let terminal_blocks = matches!(program.as_str(), "kitty" | "wezterm" | "ghostty");
        let glyphs = terminal_glyphs(&program, &caps.identity.version).blocks(terminal_blocks);
        let multiplexer = caps.identity.multiplexer;
        let kitty_placeholders =
            caps.identity.pmux || matches!(multiplexer, Multiplexer::Tmux | Multiplexer::Both);
        let graphics = if !kitty_placeholders && multiplexer == Multiplexer::None
            || caps.supports_kitty_placeholders()
        {
            caps.protocols.graphics
        } else {
            GraphicsProtocol::Unknown
        };
        Self {
            glyphs,
            graphics,
            kitty_placeholders,
            terminal_blocks,
            lumen_vector: caps.supports_lumen_vector(),
            color: caps.color,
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

    /// The raster protocol a direct image renderer can use on this connection.
    #[must_use]
    pub const fn direct_raster_mode(self) -> Option<ChartRenderMode> {
        if self.kitty_placeholders {
            None
        } else {
            self.raster_mode()
        }
    }

    /// The reported raster protocol, including Kitty with Unicode placeholders.
    #[must_use]
    pub const fn raster_mode(self) -> Option<ChartRenderMode> {
        match self.graphics {
            GraphicsProtocol::Kitty => Some(ChartRenderMode::Kitty),
            GraphicsProtocol::Sixel => Some(ChartRenderMode::Sixel),
            GraphicsProtocol::Iterm2 => Some(ChartRenderMode::Iterm2),
            _ => None,
        }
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
            Mode::DiagonalWedges => self.glyphs.supports_diagonal_wedges(),
            Mode::Sextants => self.glyphs.supports_sextants(),
            Mode::BlendedEighths => {
                self.glyphs.blocks && matches!(self.color, ColorDepth::TrueColor)
            }
            Mode::PlainEighths | Mode::TwoColorHalfBlocks => self.glyphs.blocks,
            Mode::Braille => self.glyphs.braille,
        }
    }

    /// Lists the concrete modes reported by the terminal, in preference order.
    pub fn supported(self) -> impl Iterator<Item = ChartRenderMode> {
        ChartRenderMode::MODES
            .into_iter()
            .filter(move |&mode| self.supports(mode))
    }
}

fn terminal_glyphs(program: &str, version: &str) -> GlyphCapabilities {
    let glyphs = GlyphCapabilities::default();
    match program {
        "kitty" if version_pair(version).is_some_and(|version| version >= (0, 40)) => glyphs
            .octants(true)
            .diagonal_wedges(true)
            .sextants(true)
            .braille(true),
        "ghostty" if version_pair(version).is_some_and(|version| version >= (1, 2)) => {
            glyphs.octants(true).diagonal_wedges(true).sextants(true)
        }
        "wezterm"
            if version
                .split('-')
                .next()
                .and_then(|date| date.parse::<u32>().ok())
                .is_some_and(|date| date >= 20_210_814) =>
        {
            glyphs.sextants(true).braille(true)
        }
        _ => glyphs,
    }
}

fn version_pair(version: &str) -> Option<(u32, u32)> {
    let mut parts = version.split('.');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

/// The session's requested chart mode and detected terminal capabilities.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ChartRenderConfig {
    mode: ChartRenderMode,
    capabilities: ChartCapabilities,
    native_raster: bool,
}

impl ChartRenderConfig {
    /// Configures the default chart mode for this session.
    #[must_use]
    pub const fn new(mode: ChartRenderMode, capabilities: ChartCapabilities) -> Self {
        Self {
            mode,
            capabilities,
            native_raster: false,
        }
    }

    /// Terminal capabilities available for chart rendering.
    #[must_use]
    pub const fn capabilities(self) -> ChartCapabilities {
        self.capabilities
    }

    /// Marks a frame whose image sink sends native images instead of terminal graphics commands.
    #[must_use]
    pub const fn with_native_raster(mut self, enabled: bool) -> Self {
        self.native_raster = enabled;
        self
    }

    /// Whether the active image sink sends native images.
    #[must_use]
    pub const fn uses_native_raster(self) -> bool {
        self.native_raster
    }

    /// Resolves a widget override or uses this session's preference.
    #[must_use]
    pub fn resolve(
        self,
        widget_mode: Option<ChartRenderMode>,
        renderers: impl IntoIterator<Item = ChartRenderMode>,
    ) -> ChartRenderState {
        ChartRenderState::from_modes(
            widget_mode.unwrap_or(self.mode),
            self.capabilities,
            renderers,
        )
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
        Self::from_modes(requested, caps, renderers.iter().copied())
    }

    fn from_modes(
        requested: ChartRenderMode,
        caps: ChartCapabilities,
        renderers: impl IntoIterator<Item = ChartRenderMode>,
    ) -> Self {
        use ChartRenderMode as Mode;
        let supported = renderers
            .into_iter()
            .filter(|&mode| mode != Mode::Auto && caps.supports(mode))
            .fold(0, |bits, mode| bits | mode.bit());
        Self::select(requested, supported)
    }

    fn select(requested: ChartRenderMode, supported: u16) -> Self {
        use ChartRenderMode as Mode;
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

    /// Resolves again without a renderer that declined to draw this chart.
    #[must_use]
    pub fn without(self, mode: ChartRenderMode) -> Self {
        Self::select(self.requested, self.supported & !mode.bit())
    }

    /// Uses the next available renderer after a direct image could not be drawn.
    #[must_use]
    pub fn raster_fallback(self) -> Self {
        self.effective
            .filter(|mode| mode.is_raster())
            .map_or(self, |mode| self.without(mode))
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
