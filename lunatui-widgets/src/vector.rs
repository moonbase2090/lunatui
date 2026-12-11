// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Color, Rect};
use lunatui_image::vector::{Draw, MAX_SIDE_PX, packets, rect, solid};
use lunatui_runtime::ChartRenderMode;

use crate::RenderCx;

/// Submits a vector drawing using the chart mode selected for this frame.
/// Returns false when the presenter cannot draw it.
pub fn draw(
    cx: &mut RenderCx<'_>,
    area: Rect,
    requested: Option<ChartRenderMode>,
    alt: &str,
    ground: Color,
    mut ops: impl FnMut(u16, u16) -> Option<Vec<Draw>>,
) -> bool {
    cx.draw_vector(area, requested, |size, id| {
        let width = u16::try_from(size.width()).ok()?;
        let height = u16::try_from(size.height()).ok()?;
        if width > MAX_SIDE_PX || height > MAX_SIDE_PX {
            return None;
        }
        let mut ops = ops(width, height)?;
        if ground != Color::Default {
            let background = rect(0.0, f64::from(width), f64::from(height), solid(ground)?);
            ops.insert(0, background);
        }
        packets(id, area, (width, height), alt, ops)
    })
}
