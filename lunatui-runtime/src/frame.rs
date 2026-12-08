// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{ClusterTable, Grid};
use lunatui_image::ImageSink;

use crate::{ChartRenderConfig, RenderMode};

/// Buffers and pixel image sink for one app render pass.
pub struct RenderFrame<'a> {
    grid: &'a mut Grid,
    clusters: &'a mut ClusterTable,
    images: &'a mut dyn ImageSink,
    mode: RenderMode,
    charts: ChartRenderConfig,
}

impl<'a> RenderFrame<'a> {
    pub(crate) fn new(
        grid: &'a mut Grid,
        clusters: &'a mut ClusterTable,
        images: &'a mut dyn ImageSink,
        mode: RenderMode,
        charts: ChartRenderConfig,
    ) -> Self {
        Self {
            grid,
            clusters,
            images,
            mode,
            charts,
        }
    }

    /// How this frame is drawn. A backend that shows cells only always gives [`RenderMode::Cell`].
    #[must_use]
    pub const fn mode(&self) -> RenderMode {
        self.mode
    }

    /// The session's chart mode preference and detected terminal capabilities.
    #[must_use]
    pub const fn chart_render_config(&self) -> ChartRenderConfig {
        self.charts
    }

    /// Borrows the cell buffers and image sink so cell and pixel output use
    /// geometry from the same widget render pass.
    pub fn parts(&mut self) -> (&mut Grid, &mut ClusterTable, &mut dyn ImageSink) {
        (self.grid, self.clusters, self.images)
    }
}
