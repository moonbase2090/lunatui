// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use core::num::NonZeroU32;

use lumen_vector_wire::{
    Action, Cap, CellRect, Draw, El, Frame, Join, MAX_SIDE_PX, ONE_PX, Paint, Place, Pt, Put, Rule,
    Stop, Stroke, encode_frame_envelope,
};
use lunatui_core::{Color, Rect};
use lunatui_image::VectorPackets;
use lunatui_widgets::RenderCx;

pub(crate) fn draw(
    cx: &mut RenderCx<'_>,
    area: Rect,
    alt: &str,
    mut ops: impl FnMut(u16, u16) -> Option<Vec<Draw>>,
) -> bool {
    cx.draw_vector(area, None, |size, id| {
        let width = u16::try_from(size.width()).ok()?;
        let height = u16::try_from(size.height()).ok()?;
        if width > MAX_SIDE_PX || height > MAX_SIDE_PX {
            return None;
        }
        packets(id, area, (width, height), alt, ops(width, height)?)
    })
}

fn packets(
    id: NonZeroU32,
    area: Rect,
    size_px: (u16, u16),
    alt: &str,
    ops: Vec<Draw>,
) -> Option<VectorPackets> {
    let id = id.get();
    let put = Frame {
        id,
        action: Action::Put(Put {
            place: Place::Grid,
            cells: CellRect {
                col: area.x,
                row: area.y,
                cols: area.width,
                rows: area.height,
            },
            size_px,
            alt: alt.to_owned(),
            ops,
        }),
    };
    let delete = Frame {
        id,
        action: Action::Delete,
    };
    Some(VectorPackets {
        put: encode_frame_envelope(&put).ok()?,
        delete: encode_frame_envelope(&delete).ok()?,
    })
}

pub(crate) fn solid(color: Color) -> Option<Paint> {
    Some(Paint::Solid(rgba(color)?))
}

pub(crate) fn gradient(p0: Pt, p1: Pt, mut color: impl FnMut(f32) -> Color) -> Option<Paint> {
    let stops: Option<Vec<_>> = [0, 21_845, 43_690, u16::MAX]
        .into_iter()
        .map(|offset| {
            Some(Stop {
                offset,
                rgba: rgba(color(f32::from(offset) / f32::from(u16::MAX)))?,
            })
        })
        .collect();
    Some(Paint::Linear {
        p0,
        p1,
        stops: stops?,
    })
}

fn rgba(color: Color) -> Option<[u8; 4]> {
    let Color::Rgb(red, green, blue) = color else {
        return None;
    };
    Some([red, green, blue, 255])
}

pub(crate) fn point(x: f64, y: f64) -> Pt {
    Pt {
        x: fixed(x),
        y: fixed(y),
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "drawings fit a wire-sized pixel rectangle and positions are rounded to 24.8"
)]
fn fixed(pixel: f64) -> i32 {
    (pixel * f64::from(ONE_PX)).round() as i32
}

pub(crate) fn fill(path: Vec<El>, paint: Paint) -> Draw {
    Draw::Fill {
        path,
        rule: Rule::NonZero,
        paint,
    }
}

pub(crate) fn rect(left: f64, right: f64, height: f64, paint: Paint) -> Draw {
    fill(
        vec![
            El::Move(point(left, 0.0)),
            El::Line(point(right, 0.0)),
            El::Line(point(right, height)),
            El::Line(point(left, height)),
            El::Close,
        ],
        paint,
    )
}

pub(crate) fn series(width: u16, height: u16, mut level: impl FnMut(f64) -> f64) -> Vec<El> {
    // 2,048 points leave room in one packet for the same outline as both a fill and a stroke.
    let steps = width.clamp(2, 2_048);
    (0..steps)
        .map(|index| {
            let across = f64::from(index) / f64::from(steps - 1);
            let x = 0.5 + across * f64::from(width.saturating_sub(1));
            let y = 0.5 + (1.0 - level(across).clamp(0.0, 1.0)) * f64::from(height - 1);
            if index == 0 {
                El::Move(point(x, y))
            } else {
                El::Line(point(x, y))
            }
        })
        .collect()
}

pub(crate) fn stroke(path: Vec<El>, paint: Paint) -> Draw {
    Draw::Stroke {
        path,
        stroke: Stroke {
            width: ONE_PX,
            join: Join::Round,
            cap: Cap::Round,
            miter_limit: 4 * ONE_PX,
        },
        paint,
    }
}
