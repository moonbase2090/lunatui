// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{ClusterTable, Color, Grid, Rect};
use lunatui_term::{Event, KeyCode, Modifiers};
use std::ops::Range;

#[cfg(feature = "image-presenter")]
use crate::frame::RenderFrame;

/// Whether the host loop should keep running.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlFlow {
    /// Continue processing input and rendering.
    Continue,
    /// Exit after the current frame is presented.
    Break,
}

/// Supplies the vector wire codec for the terminal's startup capability exchange.
pub struct VectorProbe {
    /// The complete, terminated capability query.
    pub query: Vec<u8>,
    /// Finds a valid capability reply inside input while preserving unrelated bytes.
    pub reply: fn(&[u8]) -> Option<Range<usize>>,
}

/// Application state and rendering for [`run`](crate::run::run).
pub trait App {
    /// Handle one input event. Return [`ControlFlow::Break`] to quit (for example on `q`).
    fn update(&mut self, event: &Event) -> ControlFlow;

    /// Provides the built-in vector capability query when image presentation is enabled.
    /// Without a successful reply, charts retain their existing fallback.
    fn vector_probe(&self) -> Option<VectorProbe> {
        #[cfg(feature = "image-presenter")]
        {
            Some(VectorProbe {
                query: lunatui_image::vector::probe_query()?,
                reply: lunatui_image::vector::find_capabilities,
            })
        }
        #[cfg(not(feature = "image-presenter"))]
        None
    }

    /// Polls external data at the cadence set by
    /// [`RunOptions::poll_interval`](crate::RunOptions::poll_interval).
    /// Return true when the data change needs a new frame.
    fn poll(&mut self) -> bool {
        false
    }

    /// Draw the current UI into `grid` for `area`.
    fn render(&mut self, grid: &mut Grid, area: Rect, clusters: &mut ClusterTable);

    /// Draws one frame with access to the optional image presenter.
    ///
    /// The default keeps existing applications source-compatible. Override
    /// this when widgets should send pixel images through the runtime.
    #[cfg(feature = "image-presenter")]
    fn render_frame(&mut self, frame: &mut RenderFrame<'_>, area: Rect) {
        let (grid, clusters, _) = frame.parts();
        self.render(grid, area, clusters);
    }

    /// When true, [`run`](crate::run::run) schedules timer-driven frames until this returns false.
    fn needs_animation_frames(&self) -> bool {
        false
    }

    /// When set, [`run`](crate::run::run) resolves [`Color::Token`] through this palette at encode time.
    fn token_palette(&self) -> Option<&[Color]> {
        None
    }
}

/// Returns true when `event` is a plain `q` press (quit).
#[must_use]
pub fn is_quit(event: &Event) -> bool {
    matches!(
        event,
        Event::Key(key) if key.code == KeyCode::Char('q') && key.modifiers == Modifiers::new()
    )
}

#[cfg(test)]
mod tests {
    use lunatui_term::{Event, KeyCode, KeyEvent};

    use super::is_quit;

    #[test]
    fn is_quit_matches_plain_q() {
        assert!(is_quit(&Event::Key(KeyEvent::press(KeyCode::Char('q')))));
        assert!(!is_quit(&Event::Key(KeyEvent::press(KeyCode::Char('x')))));
    }
}
