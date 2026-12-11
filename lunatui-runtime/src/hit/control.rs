// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::fmt;

use lunatui_core::Rect;

use crate::{ChangeDetails, ChartRenderState, LayerId};

use super::HitId;

/// Semantic role of an interactive control.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AccessibilityRole {
    /// An action.
    Button,
    /// One tab in a tab strip.
    Tab,
    /// One selectable list item.
    ListItem,
    /// An editable text control.
    TextInput,
    /// An on/off control.
    Checkbox,
    /// One choice in a mutually exclusive group.
    RadioButton,
    /// A control that adjusts a value along a range.
    Slider,
    /// An indicator of progress through a range.
    ProgressBar,
    /// A closed list of options that opens to choose one.
    ComboBox,
    /// One entry of a menu bar or a menu panel, a leaf or a group that opens a submenu.
    MenuItem,
    /// A header that opens or closes a section of content, such as an accordion header.
    Disclosure,
    /// A field of removable tags with a text box that adds the next one.
    TagInput,
    /// A month of days with one date selected.
    Calendar,
    /// Read-only text, such as a large figure or the title of a block.
    Text,
    /// A bounded reading with no input, such as a gauge. Its [`ControlRange`] says where it stands.
    Meter,
    /// A scrollable run of read-only lines, such as a log. Its [`ScrollPosition`] says what shows.
    Log,
    /// Rows and columns of read-only cells that scroll. Its [`ScrollPosition`] says what shows.
    Table,
    /// A scrollable list whose rows are [`ListItem`](Self::ListItem) controls. Its
    /// [`ScrollPosition`] says which rows show.
    List,
    /// A scrollable tree whose rows are [`ListItem`](Self::ListItem) controls. Its
    /// [`ScrollPosition`] says which rows show, and its checked state says whether every branch
    /// is open.
    Tree,
    /// A menu bar and its dropdown panels, whose items are [`MenuItem`](Self::MenuItem)
    /// controls. Its checked state says whether the menu is open and its value is the open path.
    Menu,
    /// A column header of a table. Its value is the column's width in cells, its checked state
    /// is the sort direction (`true` ascending, `false` descending, none when unsorted) and it is
    /// marked selected while the table is sorted by it.
    ColumnHeader,
    /// One pane of a split. Its checked state says whether it is the zoomed pane, `Toggle` zooms it
    /// or leaves zoom, and `Close` removes it. Its area is the cells the pane covers.
    Pane,
    /// The divider between two panes. Its range is the first pane's share in thousandths, and
    /// `Resize` moves it by cells.
    Splitter,
    /// A drawing of data, such as a sparkline, a line or bar chart or a pie chart. Inside a
    /// named control its value is the data as text, and its [`ControlRange`], when it has one,
    /// is the scale drawn. Registered with its render-mode state, as a named control is, it
    /// reports its requested, effective and supported drawing modes and takes
    /// `SetChartRenderMode`.
    Chart,
    /// A matrix of readings with one selected cell. Its value names the selected cell as
    /// `row,column`, and `SetValue` with the same text selects a cell.
    Heatmap,
    /// A modal panel that asks the person something, such as an alert, a confirmation or a
    /// prompt. Its value names the kind (`alert`, `confirm` or `prompt`). `Dismiss` closes it as
    /// Escape does. The buttons and the prompt's field are separate controls on the same layer.
    Dialog,
    /// A floating panel that can move and return to its initial placement.
    Popup,
    /// A panel anchored to a control. `Dismiss` closes it.
    Popover,
    /// A displayed message that can be dismissed.
    Toast,
    /// An entry in notification history. Its checked state reports whether it has been read.
    Notification,
}

impl AccessibilityRole {
    pub(crate) const fn wire_name(self) -> &'static str {
        match self {
            Self::Button => "button",
            Self::Tab => "tab",
            Self::ListItem => "list_item",
            Self::TextInput => "text_input",
            Self::Checkbox => "checkbox",
            Self::RadioButton => "radio_button",
            Self::Slider => "slider",
            Self::ProgressBar => "progress_bar",
            Self::ComboBox => "combo_box",
            Self::MenuItem => "menu_item",
            Self::Disclosure => "disclosure",
            Self::TagInput => "tag_input",
            Self::Calendar => "calendar",
            Self::Text => "text",
            Self::Meter => "meter",
            Self::Log => "log",
            Self::Table => "table",
            Self::List => "list",
            Self::Tree => "tree",
            Self::Menu => "menu",
            Self::ColumnHeader => "column_header",
            Self::Pane => "pane",
            Self::Splitter => "splitter",
            Self::Chart => "chart",
            Self::Heatmap => "heatmap",
            Self::Dialog => "dialog",
            Self::Popup => "popup",
            Self::Popover => "popover",
            Self::Toast => "toast",
            Self::Notification => "notification",
        }
    }
}

/// A reading between two bounds, in whatever whole units the control uses, such as percent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ControlRange {
    /// The lowest reading.
    pub min: i64,
    /// The highest reading, never below `min`.
    pub max: i64,
    /// The current reading, within `min..=max`.
    pub now: i64,
}

impl ControlRange {
    /// A reading of `now` between `min` and `max`. A `max` below `min` becomes `min`, and `now`
    /// is held within the bounds.
    #[must_use]
    pub const fn new(min: i64, max: i64, now: i64) -> Self {
        let max = if max < min { min } else { max };
        let now = if now < min {
            min
        } else if now > max {
            max
        } else {
            now
        };
        Self { min, max, now }
    }
}

/// Which part of its content a scrollable control shows, counted in rows or items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ScrollPosition {
    /// The first row shown.
    pub offset: usize,
    /// How many rows fit in view.
    pub visible: usize,
    /// How many rows the content has.
    pub total: usize,
}

impl ScrollPosition {
    /// A view of `visible` rows starting at `offset` in `total`. The offset is held to the last
    /// position that still fills the view.
    #[must_use]
    pub const fn new(offset: usize, visible: usize, total: usize) -> Self {
        let last = total.saturating_sub(visible);
        let offset = if offset > last { last } else { offset };
        Self {
            offset,
            visible,
            total,
        }
    }

    /// The view moved by `rows`, down when positive, and stopped at either end.
    #[must_use]
    pub const fn scrolled(self, rows: isize) -> Self {
        let offset = if rows < 0 {
            self.offset.saturating_sub(rows.unsigned_abs())
        } else {
            self.offset.saturating_add(rows.unsigned_abs())
        };
        Self::new(offset, self.visible, self.total)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Consequence {
    Ordinary,
    Destructive,
}

/// A control's public identity and availability.
///
/// The optional value, checked, selected and invalid facets are for
/// [`crate::Agent`] only. The accessibility export never writes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ControlMetadata {
    name: String,
    role: AccessibilityRole,
    disabled: bool,
    layer: Option<LayerId>,
    value: Option<String>,
    checked: Option<bool>,
    selected: bool,
    invalid: bool,
    shortcut: Option<String>,
    mnemonic: Option<char>,
    consequence: Consequence,
    change: Option<ChangeDetails>,
    range: Option<ControlRange>,
    scroll: Option<ScrollPosition>,
    chart_render_mode: Option<ChartRenderState>,
}

impl ControlMetadata {
    /// Names an enabled control on the base layer.
    ///
    /// # Panics
    ///
    /// Panics if `name` is empty or only whitespace. Supply a visible label or
    /// an explicit accessible name, never the current input value.
    #[must_use]
    pub fn new(name: impl Into<String>, role: AccessibilityRole) -> Self {
        let name = name.into();
        assert!(!name.trim().is_empty(), "controls require a nonempty name");
        Self {
            name,
            role,
            disabled: false,
            layer: None,
            value: None,
            checked: None,
            selected: false,
            invalid: false,
            shortcut: None,
            mnemonic: None,
            consequence: Consequence::Ordinary,
            change: None,
            range: None,
            scroll: None,
            chart_render_mode: None,
        }
    }

    /// Where a bounded reading stands. For [`crate::Agent`] only; the accessibility export never
    /// writes it.
    #[must_use]
    pub const fn range(mut self, range: ControlRange) -> Self {
        self.range = Some(range);
        self
    }

    /// Which rows a scrollable control shows. For [`crate::Agent`] only; the accessibility
    /// export never writes it.
    #[must_use]
    pub const fn scroll(mut self, scroll: ScrollPosition) -> Self {
        self.scroll = Some(scroll);
        self
    }

    /// The current value an agent may read, such as the text in an input or the chosen option.
    /// It is never part of the accessibility export. Skip it for secrets.
    #[must_use]
    pub fn value(mut self, value: impl Into<String>) -> Self {
        self.value = Some(value.into());
        self
    }

    /// Whether an on/off control is on.
    #[must_use]
    pub const fn checked(mut self, checked: Option<bool>) -> Self {
        self.checked = checked;
        self
    }

    /// Whether this item is the chosen one in its group.
    #[must_use]
    pub const fn selected(mut self, selected: bool) -> Self {
        self.selected = selected;
        self
    }

    /// How a person reaches this control from the keyboard, as shown to them, such as `Ctrl+S`.
    /// For [`crate::Agent`] only; the accessibility export never writes it.
    #[must_use]
    pub fn shortcut(mut self, shortcut: impl Into<String>) -> Self {
        self.shortcut = Some(shortcut.into());
        self
    }

    /// The letter that chooses this control while its menu is open, as underlined for a person.
    /// For [`crate::Agent`] only; the accessibility export never writes it.
    #[must_use]
    pub const fn mnemonic(mut self, mnemonic: Option<char>) -> Self {
        self.mnemonic = mnemonic;
        self
    }

    /// Whether the control shows a validation error.
    #[must_use]
    pub const fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Whether acting on the control destroys work, such as a Delete or Discard button. An agent
    /// sees the mark in its snapshot, and by default [`crate::Agent::act`] holds a request that
    /// would change such a control until the application confirms it; see
    /// [`crate::Permission`]. For an agent only; the accessibility export never writes it.
    #[must_use]
    pub const fn destructive(mut self, destructive: bool) -> Self {
        self.consequence = if destructive {
            Consequence::Destructive
        } else {
            Consequence::Ordinary
        };
        self
    }

    /// Whether the control is unavailable for activation.
    #[must_use]
    pub const fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// The owning overlay layer, or `None` for the base layer.
    #[must_use]
    pub const fn layer(mut self, layer: Option<LayerId>) -> Self {
        self.layer = layer;
        self
    }

    /// The change the application applied to this control since the last frame, as its
    /// [`Change`](crate::Change) reported it. An agent [`Subscription`](crate::Subscription)
    /// reports its reason and source with the control's new value. For an agent only.
    #[must_use]
    pub const fn changed(mut self, details: ChangeDetails) -> Self {
        self.change = Some(details);
        self
    }

    /// Reports the chart's drawing mode and exposes its mode-setting action to agents.
    #[must_use]
    pub const fn chart_render_mode(mut self, mode: ChartRenderState) -> Self {
        self.chart_render_mode = Some(mode);
        self
    }

    pub(super) fn record(&self, id: HitId, area: Rect, z: u16) -> Control<'_> {
        Control {
            id,
            area,
            z,
            name: &self.name,
            role: self.role,
            disabled: self.disabled,
            layer: self.layer,
            value: self.value.as_deref(),
            checked: self.checked,
            selected: self.selected,
            invalid: self.invalid,
            shortcut: self.shortcut.as_deref(),
            mnemonic: self.mnemonic,
            consequence: self.consequence,
            change: self.change,
            range: self.range,
            scroll: self.scroll,
            chart_render_mode: self.chart_render_mode,
        }
    }
}

/// One named control in the current frame. Focus is determined by comparing
/// `id` with [`crate::FocusManager::focused`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct Control<'a> {
    /// Application-defined identity.
    pub id: HitId,
    /// The rendered control's terminal-cell rectangle.
    pub area: Rect,
    /// Exact depth supplied at registration.
    pub z: u16,
    /// Accessible name, independent of its input value.
    pub name: &'a str,
    /// Semantic control role.
    pub role: AccessibilityRole,
    /// Whether activation is disabled.
    pub disabled: bool,
    /// Owning overlay, or the base layer.
    pub layer: Option<LayerId>,
    /// The value an agent may read. Never exported as accessibility JSON.
    pub value: Option<&'a str>,
    /// Whether an on/off control is on.
    pub checked: Option<bool>,
    /// Whether this item is the chosen one in its group.
    pub selected: bool,
    /// Whether the control shows a validation error.
    pub invalid: bool,
    /// The keyboard shortcut a person sees for this control. For an agent only.
    pub shortcut: Option<&'a str>,
    /// The mnemonic letter of this control. For an agent only.
    pub mnemonic: Option<char>,
    consequence: Consequence,
    /// The change the application recorded for this frame with [`ControlMetadata::changed`].
    pub change: Option<ChangeDetails>,
    /// Where a bounded reading stands. For an agent only.
    pub range: Option<ControlRange>,
    /// Which rows a scrollable control shows. For an agent only.
    pub scroll: Option<ScrollPosition>,
    /// The chart's available, requested and selected drawing modes. For an agent only.
    pub chart_render_mode: Option<ChartRenderState>,
}

impl Control<'_> {
    /// Whether acting on the control destroys work, as marked with
    /// [`ControlMetadata::destructive`]. For an agent only.
    #[must_use]
    pub const fn is_destructive(&self) -> bool {
        matches!(self.consequence, Consequence::Destructive)
    }
}

/// More than one control matched the same role, name and layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct AmbiguousControl {
    /// Number of matching records.
    pub matches: usize,
}

impl fmt::Display for AmbiguousControl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "control selector is ambiguous: {} matches", self.matches)
    }
}

impl std::error::Error for AmbiguousControl {}
