// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

#[cfg(feature = "app")]
mod agent;
#[cfg(feature = "app")]
mod app;
#[cfg(feature = "app")]
mod change;
mod chart_mode;
#[cfg(feature = "effects")]
/// Composable cell effects: fade, dissolve, sweep, slide and HSL shift.
///
/// An [`effect::Effect`] is a pure function of elapsed time. Render the widgets into a
/// grid as usual, then call [`effect::Effect::render`] with the time since the effect
/// started. The same elapsed time always produces the same cells, so frames are
/// reproducible and a golden diff is exact. Combinators run effects in
/// [`effect::Effect::sequence`] or [`effect::Effect::parallel`].
///
/// Every leaf has a strength that runs from 0 (the grid untouched) to 1 (fully
/// applied) along its delay, duration and easing. [`effect::Effect::reversed`] flips
/// the strength, which turns a fade-out into a fade-in. Colors blend in `OKLab`. A
/// cell is rewritten only while the strength is above zero, so theme tokens and
/// the focus and disabled colors a widget chose survive until an effect needs
/// their RGB value.
pub mod effect;
#[cfg(feature = "app")]
mod focus;
#[cfg(feature = "image-presenter")]
mod frame;
#[cfg(feature = "app")]
mod hit;
mod input;
#[cfg(feature = "app")]
mod interact;
/// Command registry for keyboard shortcuts. The shortcut overlay and command palette render from it.
#[cfg(feature = "keymap")]
pub mod keymap;
#[cfg(feature = "app")]
mod layer;
mod mode;
#[cfg(all(feature = "app", any(unix, windows)))]
mod options;
#[cfg(all(feature = "app", any(unix, windows)))]
mod run;
mod sched;

#[cfg(feature = "app")]
pub use agent::{
    Act, ActError, ActWith, Action, ActionKind, Agent, AgentControl, AwaitingConfirmation,
    CONTROL_QUERY_LIMIT, ConfirmId, ControlChange, ControlQuery, ControlQueryResult, ControlState,
    ControlValue, Permission, PlanId, PlanStatus, Request, Selector, Snapshot, Source, Step,
    Subscription, Ticket,
};
#[cfg(feature = "app")]
pub use app::{App, ControlFlow, is_quit};
#[cfg(feature = "app")]
pub use change::{Change, ChangeContext, ChangeDetails, ChangeReason, ChangeSource};
pub use chart_mode::{ChartCapabilities, ChartRenderConfig, ChartRenderMode, ChartRenderState};
#[cfg(feature = "app")]
pub use focus::{FocusDirection, FocusGroup, FocusManager};
#[cfg(feature = "image-presenter")]
pub use frame::RenderFrame;
#[cfg(feature = "app")]
pub use hit::{
    AccessibilityRole, AmbiguousControl, Control, ControlMetadata, ControlRange, HitId, HitMap,
    HitPoint, ScrollPosition,
};
pub use input::Input;
#[cfg(feature = "app")]
pub use interact::{
    Dismissal, Handle, Orientation, Outcome, RovingFocus, Selection, SelectionMode,
    TYPEAHEAD_TIMEOUT, Typeahead, Typed, starts_with_ignoring_case,
};
#[cfg(feature = "app")]
pub use layer::{Layer, LayerEvent, LayerId, LayerSlot, LayerStack, PressRoute};
/// Frame clock, easing, retargetable values, staggers, gradients and wipes.
pub use lunatui_motion as motion;
pub use lunatui_motion::{
    Clock, DampedSpring, EMPHASIS, Ease, FramePacer, MAX_DURATION, MICRO, MotionPolicy, STANDARD,
    Spring, Transition, Tween,
};
pub use mode::{Capabilities, GraphiteCaps, ModePolicy, RenderMode};
#[cfg(all(feature = "app", any(unix, windows)))]
pub use options::RunOptions;
#[cfg(all(feature = "app", any(unix, windows)))]
pub use run::{render_once, run};
pub use sched::{SchedulePoll, Scheduler, State};
