// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Color, Rect, Style};
use lunatui_image::vector::{Draw, find_capabilities, probe_query};
pub(crate) use lunatui_image::vector::{fill, gradient, point, rect, series, solid, stroke};
use lunatui_runtime::VectorProbe;
use lunatui_widgets::RenderCx;

/// Returns the built-in vector capability probe.
#[must_use]
pub fn vector_probe() -> Option<VectorProbe> {
    Some(VectorProbe {
        query: probe_query()?,
        reply: find_capabilities,
    })
}

pub(crate) fn draw(
    cx: &mut RenderCx<'_>,
    area: Rect,
    alt: &str,
    ground: Color,
    ops: impl FnMut(u16, u16) -> Option<Vec<Draw>>,
) -> bool {
    let drawn = lunatui_widgets::vector::draw(cx, area, None, alt, ground, ops);
    if drawn {
        cx.fill(area, Style::new(), ' ');
    }
    drawn
}
