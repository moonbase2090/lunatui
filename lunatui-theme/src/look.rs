// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! Shape, focus, density, elevation, control and motion settings of a theme.
//!
//! Every setting is optional. An unset setting means "the widget's own default",
//! which is the look Lunatui had before theme files could set it (the `classic`
//! preset). A theme is resolved once when it is loaded; widgets read the result
//! with a field access, so the look adds no per-frame work.

use lunatui_core::Color;

use crate::token::Token;

/// `base` mixed toward `toward` by `percent` (0 to 100), rounding to nearest.
///
/// Only RGB colors can be mixed: with an indexed or default color this returns
/// `None`, and widgets fall back to a mark that needs no blending.
#[must_use]
pub fn mix_rgb(base: Color, toward: Color, percent: u8) -> Option<Color> {
    let (Color::Rgb(r, g, b), Color::Rgb(tr, tg, tb)) = (base, toward) else {
        return None;
    };
    let weight = u16::from(percent.min(100));
    let mix = |from: u8, to: u8| {
        let mixed = (u16::from(from) * (100 - weight) + u16::from(to) * weight + 50) / 100;
        u8::try_from(mixed).unwrap_or(u8::MAX)
    };
    Some(Color::Rgb(mix(r, tr), mix(g, tg), mix(b, tb)))
}

macro_rules! keyword {
    (
        $(#[$meta:meta])*
        $name:ident { $($(#[$vmeta:meta])* $variant:ident = $text:literal),+ $(,)? }
    ) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        #[non_exhaustive]
        pub enum $name {
            $($(#[$vmeta])* $variant,)+
        }

        impl $name {
            /// Every value, in the order the theme format documents them.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// The keyword used in theme files.
            #[must_use]
            pub const fn name(self) -> &'static str {
                match self {
                    $(Self::$variant => $text,)+
                }
            }

            /// Parses a theme-file keyword.
            #[must_use]
            pub fn from_name(text: &str) -> Option<Self> {
                match text {
                    $($text => Some(Self::$variant),)+
                    _ => None,
                }
            }

            pub(crate) const fn choices() -> &'static str {
                concat!($($text, " "),+)
            }
        }
    };
}

keyword! {
    /// Corner shape of thin borders.
    Radius {
        /// `┌┐└┘` corners.
        Square = "square",
        /// `╭╮╰╯` corners.
        Rounded = "rounded",
    }
}

keyword! {
    /// Border line weight.
    BorderWeight {
        /// No border glyphs. The border cells stay, blank, so layout does not move.
        None = "none",
        /// `─│` lines.
        Thin = "thin",
        /// `━┃` lines.
        Thick = "thick",
        /// `═║` lines.
        Double = "double",
    }
}

keyword! {
    /// How a card separates itself from the page.
    CardStyle {
        /// A border on the page color.
        Outline = "outline",
        /// A raised fill with no border.
        Fill = "fill",
        /// A border around a raised fill.
        OutlineFill = "outline+fill",
    }
}

keyword! {
    /// How a form field's input row is drawn.
    FieldStyle {
        /// The input draws its own frame.
        Outlined = "outlined",
        /// The input row sits on a raised fill.
        Filled = "filled",
        /// The input row is underlined.
        Underline = "underline",
    }
}

keyword! {
    /// End caps of pill-shaped controls such as buttons.
    Caps {
        /// Rounded powerline caps `` and ``. Needs a font that has them.
        Round = "round",
        /// Half-block caps `▐` and `▌`.
        Half = "half",
        /// No caps: the fill ends square.
        Square = "square",
        /// `(` and `)`.
        Ascii = "ascii",
    }
}

keyword! {
    /// How the focused control is marked.
    FocusStyle {
        /// The control's border turns the focus color.
        Outline = "outline",
        /// The border turns the focus color and thick.
        Thick = "thick",
        /// The border turns the focus color and the cells inside it are tinted.
        Glow = "glow",
        /// The bottom edge or label is underlined in the focus color.
        Underline = "underline",
        /// `[` and `]` in the focus color around the control.
        Bracket = "bracket",
        /// A `▌` bar in the focus color on the left edge.
        Bar = "bar",
    }
}

keyword! {
    /// When focus marks are drawn.
    FocusVisible {
        /// Only after keyboard navigation (the app reports it).
        Keyboard = "keyboard",
        /// Whenever a control has focus.
        Always = "always",
    }
}

keyword! {
    /// Spacing scale.
    Density {
        /// No padding and no gaps.
        Compact = "compact",
        /// One column of padding and a one-row gap.
        Comfortable = "comfortable",
        /// Two columns and one row of padding and a two-row gap.
        Spacious = "spacious",
    }
}

keyword! {
    /// Shadow under raised surfaces.
    Shadow {
        /// No shadow.
        None = "none",
        /// A `▌` right column and `▀` bottom row in the shadow tone.
        HalfBlock = "halfblock",
        /// A darker tone on the surface instead of a drawn shadow.
        Tonal = "tonal",
    }
}

keyword! {
    /// Look of a primary button.
    ButtonStyle {
        /// Accent fill with text on it.
        Solid = "solid",
        /// Accent text on a raised fill.
        Soft = "soft",
        /// Accent text inside the button's caps or brackets.
        Outline = "outline",
        /// Accent text only.
        Ghost = "ghost",
    }
}

keyword! {
    /// Look of an on/off switch.
    SwitchStyle {
        /// A track with a sliding knob.
        Track = "track",
        /// A filled pill with the state as text.
        Pill = "pill",
        /// A check box.
        Check = "check",
    }
}

keyword! {
    /// Look of a tab strip.
    TabsStyle {
        /// The active tab is underlined.
        Underline = "underline",
        /// The active tab is a filled pill.
        Pill = "pill",
        /// Tabs sit in boxes joined to the panel below.
        Boxed = "boxed",
    }
}

keyword! {
    /// Look of the selected row in lists and tables.
    SelectionStyle {
        /// A soft accent fill.
        Fill = "fill",
        /// A marker in the focus color, no fill.
        Marker = "marker",
        /// Reverse video.
        Reverse = "reverse",
    }
}

keyword! {
    /// Look of status indicators.
    StatusStyle {
        /// A colored dot before the text.
        Dot = "dot",
        /// A filled badge.
        Badge = "badge",
        /// Colored text only.
        Text = "text",
    }
}

keyword! {
    /// Motion easing curve.
    Easing {
        /// Constant speed.
        Linear = "linear",
        /// Fast start, slow end: cubic-bezier(0.2, 0, 0, 1).
        EaseOut = "ease-out",
        /// Slow start, fast end: cubic-bezier(0.4, 0, 1, 1).
        EaseIn = "ease-in",
        /// Slow at both ends.
        InOutCubic = "in-out-cubic",
    }
}

keyword! {
    /// Whether animations are reduced.
    ReducedMotion {
        /// Follow `LUNATUI_REDUCED_MOTION`.
        Auto = "auto",
        /// Always snap.
        On = "on",
        /// Always animate.
        Off = "off",
    }
}

keyword! {
    /// Contrast level.
    Contrast {
        /// The theme as written.
        Normal = "normal",
        /// Stronger focus and selection marks (see [`Look`]).
        High = "high",
    }
}

keyword! {
    /// Glyph repertoire for borders, caps and markers.
    Glyphs {
        /// Box drawing, block and powerline glyphs.
        Unicode = "unicode",
        /// `+-|`, `(` `)`, `>` and other ASCII only.
        Ascii = "ascii",
    }
}

impl Glyphs {
    /// The repertoire to use for a terminal type, such as the value of `TERM`.
    ///
    /// `linux`, `dumb`, `vt52` and `vt100` lack box drawing, so they get ASCII.
    /// Reading the environment is left to the caller.
    #[must_use]
    pub fn for_term(term: Option<&str>) -> Self {
        match term {
            Some("linux" | "dumb" | "vt52" | "vt100" | "vt102") => Self::Ascii,
            _ => Self::Unicode,
        }
    }
}

/// `[shape]` settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Shape {
    pub(crate) radius: Option<Radius>,
    pub(crate) border: Option<BorderWeight>,
    pub(crate) card: Option<CardStyle>,
    pub(crate) field: Option<FieldStyle>,
    pub(crate) caps: Option<Caps>,
    pub(crate) glyphs: Option<Glyphs>,
}

impl Shape {
    /// Corner shape, if the theme sets one.
    #[must_use]
    pub const fn radius(&self) -> Option<Radius> {
        self.radius
    }
    /// Border weight, if the theme sets one.
    #[must_use]
    pub const fn border(&self) -> Option<BorderWeight> {
        self.border
    }
    /// Card style, if the theme sets one.
    #[must_use]
    pub const fn card(&self) -> Option<CardStyle> {
        self.card
    }
    /// Field style, if the theme sets one.
    #[must_use]
    pub const fn field(&self) -> Option<FieldStyle> {
        self.field
    }
    /// Control caps. [`Glyphs::Ascii`] turns round and half caps into ASCII.
    #[must_use]
    pub fn caps(&self) -> Option<Caps> {
        match (self.caps, self.glyphs) {
            (Some(Caps::Round | Caps::Half), Some(Glyphs::Ascii)) => Some(Caps::Ascii),
            (caps, _) => caps,
        }
    }
    /// Glyph repertoire, if the theme or the app set one.
    #[must_use]
    pub const fn glyphs(&self) -> Option<Glyphs> {
        self.glyphs
    }
}

/// `[focus]` settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Focus {
    pub(crate) style: Option<FocusStyle>,
    pub(crate) color: Option<Token>,
    pub(crate) glow: Option<u8>,
    pub(crate) visible: Option<FocusVisible>,
    pub(crate) marker: Option<char>,
}

/// Glow strength used when `style = "glow"` and no `glow` is set, in percent.
pub const DEFAULT_GLOW: u8 = 20;

impl Focus {
    /// Focus style, if the theme sets one.
    #[must_use]
    pub const fn style(&self) -> Option<FocusStyle> {
        self.style
    }
    /// Token for focus marks, if the theme sets one. Widgets default to `focus.ring`.
    #[must_use]
    pub const fn color(&self) -> Option<Token> {
        self.color
    }
    /// The focus token, with `focus.ring` when unset.
    #[must_use]
    pub fn token(&self) -> Token {
        self.color.unwrap_or(Token::FocusRing)
    }
    /// Glow tint in percent (0 to 100).
    #[must_use]
    pub fn glow(&self) -> u8 {
        self.glow.unwrap_or(DEFAULT_GLOW)
    }
    /// When focus marks show, if the theme sets it.
    #[must_use]
    pub const fn visible(&self) -> Option<FocusVisible> {
        self.visible
    }
    /// List marker glyph for the focused row, if the theme sets one.
    #[must_use]
    pub const fn marker(&self) -> Option<char> {
        self.marker
    }
}

/// `[density]` settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Spacing {
    pub(crate) scale: Option<Density>,
    pub(crate) pad_x: Option<u16>,
    pub(crate) pad_y: Option<u16>,
    pub(crate) gap: Option<u16>,
}

/// Largest padding or gap a theme may set, in cells.
pub const MAX_SPACING: u16 = 8;

impl Spacing {
    /// Spacing scale, if the theme sets one.
    #[must_use]
    pub const fn scale(&self) -> Option<Density> {
        self.scale
    }
    /// Horizontal padding in cells: `pad_x`, else the scale's, else unset.
    #[must_use]
    pub const fn pad_x(&self) -> Option<u16> {
        match (self.pad_x, self.scale) {
            (Some(cells), _) => Some(cells),
            (None, Some(Density::Compact)) => Some(0),
            (None, Some(Density::Comfortable)) => Some(1),
            (None, Some(Density::Spacious)) => Some(2),
            (None, None) => None,
        }
    }
    /// Vertical padding in rows: `pad_y`, else the scale's, else unset.
    #[must_use]
    pub const fn pad_y(&self) -> Option<u16> {
        match (self.pad_y, self.scale) {
            (Some(rows), _) => Some(rows),
            (None, Some(Density::Compact | Density::Comfortable)) => Some(0),
            (None, Some(Density::Spacious)) => Some(1),
            (None, None) => None,
        }
    }
    /// Gap between stacked groups in rows: `gap`, else the scale's, else unset.
    #[must_use]
    pub const fn gap(&self) -> Option<u16> {
        match (self.gap, self.scale) {
            (Some(rows), _) => Some(rows),
            (None, Some(Density::Compact)) => Some(0),
            (None, Some(Density::Comfortable)) => Some(1),
            (None, Some(Density::Spacious)) => Some(2),
            (None, None) => None,
        }
    }
}

/// `[elevation]` settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Elevation {
    pub(crate) shadow: Option<Shadow>,
    pub(crate) tone: Option<Token>,
}

impl Elevation {
    /// Shadow kind, if the theme sets one.
    #[must_use]
    pub const fn shadow(&self) -> Option<Shadow> {
        self.shadow
    }
    /// Token for the shadow, if the theme sets one. Widgets default to `surface.0`.
    #[must_use]
    pub const fn tone(&self) -> Option<Token> {
        self.tone
    }
}

/// `[controls]` settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Controls {
    pub(crate) button: Option<ButtonStyle>,
    pub(crate) switch: Option<SwitchStyle>,
    pub(crate) tabs: Option<TabsStyle>,
    pub(crate) selection: Option<SelectionStyle>,
    pub(crate) status: Option<StatusStyle>,
}

impl Controls {
    /// Primary button look, if the theme sets one.
    #[must_use]
    pub const fn button(&self) -> Option<ButtonStyle> {
        self.button
    }
    /// Switch look, if the theme sets one.
    #[must_use]
    pub const fn switch(&self) -> Option<SwitchStyle> {
        self.switch
    }
    /// Tab strip look, if the theme sets one.
    #[must_use]
    pub const fn tabs(&self) -> Option<TabsStyle> {
        self.tabs
    }
    /// Selected-row look, if the theme sets one.
    #[must_use]
    pub const fn selection(&self) -> Option<SelectionStyle> {
        self.selection
    }
    /// Status indicator look, if the theme sets one.
    #[must_use]
    pub const fn status(&self) -> Option<StatusStyle> {
        self.status
    }
}

/// `[motion]` settings.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Motion {
    pub(crate) fast: Option<u16>,
    pub(crate) base: Option<u16>,
    pub(crate) slow: Option<u16>,
    pub(crate) easing: Option<Easing>,
    pub(crate) reduced: Option<ReducedMotion>,
}

/// Default durations in milliseconds: fast, base and slow.
pub const MOTION_DEFAULTS_MS: [u16; 3] = [80, 160, 240];
/// Longest duration a theme may set, in milliseconds.
pub const MAX_MOTION_MS: u16 = 1000;

impl Motion {
    /// Duration of small changes such as hover and focus, in milliseconds.
    #[must_use]
    pub fn fast_ms(&self) -> u16 {
        self.fast.unwrap_or(MOTION_DEFAULTS_MS[0])
    }
    /// Duration of value changes, in milliseconds.
    #[must_use]
    pub fn base_ms(&self) -> u16 {
        self.base.unwrap_or(MOTION_DEFAULTS_MS[1])
    }
    /// Duration of open and close, in milliseconds.
    #[must_use]
    pub fn slow_ms(&self) -> u16 {
        self.slow.unwrap_or(MOTION_DEFAULTS_MS[2])
    }
    /// Easing, if the theme sets one.
    #[must_use]
    pub const fn easing(&self) -> Option<Easing> {
        self.easing
    }
    /// Reduced-motion setting, if the theme sets one.
    #[must_use]
    pub const fn reduced(&self) -> Option<ReducedMotion> {
        self.reduced
    }
    /// Whether motion is reduced, given what `LUNATUI_REDUCED_MOTION` says.
    ///
    /// `on` and `off` override the environment; `auto` and unset follow it.
    #[must_use]
    pub const fn is_reduced(&self, env_reduced: bool) -> bool {
        match self.reduced {
            Some(ReducedMotion::On) => true,
            Some(ReducedMotion::Off) => false,
            Some(ReducedMotion::Auto) | None => env_reduced,
        }
    }
}

/// A theme's resolved shape, focus, density, elevation, control and motion settings.
///
/// The default value sets nothing: every widget keeps its own look. That is the
/// `classic` preset and what every theme file without these tables gets.
///
/// `contrast = "high"` strengthens unset focus and selection settings: focus marks
/// are drawn [`FocusStyle::Thick`] and [`FocusVisible::Always`], and selection
/// uses [`SelectionStyle::Reverse`]. Explicit settings win.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Look {
    pub(crate) shape: Shape,
    pub(crate) focus: Focus,
    pub(crate) density: Spacing,
    pub(crate) elevation: Elevation,
    pub(crate) controls: Controls,
    pub(crate) motion: Motion,
    pub(crate) contrast: Option<Contrast>,
}

impl Look {
    /// The classic look: nothing set.
    pub const CLASSIC: Self = Self {
        shape: Shape {
            radius: None,
            border: None,
            card: None,
            field: None,
            caps: None,
            glyphs: None,
        },
        focus: Focus {
            style: None,
            color: None,
            glow: None,
            visible: None,
            marker: None,
        },
        density: Spacing {
            scale: None,
            pad_x: None,
            pad_y: None,
            gap: None,
        },
        elevation: Elevation {
            shadow: None,
            tone: None,
        },
        controls: Controls {
            button: None,
            switch: None,
            tabs: None,
            selection: None,
            status: None,
        },
        motion: Motion {
            fast: None,
            base: None,
            slow: None,
            easing: None,
            reduced: None,
        },
        contrast: None,
    };

    /// Whether nothing is set, so widgets draw exactly as they did before theme files had a look.
    #[must_use]
    pub fn is_classic(&self) -> bool {
        *self == Self::CLASSIC
    }

    /// `[shape]`.
    #[must_use]
    pub const fn shape(&self) -> &Shape {
        &self.shape
    }

    /// `[focus]` as written. Prefer [`Look::focus_style`] and [`Look::focus_visible`],
    /// which apply `contrast`.
    #[must_use]
    pub const fn focus(&self) -> &Focus {
        &self.focus
    }

    /// `[density]`.
    #[must_use]
    pub const fn density(&self) -> &Spacing {
        &self.density
    }

    /// `[elevation]`.
    #[must_use]
    pub const fn elevation(&self) -> &Elevation {
        &self.elevation
    }

    /// `[controls]` as written. Prefer [`Look::selection`], which applies `contrast`.
    #[must_use]
    pub const fn controls(&self) -> &Controls {
        &self.controls
    }

    /// `[motion]`.
    #[must_use]
    pub const fn motion(&self) -> &Motion {
        &self.motion
    }

    /// Contrast level; `normal` when unset.
    #[must_use]
    pub fn contrast(&self) -> Contrast {
        self.contrast.unwrap_or(Contrast::Normal)
    }

    /// Focus style after `contrast`.
    #[must_use]
    pub fn focus_style(&self) -> Option<FocusStyle> {
        match (self.focus.style, self.contrast()) {
            (Some(style), _) => Some(style),
            (None, Contrast::High) => Some(FocusStyle::Thick),
            (None, _) => None,
        }
    }

    /// When focus marks show, after `contrast`.
    #[must_use]
    pub fn focus_visible(&self) -> Option<FocusVisible> {
        match (self.focus.visible, self.contrast()) {
            (Some(visible), _) => Some(visible),
            (None, Contrast::High) => Some(FocusVisible::Always),
            (None, _) => None,
        }
    }

    /// Selected-row look after `contrast`.
    #[must_use]
    pub fn selection(&self) -> Option<SelectionStyle> {
        match (self.controls.selection, self.contrast()) {
            (Some(style), _) => Some(style),
            (None, Contrast::High) => Some(SelectionStyle::Reverse),
            (None, _) => None,
        }
    }

    /// Glyph repertoire; Unicode when unset.
    #[must_use]
    pub fn glyphs(&self) -> Glyphs {
        self.shape.glyphs.unwrap_or(Glyphs::Unicode)
    }

    /// Same look with the glyph repertoire replaced, for a terminal that lacks box drawing.
    #[must_use]
    pub const fn with_glyphs(mut self, glyphs: Glyphs) -> Self {
        self.shape.glyphs = Some(glyphs);
        self
    }

    /// The focused-row list marker after the glyph repertoire: the theme's marker,
    /// or `>` when the marker is not ASCII and the repertoire is ASCII.
    #[must_use]
    pub fn marker(&self) -> Option<char> {
        let marker = self.focus.marker?;
        Some(if self.glyphs() == Glyphs::Ascii && !marker.is_ascii() {
            '>'
        } else {
            marker
        })
    }
}
