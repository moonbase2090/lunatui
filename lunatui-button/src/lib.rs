// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use lunatui_core::{Attrs, Color, Rect, Size, Style, UnderlineStyle, clip_display_prefix, width};
use lunatui_theme::Token;
use lunatui_theme::look::{ButtonStyle, Caps, FocusStyle, Glyphs, Look, mix_rgb};
use lunatui_ui_tokens::{Role, Tone, surface};
use lunatui_widgets::{RenderCx, Widget};

pub use lunatui_widgets::{ButtonState, WidgetState};

/// How a [`Button`] stands out.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Variant {
    /// The main action, filled with the primary color.
    #[default]
    Default,
    /// A quiet raised fill.
    Secondary,
    /// Square brackets in the border color on the page background.
    Outline,
    /// Plain text that only fills when focused or pressed.
    Ghost,
    /// An action that destroys work, filled with the danger color.
    Destructive,
}

/// How much blank space a [`Button`] keeps on each side of its label.
///
/// Downstream code must keep a wildcard arm, because new values can be added:
///
/// ```compile_fail,E0004
/// use lunatui_button::ButtonSize;
///
/// fn covers_every_value(value: ButtonSize) -> u8 {
///     match value {
///         ButtonSize::Small => 0,
///         ButtonSize::Medium => 0,
///         ButtonSize::Large => 0,
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum ButtonSize {
    /// One cell.
    Small,
    /// Two cells.
    #[default]
    Medium,
    /// Four cells.
    Large,
}

impl ButtonSize {
    const fn padding(self) -> u16 {
        match self {
            Self::Small => 1,
            Self::Medium => 2,
            Self::Large => 4,
        }
    }
}

fn resting(cx: &RenderCx<'_>, variant: Variant, on: Role) -> Style {
    match variant {
        Variant::Default => Tone::Primary.style(cx),
        Variant::Secondary => surface(cx, inset(on)),
        Variant::Outline | Variant::Ghost => surface(cx, on),
        Variant::Destructive => Tone::Danger.style(cx),
    }
}

const fn inset(on: Role) -> Role {
    match on {
        Role::Card | Role::Popover => Role::Background,
        _ => Role::Card,
    }
}

fn paint(
    area: Rect,
    label: &str,
    edges: Option<(&str, &str)>,
    style: Style,
    edge: Style,
    cx: &mut RenderCx<'_>,
) {
    if area.width == 0 || area.height == 0 {
        return;
    }
    cx.fill(area, style, ' ');
    cx.set_style(area, style);
    let text = clip_display_prefix(label, area.width);
    let shown = u16::try_from(width(text)).unwrap_or(area.width);
    let x = area.x + (area.width - shown) / 2;
    let y = area.y + (area.height - 1) / 2;
    cx.put_str(x, y, text, style);
    if let (Some((left, right)), true) = (edges, area.width >= 2) {
        cx.put_str(area.x, y, left, edge);
        cx.put_str(area.x + area.width - 1, y, right, edge);
    }
}

/// Paints a focused button in the theme's focus style, in place of the classic ring fill.
fn paint_focused(
    cx: &mut RenderCx<'_>,
    (area, label): (Rect, &str),
    (style, edge, page): (Style, Style, Style),
    edges: Option<(&'static str, &'static str)>,
    (focus, capped_fill): (FocusStyle, bool),
    look: &Look,
) {
    let ring = cx.token(look.focus().token());
    let mark = Style::new()
        .fg(ring)
        .with_attrs(Attrs::new().set_bold(true));
    let ascii = look.glyphs() == Glyphs::Ascii;
    match focus {
        FocusStyle::Bracket => paint(
            area,
            label,
            Some(("[", "]")),
            style,
            on_page(page, mark),
            cx,
        ),
        FocusStyle::Bar => {
            paint(area, label, edges, style, edge, cx);
            let bar = if ascii { "|" } else { "▌" };
            if area.width > 0 && area.height > 0 {
                cx.put_str(
                    area.x,
                    area.y + (area.height - 1) / 2,
                    bar,
                    on_page(page, mark),
                );
            }
        }
        FocusStyle::Underline => {
            let underline = style
                .attrs
                .set_underline(UnderlineStyle::Single)
                .set_bold(true);
            paint(area, label, edges, style.with_attrs(underline), edge, cx);
        }
        FocusStyle::Glow => {
            let base_bg = if style.bg == Color::Default {
                page.bg
            } else {
                style.bg
            };
            let style = match mix_rgb(base_bg, ring, look.focus().glow()) {
                Some(tint) => style.bg(tint),
                None => style.with_attrs(style.attrs.set_bold(true)),
            };
            let edge = if capped_fill && edges.is_some() {
                page.fg(style.bg)
            } else {
                edge
            };
            paint(area, label, edges, style, edge, cx);
        }
        _ => {
            // Outline and thick: the edges, or brackets when there are none, in the focus color.
            let edges = edges.or(Some(("[", "]")));
            let mark = if focus == FocusStyle::Thick {
                mark
            } else {
                Style::new().fg(ring)
            };
            paint(area, label, edges, style, on_page(page, mark), cx);
        }
    }
}

/// `mark`'s color and attributes on the page background.
fn on_page(page: Style, mark: Style) -> Style {
    page.fg(mark.fg).with_attrs(mark.attrs)
}

/// Resting style of a primary button under the theme's `controls.button`.
fn primary(cx: &RenderCx<'_>, look: &Look, on: Role) -> Option<Style> {
    let accent = cx.token(Token::Accent);
    let bold = Attrs::new().set_bold(true);
    Some(match look.controls().button()? {
        ButtonStyle::Soft => Style::new()
            .fg(accent)
            .bg(cx.token(Role::Card.token()))
            .with_attrs(bold),
        ButtonStyle::Outline | ButtonStyle::Ghost => surface(cx, on).fg(accent).with_attrs(bold),
        // `solid` is the classic primary fill.
        _ => return None,
    })
}

/// Edge glyphs for `caps` around a button whose resting style is `style`.
///
/// Filled buttons get caps drawn in the fill color on the page; outline buttons
/// keep brackets, shaped by the caps. `None` leaves the edges to the label fill.
fn cap_glyphs(
    caps: Option<Caps>,
    outline: bool,
    filled: bool,
) -> Option<(&'static str, &'static str)> {
    match (caps, outline, filled) {
        (None | Some(Caps::Square), true, _) => Some(("[", "]")),
        (Some(Caps::Round | Caps::Ascii), true, _) | (Some(Caps::Ascii), false, true) => {
            Some(("(", ")"))
        }
        (Some(Caps::Half), true, _) => Some(("▕", "▏")),
        (Some(Caps::Round), false, true) => Some(("\u{e0b6}", "\u{e0b4}")),
        (Some(Caps::Half), false, true) => Some(("▐", "▌")),
        _ => None,
    }
}

fn state_style(
    cx: &RenderCx<'_>,
    base: Style,
    state: WidgetState,
    pressed: bool,
    tone_text: bool,
    on: Role,
) -> Style {
    let page = cx.token(on.token());
    if matches!(state, WidgetState::Disabled) {
        let muted = cx.token(Role::Muted.token());
        return Style::new()
            .fg(muted)
            .bg(page)
            .with_attrs(Attrs::new().set_dim(true));
    }
    let ring = cx.token(Role::Ring.token());
    let bold = Attrs::new().set_bold(true);
    if pressed || matches!(state, WidgetState::Pressed) {
        let fg = if tone_text { base.bg } else { ring };
        return stand_out(Style::new().fg(fg).bg(page).with_attrs(bold), base);
    }
    if matches!(state, WidgetState::Hover) {
        return stand_out(Style::new().fg(ring).bg(page), base);
    }
    if matches!(state, WidgetState::Invalid) {
        return Style::new()
            .fg(cx.token(Role::Destructive.token()))
            .bg(page);
    }
    if matches!(state, WidgetState::Open) {
        let accent = cx.token(Role::Accent.token());
        return stand_out(Style::new().fg(page).bg(accent).with_attrs(bold), base);
    }
    if matches!(state, WidgetState::Focused) {
        return stand_out(Style::new().fg(page).bg(ring).with_attrs(bold), base);
    }
    base
}

fn stand_out(style: Style, base: Style) -> Style {
    if style == base {
        let underline = style.attrs.set_underline(UnderlineStyle::Single);
        style.with_attrs(underline)
    } else {
        style
    }
}

/// A clickable one-line label in a [`Variant`] and size.
///
/// Colors come from `lunatui-ui-tokens`: at rest the variant sets the look; focused it fills with
/// the ring color; pressed it sinks to the page background; disabled it dims. It fills the area
/// it is given with the label centred, and measures as the label plus padding. For clicks, keep a
/// [`ButtonState`] and pass it [`hit_area`](Self::hit_area).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Button<'a> {
    label: &'a str,
    variant: Variant,
    size: ButtonSize,
    state: WidgetState,
    pressed: bool,
    on: Role,
}

impl<'a> Button<'a> {
    /// A default button showing `label`.
    #[must_use]
    pub const fn new(label: &'a str) -> Self {
        Self {
            label,
            variant: Variant::Default,
            size: ButtonSize::Medium,
            state: WidgetState::Normal,
            pressed: false,
            on: Role::Background,
        }
    }

    /// Sets the variant.
    #[must_use]
    pub const fn variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// Sets the size.
    #[must_use]
    pub const fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the interaction state.
    #[must_use]
    pub const fn state(mut self, state: WidgetState) -> Self {
        self.state = state;
        self
    }

    /// Draws the button held down, as while [`ButtonState::is_pressed`].
    #[must_use]
    pub const fn pressed(mut self, pressed: bool) -> Self {
        self.pressed = pressed;
        self
    }

    /// Names the surface the button sits on, [`Role::Background`] by default. Outline and ghost
    /// buttons use it as their fill, and a secondary button turns darker than a card.
    #[must_use]
    pub const fn on(mut self, role: Role) -> Self {
        self.on = role;
        self
    }

    /// The cells a click should reach in `area`: all of it, or none when disabled.
    #[must_use]
    pub const fn hit_area(&self, area: Rect) -> Rect {
        if matches!(self.state, WidgetState::Disabled) {
            return Rect::new(area.x, area.y, 0, 0);
        }
        area
    }
}

impl Widget for Button<'_> {
    fn control_role(&self) -> Option<lunatui_widgets::AccessibilityRole> {
        Some(lunatui_widgets::AccessibilityRole::Button)
    }

    fn control_name(&self) -> Option<&str> {
        Some(self.label)
    }

    fn control_disabled(&self) -> bool {
        matches!(self.state, WidgetState::Disabled)
    }

    fn render(&self, area: Rect, cx: &mut RenderCx<'_>) {
        let look = *cx.theme().look();
        let themed = match self.variant {
            Variant::Default => primary(cx, &look, self.on),
            _ => None,
        };
        let base = themed.unwrap_or_else(|| resting(cx, self.variant, self.on));
        let outline = matches!(self.variant, Variant::Outline)
            || (themed.is_some() && look.controls().button() == Some(ButtonStyle::Outline));
        let ghost = matches!(self.variant, Variant::Ghost | Variant::Outline)
            || (themed.is_some() && look.controls().button() != Some(ButtonStyle::Soft));
        let focus = match (self.state, self.pressed) {
            (WidgetState::Focused, false) => look.focus_style(),
            _ => None,
        };
        let style = match focus {
            Some(_) => base,
            None => state_style(cx, base, self.state, self.pressed, !ghost, self.on),
        };
        let page = surface(cx, self.on);
        let edge = if outline && style == base {
            page.fg(cx.token(Role::Border.token()))
        } else {
            style
        };
        let filled = style.bg != page.bg;
        let edges = cap_glyphs(look.shape().caps(), outline, filled);
        // Caps of a filled button are drawn in the fill color on the page.
        let edge = if filled && !outline && edges.is_some() {
            page.fg(style.bg)
        } else {
            edge
        };
        let Some(focus) = focus else {
            paint(area, self.label, edges, style, edge, cx);
            return;
        };
        paint_focused(
            cx,
            (area, self.label),
            (style, edge, page),
            edges,
            (focus, filled && !outline),
            &look,
        );
    }

    fn measure(&self, avail: Size) -> Size {
        let w = u16::try_from(width(self.label)).unwrap_or(u16::MAX);
        let w = w.saturating_add(self.size.padding().saturating_mul(2));
        Size::new(w, 1).clamp(avail)
    }
}

/// A button that stays pressed: filled with the primary color when on, outlined when off.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Toggle<'a> {
    label: &'a str,
    on: bool,
    size: ButtonSize,
    state: WidgetState,
    on_surface: Role,
}

impl<'a> Toggle<'a> {
    /// A toggle showing `label`, pressed when `on`.
    #[must_use]
    pub const fn new(label: &'a str, on: bool) -> Self {
        Self {
            label,
            on,
            size: ButtonSize::Medium,
            state: WidgetState::Normal,
            on_surface: Role::Background,
        }
    }

    /// Sets the size.
    #[must_use]
    pub const fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the interaction state.
    #[must_use]
    pub const fn state(mut self, state: WidgetState) -> Self {
        self.state = state;
        self
    }

    /// Names the surface the toggle sits on, [`Role::Background`] by default.
    #[must_use]
    pub const fn on(mut self, role: Role) -> Self {
        self.on_surface = role;
        self
    }

    /// Whether the toggle is on.
    #[must_use]
    pub const fn is_on(&self) -> bool {
        self.on
    }

    /// The cells a click should reach in `area`: all of it, or none when disabled.
    #[must_use]
    pub const fn hit_area(&self, area: Rect) -> Rect {
        if matches!(self.state, WidgetState::Disabled) {
            return Rect::new(area.x, area.y, 0, 0);
        }
        area
    }
}

impl Widget for Toggle<'_> {
    fn control_role(&self) -> Option<lunatui_widgets::AccessibilityRole> {
        Some(lunatui_widgets::AccessibilityRole::Checkbox)
    }

    fn control_checked(&self) -> Option<bool> {
        Some(self.on)
    }

    fn control_name(&self) -> Option<&str> {
        Some(self.label)
    }

    fn control_disabled(&self) -> bool {
        matches!(self.state, WidgetState::Disabled)
    }

    fn render(&self, area: Rect, cx: &mut RenderCx<'_>) {
        let variant = if self.on {
            Variant::Default
        } else {
            Variant::Secondary
        };
        let base = resting(cx, variant, self.on_surface);
        let style = state_style(cx, base, self.state, false, true, self.on_surface);
        paint(area, self.label, None, style, style, cx);
    }

    fn measure(&self, avail: Size) -> Size {
        let w = u16::try_from(width(self.label)).unwrap_or(u16::MAX);
        Size::new(w.saturating_add(self.size.padding().saturating_mul(2)), 1).clamp(avail)
    }
}
