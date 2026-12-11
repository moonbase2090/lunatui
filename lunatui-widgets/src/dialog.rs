// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::borrow::Cow;

use lunatui_core::{Attrs, Rect, Size, Style, clip_display_prefix, width};
use lunatui_runtime::{
    AccessibilityRole, Action, Change, ChangeContext, ChangeReason, ChangeSource, ControlMetadata,
    FocusManager, HitId, Layer, LayerEvent, LayerId, LayerSlot, LayerStack,
};
use lunatui_theme::Token;

use crate::{BorderType, ItemControls, Popup, RenderCx, Widget};

const DEFAULT_WIDTH: u16 = 50;
const SIDE: u16 = 2;
const BUTTON_PAD: u16 = 2;
const BUTTON_GAP: u16 = 2;

/// Which kind of [`Dialog`] is open: what it asks and which controls it has.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogKind {
    /// A message with one button that acknowledges it.
    #[default]
    Alert,
    /// A question with a cancel and a confirm button.
    Confirm,
    /// A question with a one-line text field, a cancel and a confirm button.
    Prompt,
}

impl DialogKind {
    fn order(self) -> &'static [DialogFocus] {
        match self {
            Self::Alert => &[DialogFocus::Confirm],
            Self::Confirm => &[DialogFocus::Cancel, DialogFocus::Confirm],
            Self::Prompt => &[
                DialogFocus::Input,
                DialogFocus::Cancel,
                DialogFocus::Confirm,
            ],
        }
    }

    fn first(self) -> DialogFocus {
        match self {
            Self::Prompt => DialogFocus::Input,
            Self::Alert | Self::Confirm => DialogFocus::Confirm,
        }
    }
}

/// The control inside a [`Dialog`] that has focus, or that a click landed on.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DialogFocus {
    /// The prompt's text field.
    Input,
    /// The cancel button.
    Cancel,
    /// The confirm button, or the alert's only button.
    #[default]
    Confirm,
}

/// How a [`Dialog`] was answered.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogOutcome {
    /// The confirm button, or Enter in the prompt's field.
    Confirmed,
    /// The cancel button, or Esc through the [`LayerStack`].
    Cancelled,
}

/// What [`DialogState`] reports when a dialog closes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DialogClosed {
    outcome: DialogOutcome,
}

impl DialogClosed {
    /// How the dialog was answered.
    #[must_use]
    pub const fn outcome(&self) -> DialogOutcome {
        self.outcome
    }
}

/// One named control of an open [`Dialog`], for an agent. [`Dialog::controls`] registers them
/// with [`ItemControls`] ids `first + index`, so the app turns a request's id into a control with
/// [`from_index`](Self::from_index) and passes it to [`DialogState::act`].
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DialogControl {
    /// The panel itself: role `Dialog`, named by the title, with the kind as its value.
    Panel,
    /// The prompt's text field: role `TextInput`, with the text as its value.
    Field,
    /// The cancel button: role `Button`, named by its label.
    Cancel,
    /// The confirm button, or the alert's only button: role `Button`, named by its label.
    Confirm,
}

impl DialogControl {
    /// The offset of this control's id from the first id given to [`ItemControls::new`].
    #[must_use]
    pub const fn index(self) -> usize {
        match self {
            Self::Panel => 0,
            Self::Field => 1,
            Self::Cancel => 2,
            Self::Confirm => 3,
        }
    }

    /// The control at `index`, as [`index`](Self::index) numbers them.
    #[must_use]
    pub const fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(Self::Panel),
            1 => Some(Self::Field),
            2 => Some(Self::Cancel),
            3 => Some(Self::Confirm),
            _ => None,
        }
    }

    /// The control that holds this focus.
    #[must_use]
    pub const fn from_focus(focus: DialogFocus) -> Self {
        match focus {
            DialogFocus::Input => Self::Field,
            DialogFocus::Cancel => Self::Cancel,
            DialogFocus::Confirm => Self::Confirm,
        }
    }
}

/// What an agent's request did to a [`DialogState`], from [`DialogState::act`].
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DialogAct {
    /// Focus moved to a control of the dialog.
    Moved,
    /// The dialog was answered or dismissed and is closed. Apply the action only for
    /// [`DialogOutcome::Confirmed`].
    Answered(DialogClosed),
    /// The agent replaced the prompt's text and focus is on the field. The app owns the text:
    /// store it and move the caret, as for typed text.
    Text(String),
}

/// Whether a [`Dialog`] is open and which of its controls has focus, kept by the app between
/// frames.
///
/// The dialog is a modal layer in the app's [`LayerStack`]. [`open`](Self::open) pushes it and
/// names the control to give focus back to. While it is open, [`next`](Self::next) and
/// [`previous`](Self::previous) (Tab and Shift+Tab) cycle through the dialog's own controls and
/// never leave it, and a press outside it is dropped. [`activate`](Self::activate) (Enter) and
/// [`click`](Self::click) answer it. Esc belongs to the stack: its
/// [`handle`](LayerStack::handle) closes the dialog, and [`sync`](Self::sync) then reports it as
/// cancelled. However it closes, focus goes back to the opener. Call [`place`](Self::place) each
/// frame with the panel from [`Dialog::area`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DialogState {
    kind: Option<DialogKind>,
    focus: DialogFocus,
    slot: LayerSlot,
}

impl DialogState {
    /// A closed dialog.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            kind: None,
            focus: DialogFocus::Confirm,
            slot: LayerSlot::new(),
        }
    }

    /// Opens a dialog of `kind` above every other layer, focusing the prompt's field or else the
    /// confirm button. `opener`, the control that had focus, gets it back when the dialog closes.
    pub fn open(&mut self, kind: DialogKind, layers: &mut LayerStack, opener: Option<HitId>) {
        let mut layer = Layer::modal(Rect::new(0, 0, 0, 0));
        if let Some(opener) = opener {
            layer = layer.return_focus(opener);
        }
        self.slot.open(layers, layer);
        self.kind = Some(kind);
        self.focus = kind.first();
    }

    /// Whether a dialog is open.
    #[must_use]
    pub const fn is_open(&self) -> bool {
        self.kind.is_some()
    }

    /// The kind of the open dialog.
    #[must_use]
    pub const fn kind(&self) -> Option<DialogKind> {
        self.kind
    }

    /// The dialog's layer while it is open.
    #[must_use]
    pub const fn layer(&self) -> Option<LayerId> {
        self.slot.id()
    }

    /// The control with focus.
    #[must_use]
    pub const fn focus(&self) -> DialogFocus {
        self.focus
    }

    /// Moves focus to `focus` when the open dialog has that control. Returns whether it moved.
    pub fn set_focus(&mut self, focus: DialogFocus) -> bool {
        let has = self.kind.is_some_and(|kind| kind.order().contains(&focus));
        if has {
            self.focus = focus;
        }
        has
    }

    /// Moves focus to the next control, wrapping from the last to the first.
    pub fn next(&mut self) {
        self.step(true);
    }

    /// Moves focus to the previous control, wrapping from the first to the last.
    pub fn previous(&mut self) {
        self.step(false);
    }

    /// Answers with the focused control: cancel cancels, the field and confirm confirm. The
    /// dialog's layer closes and focus goes back to the opener.
    pub fn activate(
        &mut self,
        layers: &mut LayerStack,
        focus: &mut FocusManager,
    ) -> Change<DialogClosed> {
        self.activate_with(layers, focus, ChangeContext::new(ChangeSource::Application))
    }

    /// Answers the dialog after the application's policy permits the complete
    /// close. A veto preserves the dialog, its slot, the stack and focus.
    pub fn activate_with(
        &mut self,
        layers: &mut LayerStack,
        focus: &mut FocusManager,
        mut context: ChangeContext<'_>,
    ) -> Change<DialogClosed> {
        if !self.is_open() {
            return Change::ignored();
        }
        let outcome = match self.focus {
            DialogFocus::Cancel => DialogOutcome::Cancelled,
            DialogFocus::Input | DialogFocus::Confirm => DialogOutcome::Confirmed,
        };
        let reason = answer_reason(outcome);
        context.apply(reason, DialogClosed { outcome }, || {
            self.close(outcome);
            self.slot.close(layers, focus);
        })
    }

    /// Handles a press on `target`, from [`Dialog::control_at`]. A button answers the dialog; the
    /// field takes focus. A press elsewhere (`None`) does nothing.
    pub fn click(
        &mut self,
        target: Option<DialogFocus>,
        layers: &mut LayerStack,
        focus: &mut FocusManager,
    ) -> Change<Option<DialogClosed>> {
        self.click_with(
            target,
            layers,
            focus,
            ChangeContext::new(ChangeSource::Mouse),
        )
    }

    /// Handles a pointer or synthetic press with explicit provenance and policy.
    /// An accepted field press has a `None` answer; refusal has no accepted payload.
    pub fn click_with(
        &mut self,
        target: Option<DialogFocus>,
        layers: &mut LayerStack,
        focus: &mut FocusManager,
        mut context: ChangeContext<'_>,
    ) -> Change<Option<DialogClosed>> {
        let (Some(target), Some(kind)) = (target, self.kind) else {
            return Change::ignored();
        };
        if !kind.order().contains(&target) {
            return Change::ignored();
        }
        let answer = match target {
            DialogFocus::Input => None,
            DialogFocus::Cancel => Some(DialogClosed {
                outcome: DialogOutcome::Cancelled,
            }),
            DialogFocus::Confirm => Some(DialogClosed {
                outcome: DialogOutcome::Confirmed,
            }),
        };
        let reason = answer.map_or(ChangeReason::Navigate, |closed| {
            answer_reason(closed.outcome)
        });
        context.apply(reason, answer, || {
            self.focus = target;
            if let Some(closed) = answer {
                self.close(closed.outcome);
                self.slot.close(layers, focus);
            }
        })
    }

    /// The control with focus, as [`Dialog::controls`] registers it, for the focused id in an
    /// agent snapshot: `first + control.index()`.
    #[must_use]
    pub const fn focused_control(&self) -> Option<DialogControl> {
        if self.kind.is_some() {
            Some(DialogControl::from_focus(self.focus))
        } else {
            None
        }
    }

    /// Applies an agent's request to one named control, with the same results as the gestures a
    /// person uses.
    ///
    /// - `Focus` on the field or a button moves focus there, as Tab does.
    /// - `Activate` on a button answers it as a click does: Cancel cancels, Confirm confirms.
    /// - `Dismiss` on the panel cancels as Esc does. Both close the layer and give focus back to
    ///   the opener.
    /// - `SetValue` on the field of a prompt focuses it and reports the text; the app stores it.
    ///
    /// Anything else, a control this dialog does not have, or a closed dialog is
    /// [`Change::ignored`]. `context` carries the agent's provenance and the app's policy, which
    /// can veto the action before any state changes. A confirm button marked destructive is held
    /// for confirmation by the agent itself, so only a confirmed request reaches here.
    pub fn act(
        &mut self,
        control: DialogControl,
        action: &Action,
        layers: &mut LayerStack,
        focus: &mut FocusManager,
        mut context: ChangeContext<'_>,
    ) -> Change<DialogAct> {
        let Some(kind) = self.kind else {
            return Change::ignored();
        };
        let target = match control {
            DialogControl::Panel => None,
            DialogControl::Field => Some(DialogFocus::Input),
            DialogControl::Cancel => Some(DialogFocus::Cancel),
            DialogControl::Confirm => Some(DialogFocus::Confirm),
        };
        if target.is_some_and(|target| !kind.order().contains(&target)) {
            return Change::ignored();
        }
        let reason = action.reason();
        match (target, action) {
            (None, Action::Dismiss) => {
                let closed = DialogClosed {
                    outcome: DialogOutcome::Cancelled,
                };
                context.apply(reason, DialogAct::Answered(closed), || {
                    self.close(DialogOutcome::Cancelled);
                    self.slot.close(layers, focus);
                })
            }
            (Some(target), Action::Focus) => context.apply(reason, DialogAct::Moved, || {
                self.focus = target;
            }),
            (Some(DialogFocus::Input), Action::SetValue(text)) => {
                context.apply(reason, DialogAct::Text(text.clone()), || {
                    self.focus = DialogFocus::Input;
                })
            }
            (Some(target @ (DialogFocus::Cancel | DialogFocus::Confirm)), Action::Activate) => {
                let outcome = if target == DialogFocus::Cancel {
                    DialogOutcome::Cancelled
                } else {
                    DialogOutcome::Confirmed
                };
                context.apply(
                    answer_reason(outcome),
                    DialogAct::Answered(DialogClosed { outcome }),
                    || {
                        self.focus = target;
                        self.close(outcome);
                        self.slot.close(layers, focus);
                    },
                )
            }
            _ => Change::ignored(),
        }
    }

    /// Reports the dialog as cancelled when the stack closed its layer since the last call, as
    /// Esc does.
    pub fn sync(&mut self, layers: &LayerStack, receipt: &LayerEvent) -> Change<DialogClosed> {
        let Some(details) = self.slot.sync(layers, receipt) else {
            return Change::ignored();
        };
        self.close(DialogOutcome::Cancelled)
            .map_or_else(Change::ignored, |closed| {
                Change::new(closed, details.reason(), details.source())
            })
    }

    /// Records the cells the panel covers this frame, from [`Dialog::area`], so presses inside it
    /// reach its controls.
    pub fn place(&self, layers: &mut LayerStack, panel: Rect) {
        self.slot.place(layers, panel);
    }

    fn step(&mut self, forward: bool) {
        let Some(kind) = self.kind else {
            return;
        };
        let order = kind.order();
        let at = order
            .iter()
            .position(|focus| *focus == self.focus)
            .unwrap_or(0);
        let next = if forward {
            (at + 1) % order.len()
        } else {
            (at + order.len() - 1) % order.len()
        };
        self.focus = order[next];
    }

    fn close(&mut self, outcome: DialogOutcome) -> Option<DialogClosed> {
        self.kind.take()?;
        Some(DialogClosed { outcome })
    }
}

fn answer_reason(outcome: DialogOutcome) -> ChangeReason {
    match outcome {
        DialogOutcome::Confirmed => ChangeReason::Confirm,
        DialogOutcome::Cancelled => ChangeReason::CancelButton,
    }
}

/// A modal dialog: an alert, a confirmation or a one-line prompt, drawn over a faded screen.
///
/// The dialog is a centred [`Popup`]: a titled panel with the message wrapped inside it, the
/// prompt's text field, and its buttons on the bottom row, right aligned with confirm last. The
/// focused control is drawn in `focus.ring`; a [`destructive`](Self::destructive) confirm button
/// uses `fail`. The app keeps the prompt's text and caret and a [`DialogState`], and passes the
/// state to [`state`](Self::state) so the dialog shows its focus.
///
/// The panel is [`width`](Self::width) columns wide (52 by default) and as tall as its content
/// needs, kept inside the area. [`area`](Self::area) and [`control_at`](Self::control_at) give
/// its cells and controls for hit testing. A built dialog draws without allocating.
#[derive(Clone, Debug)]
pub struct Dialog<'a> {
    popup: Popup<Body<'a>>,
    controls: Option<ItemControls>,
}

#[derive(Clone, Debug)]
struct Body<'a> {
    kind: DialogKind,
    message: Cow<'a, str>,
    text: Cow<'a, str>,
    caret: usize,
    placeholder: Cow<'a, str>,
    confirm: Cow<'a, str>,
    cancel: Cow<'a, str>,
    focus: DialogFocus,
    destructive: bool,
    width: u16,
}

impl<'a> Dialog<'a> {
    fn new(kind: DialogKind, title: impl Into<String>, message: impl Into<Cow<'a, str>>) -> Self {
        let body = Body {
            kind,
            message: message.into(),
            text: Cow::Borrowed(""),
            caret: 0,
            placeholder: Cow::Borrowed(""),
            confirm: Cow::Borrowed("OK"),
            cancel: Cow::Borrowed("Cancel"),
            focus: kind.first(),
            destructive: false,
            width: DEFAULT_WIDTH,
        };
        Self {
            popup: Popup::new(body).title(title).backdrop(0.55),
            controls: None,
        }
    }

    /// An alert: `message` and an OK button.
    #[must_use]
    pub fn alert(title: impl Into<String>, message: impl Into<Cow<'a, str>>) -> Self {
        Self::new(DialogKind::Alert, title, message)
    }

    /// A confirmation: `message` with Cancel and OK buttons.
    #[must_use]
    pub fn confirm(title: impl Into<String>, message: impl Into<Cow<'a, str>>) -> Self {
        Self::new(DialogKind::Confirm, title, message)
    }

    /// A prompt: `message`, a field showing `text` with its caret at byte `caret`, and Cancel
    /// and OK buttons.
    #[must_use]
    pub fn prompt(
        title: impl Into<String>,
        message: impl Into<Cow<'a, str>>,
        text: impl Into<Cow<'a, str>>,
        caret: usize,
    ) -> Self {
        let mut dialog = Self::new(DialogKind::Prompt, title, message);
        let body = dialog.popup.content_mut();
        body.text = text.into();
        body.caret = caret;
        dialog
    }

    /// Dimmed text shown in an empty prompt field.
    #[must_use]
    pub fn placeholder(mut self, placeholder: impl Into<Cow<'a, str>>) -> Self {
        self.popup.content_mut().placeholder = placeholder.into();
        self
    }

    /// The confirm button's label, `OK` by default.
    #[must_use]
    pub fn confirm_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.popup.content_mut().confirm = label.into();
        self
    }

    /// The cancel button's label, `Cancel` by default.
    #[must_use]
    pub fn cancel_label(mut self, label: impl Into<Cow<'a, str>>) -> Self {
        self.popup.content_mut().cancel = label.into();
        self
    }

    /// Draws the confirm button in the theme's `fail` color, for actions that destroy work.
    #[must_use]
    pub fn destructive(mut self, destructive: bool) -> Self {
        self.popup.content_mut().destructive = destructive;
        self
    }

    /// Panel width in columns, including the border.
    #[must_use]
    pub fn width(mut self, columns: u16) -> Self {
        self.popup.content_mut().width = columns.saturating_sub(2);
        self
    }

    /// Shows the focus kept in `state`, when its control is one this dialog has.
    #[must_use]
    pub fn state(mut self, state: &DialogState) -> Self {
        let body = self.popup.content_mut();
        if body.kind.order().contains(&state.focus()) {
            body.focus = state.focus();
        }
        self
    }

    /// Border line style.
    #[must_use]
    pub fn border_type(mut self, border_type: BorderType) -> Self {
        self.popup = self.popup.border_type(border_type);
        self
    }

    /// How far the screen behind fades, from `0.0` (not at all) to `1.0`; `0.55` by default.
    #[must_use]
    pub fn backdrop(mut self, alpha: f32) -> Self {
        self.popup = self.popup.backdrop(alpha);
        self
    }

    /// Registers the open dialog as named controls an agent can find: the panel (role `Dialog`,
    /// named by the title, its value the kind), the prompt's field (`TextInput`, named by the
    /// title, its value the text) and each button (`Button`, named by its label). The id of each
    /// is `first + DialogControl::index()`. Give the controls the dialog's
    /// [`layer`](ItemControls::layer). The confirm button is marked destructive with
    /// [`destructive`](Self::destructive), so an agent's request waits for the app's
    /// confirmation. Drawing does not change.
    #[must_use]
    pub const fn controls(mut self, controls: ItemControls) -> Self {
        self.controls = Some(controls);
        self
    }

    /// The kind of dialog.
    #[must_use]
    pub fn kind(&self) -> DialogKind {
        self.popup.content().kind
    }

    /// The cells the panel covers inside `area`.
    #[must_use]
    pub fn area(&self, area: Rect) -> Rect {
        self.popup.area(area)
    }

    /// The control drawn at `(column, row)` inside `area`, for [`DialogState::click`].
    #[must_use]
    pub fn control_at(&self, area: Rect, column: u16, row: u16) -> Option<DialogFocus> {
        let inner = inside(self.area(area));
        let body = self.popup.content();
        let layout = body.layout(inner);
        if layout
            .input
            .is_some_and(|field| contains(field, column, row))
        {
            return Some(DialogFocus::Input);
        }
        body.buttons(layout.buttons)
            .find(|(_, cells)| contains(*cells, column, row))
            .map(|(focus, _)| focus)
    }
}

impl Dialog<'_> {
    fn register(&self, controls: ItemControls, area: Rect, cx: &mut RenderCx<'_>) {
        let panel = self.popup.area(area);
        let body = self.popup.content();
        let title = self
            .popup
            .title_text()
            .filter(|title| !title.trim().is_empty());
        let name = title.unwrap_or("Dialog");
        let kind = match body.kind {
            DialogKind::Alert => "alert",
            DialogKind::Confirm => "confirm",
            DialogKind::Prompt => "prompt",
        };
        let layer = controls.layer;
        if let Some(id) = controls.id(DialogControl::Panel.index()) {
            cx.register_control(Some(id), panel, controls.z, || {
                ControlMetadata::new(name, AccessibilityRole::Dialog)
                    .layer(layer)
                    .value(kind)
            });
        }
        let layout = body.layout(inside(panel));
        let z = controls.z.saturating_add(1);
        if let (Some(field), Some(id)) = (layout.input, controls.id(DialogControl::Field.index())) {
            cx.register_control(Some(id), field, z, || {
                ControlMetadata::new(title.unwrap_or("Answer"), AccessibilityRole::TextInput)
                    .layer(layer)
                    .value(body.text.as_ref())
            });
        }
        for (focus, cells) in body.buttons(layout.buttons) {
            let label = match focus {
                DialogFocus::Cancel => body.cancel.as_ref(),
                DialogFocus::Input | DialogFocus::Confirm => body.confirm.as_ref(),
            };
            let control = DialogControl::from_focus(focus);
            if label.trim().is_empty() || cells.width == 0 || cells.height == 0 {
                continue;
            }
            if let Some(id) = controls.id(control.index()) {
                cx.register_control(Some(id), cells, z, || {
                    ControlMetadata::new(label, AccessibilityRole::Button)
                        .layer(layer)
                        .destructive(body.destructive && focus == DialogFocus::Confirm)
                });
            }
        }
    }
}

impl Widget for Dialog<'_> {
    fn render(&self, area: Rect, cx: &mut RenderCx<'_>) {
        self.popup.render(area, cx);
        if let Some(controls) = self.controls {
            self.register(controls, area, cx);
        }
    }

    fn measure(&self, avail: Size) -> Size {
        avail
    }
}

struct Layout {
    message: Rect,
    input: Option<Rect>,
    buttons: Rect,
}

impl Body<'_> {
    fn message_rows(&self, columns: u16) -> u16 {
        let lines = Wrapped::new(&self.message, columns).count();
        u16::try_from(lines).unwrap_or(u16::MAX)
    }

    fn layout(&self, inner: Rect) -> Layout {
        let columns = inner.width.saturating_sub(2 * SIDE);
        let x = inner.x.saturating_add(SIDE.min(inner.width));
        let rows = self.message_rows(columns);
        let message = Rect::new(x, inner.y.saturating_add(1), columns, rows);
        let below = message.y.saturating_add(rows).saturating_add(1);
        let input =
            matches!(self.kind, DialogKind::Prompt).then(|| Rect::new(x, below, columns, 1));
        let buttons_y = match input {
            Some(field) => field.y.saturating_add(2),
            None => below,
        };
        let bottom = inner.y.saturating_add(inner.height);
        Layout {
            message: Rect::new(
                message.x,
                message.y,
                message.width,
                rows.min(bottom.saturating_sub(message.y)),
            ),
            input: input.filter(|field| field.y < bottom),
            buttons: Rect::new(x, buttons_y, columns, u16::from(buttons_y < bottom)),
        }
    }

    fn buttons(&self, row: Rect) -> impl Iterator<Item = (DialogFocus, Rect)> + '_ {
        let labels = match self.kind {
            DialogKind::Alert => &[DialogFocus::Confirm][..],
            DialogKind::Confirm | DialogKind::Prompt => {
                &[DialogFocus::Cancel, DialogFocus::Confirm]
            }
        };
        let label = move |focus: DialogFocus| match focus {
            DialogFocus::Cancel => self.cancel.as_ref(),
            DialogFocus::Input | DialogFocus::Confirm => self.confirm.as_ref(),
        };
        let size = move |focus: DialogFocus| {
            u16::try_from(width(label(focus)))
                .unwrap_or(u16::MAX)
                .saturating_add(2 * BUTTON_PAD)
        };
        let total = labels
            .iter()
            .map(|focus| size(*focus))
            .fold(0_u16, u16::saturating_add)
            .saturating_add(BUTTON_GAP * u16::try_from(labels.len() - 1).unwrap_or(0));
        let mut x = row
            .x
            .saturating_add(row.width.saturating_sub(total))
            .max(row.x);
        let end = row.x.saturating_add(row.width);
        labels.iter().map(move |focus| {
            let cells = size(*focus).min(end.saturating_sub(x));
            let at = Rect::new(x, row.y, cells, row.height);
            x = x.saturating_add(cells).saturating_add(BUTTON_GAP).min(end);
            (*focus, at)
        })
    }

    fn render_field(&self, field: Rect, cx: &mut RenderCx<'_>) {
        let focused = self.focus == DialogFocus::Input;
        let surface = cx.token(Token::Surface0);
        let line = Style::new().fg(cx.token(Token::TextPrimary)).bg(surface);
        cx.fill(field, line, ' ');
        let text = Rect::new(
            field.x.saturating_add(1.min(field.width)),
            field.y,
            field.width.saturating_sub(2),
            1,
        );
        let accent = if focused {
            cx.token(Token::FocusRing)
        } else {
            cx.token(Token::Accent)
        };
        cx.put_str(field.x, field.y, "▏", line.fg(accent));
        if self.text.is_empty() {
            let dim = line.with_attrs(Attrs::new().set_dim(true));
            cx.put_str(
                text.x,
                text.y,
                clip_display_prefix(&self.placeholder, text.width),
                dim,
            );
        } else {
            let caret = caret_index(&self.text, self.caret);
            let start = scroll_start(&self.text, caret, text.width);
            let shown = clip_display_prefix(&self.text[start..], text.width);
            cx.put_str(text.x, text.y, shown, line);
        }
        if focused && text.width > 0 {
            let caret = caret_index(&self.text, self.caret);
            let start = scroll_start(&self.text, caret, text.width);
            let offset = u16::try_from(width(&self.text[start..caret])).unwrap_or(u16::MAX);
            let at = text.x.saturating_add(offset);
            if at < text.x.saturating_add(text.width) {
                let shown = if self.text.is_empty() {
                    self.placeholder.as_ref()
                } else {
                    &self.text[caret..]
                };
                let under = shown.chars().next().unwrap_or(' ');
                let inverted = Style::new().fg(surface).bg(cx.token(Token::FocusRing));
                cx.put_str(at, text.y, under.encode_utf8(&mut [0; 4]), inverted);
            }
        }
    }

    fn render_button(&self, focus: DialogFocus, cells: Rect, cx: &mut RenderCx<'_>) {
        if cells.width == 0 || cells.height == 0 {
            return;
        }
        let danger = self.destructive && focus == DialogFocus::Confirm;
        let tone = if danger {
            cx.token(Token::Fail)
        } else {
            cx.token(Token::FocusRing)
        };
        let surface = cx.token(Token::Surface0);
        let style = if self.focus == focus {
            Style::new()
                .fg(surface)
                .bg(tone)
                .with_attrs(Attrs::new().set_bold(true))
        } else if danger {
            Style::new().fg(tone).bg(surface)
        } else {
            Style::new().fg(cx.token(Token::TextPrimary)).bg(surface)
        };
        cx.fill(cells, style, ' ');
        let label = match focus {
            DialogFocus::Cancel => self.cancel.as_ref(),
            DialogFocus::Input | DialogFocus::Confirm => self.confirm.as_ref(),
        };
        let room = cells.width.saturating_sub(2 * BUTTON_PAD);
        cx.put_str(
            cells.x.saturating_add(BUTTON_PAD.min(cells.width)),
            cells.y,
            clip_display_prefix(label, room),
            style,
        );
    }
}

impl Widget for Body<'_> {
    fn render(&self, area: Rect, cx: &mut RenderCx<'_>) {
        let panel = Style::new()
            .fg(cx.token(Token::TextPrimary))
            .bg(cx.token(Token::Surface1));
        let layout = self.layout(area);
        let message = layout.message;
        for (row, line) in Wrapped::new(&self.message, message.width)
            .take(usize::from(message.height))
            .enumerate()
        {
            let y = message
                .y
                .saturating_add(u16::try_from(row).unwrap_or(u16::MAX));
            cx.put_str(
                message.x,
                y,
                clip_display_prefix(line, message.width),
                panel,
            );
        }
        if let Some(field) = layout.input {
            self.render_field(field, cx);
        }
        for (focus, cells) in self.buttons(layout.buttons) {
            self.render_button(focus, cells, cx);
        }
    }

    fn measure(&self, avail: Size) -> Size {
        let columns = self.width.min(avail.width);
        let rows = self.message_rows(columns.saturating_sub(2 * SIDE));
        let field = if matches!(self.kind, DialogKind::Prompt) {
            2
        } else {
            0
        };
        Size::new(columns, rows.saturating_add(field).saturating_add(4))
    }
}

fn inside(panel: Rect) -> Rect {
    Rect::new(
        panel.x.saturating_add(1),
        panel.y.saturating_add(1),
        panel.width.saturating_sub(2),
        panel.height.saturating_sub(2),
    )
}

fn contains(area: Rect, column: u16, row: u16) -> bool {
    column >= area.x && column - area.x < area.width && row >= area.y && row - area.y < area.height
}

fn caret_index(text: &str, caret: usize) -> usize {
    let mut index = caret.min(text.len());
    while !text.is_char_boundary(index) {
        index -= 1;
    }
    index
}

fn scroll_start(text: &str, caret: usize, columns: u16) -> usize {
    let room = usize::from(columns.max(1)) - 1;
    let mut start = 0;
    let mut chars = text[..caret].char_indices();
    while width(&text[start..caret]) > room {
        match chars.next() {
            Some((_, ch)) => start += ch.len_utf8(),
            None => break,
        }
    }
    start
}

struct Wrapped<'t> {
    rest: &'t str,
    columns: u16,
    done: bool,
}

impl<'t> Wrapped<'t> {
    fn new(text: &'t str, columns: u16) -> Self {
        Self {
            rest: text,
            columns,
            done: columns == 0 || text.is_empty(),
        }
    }
}

impl<'t> Iterator for Wrapped<'t> {
    type Item = &'t str;

    fn next(&mut self) -> Option<&'t str> {
        if self.done {
            return None;
        }
        let (paragraph, after) = match self.rest.find('\n') {
            Some(at) => (&self.rest[..at], Some(&self.rest[at + 1..])),
            None => (self.rest, None),
        };
        let max = usize::from(self.columns);
        let mut end = 0;
        let mut taken = 0;
        for (at, word) in paragraph.split(' ').scan(0, |at, word| {
            let start = *at;
            *at += word.len() + 1;
            Some((start, word))
        }) {
            let word_end = at + word.len();
            let wanted = width(&paragraph[..word_end]);
            if wanted <= max {
                end = word_end;
                taken = at + word.len();
                continue;
            }
            if end == 0 {
                let cut = clip_display_prefix(paragraph, self.columns).len().max(
                    paragraph
                        .chars()
                        .next()
                        .map_or(paragraph.len(), char::len_utf8),
                );
                self.rest = &self.rest[cut..];
                return Some(&paragraph[..cut]);
            }
            let line = paragraph[..end].trim_end();
            let next = paragraph[taken..].trim_start_matches(' ');
            let skipped = paragraph.len() - next.len();
            self.rest = &self.rest[skipped..];
            return Some(line);
        }
        match after {
            Some(after) => self.rest = after,
            None => self.done = true,
        }
        Some(paragraph.trim_end())
    }
}
