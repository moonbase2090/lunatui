// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use core::{num::NonZeroU32, ops::Range};

use lumen_vector_wire::{
    Action, Cap, Capabilities, CellRect, Frame, Join, Place, Put, Rule, Scan, Stop, Stroke,
    decode_capabilities, encode_frame_envelope, scan_envelope,
};
pub use lumen_vector_wire::{Draw, El, MAX_ELEMENTS, MAX_SIDE_PX, ONE_PX, Paint, Pt};
use lunatui_core::{Color, Rect};

use crate::VectorPackets;

/// Encodes the terminated Lumen vector capability query.
#[must_use]
pub fn probe_query() -> Option<Vec<u8>> {
    const APC_TERMINATOR: &[u8] = b"\x1b\\";
    let mut query = encode_frame_envelope(&Frame {
        id: 0,
        action: Action::Query,
    })
    .ok()?;
    query.extend_from_slice(APC_TERMINATOR);
    Some(query)
}

/// Locates a supported capability response without consuming adjacent terminal input.
#[must_use]
pub fn find_capabilities(bytes: &[u8]) -> Option<Range<usize>> {
    let mut offset = 0;
    loop {
        match scan_envelope(bytes.get(offset..)?) {
            Scan::Need => return None,
            Scan::Skip(count) => offset += count,
            Scan::Frame { consumed, payload } => {
                let end = offset + consumed;
                if decode_capabilities(payload) == Ok(Capabilities::format(64, 120, 480)) {
                    return Some(offset..end);
                }
                offset = end;
            }
        }
    }
}

/// Encodes one grid drawing and the packet that retires it.
#[must_use]
pub fn packets(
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

/// Creates an opaque paint from an RGB color.
#[must_use]
pub fn solid(color: Color) -> Option<Paint> {
    Some(Paint::Solid(rgba(color)?))
}

/// Samples an RGB gradient at the four stops accepted by the wire format.
pub fn gradient(p0: Pt, p1: Pt, mut color: impl FnMut(f32) -> Color) -> Option<Paint> {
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

/// Converts pixel coordinates to Lumen fixed-point coordinates.
#[must_use]
pub fn point(x: f64, y: f64) -> Pt {
    Pt {
        x: fixed(x),
        y: fixed(y),
    }
}

#[expect(
    clippy::cast_possible_truncation,
    reason = "Lumen uses rounded 24.8 fixed-point coordinates"
)]
fn fixed(pixel: f64) -> i32 {
    (pixel * f64::from(ONE_PX)).round().max(0.0) as i32
}

/// Fills a path using the nonzero winding rule.
#[must_use]
pub fn fill(path: Vec<El>, paint: Paint) -> Draw {
    Draw::Fill {
        path,
        rule: Rule::NonZero,
        paint,
    }
}

/// Fills a rectangle starting at the top of the drawing.
#[must_use]
pub fn rect(left: f64, right: f64, height: f64, paint: Paint) -> Draw {
    fill(rect_path(left, 0.0, right, height).to_vec(), paint)
}

/// Samples a normalized curve at up to 2,048 points.
pub fn series(width: u16, height: u16, mut level: impl FnMut(f64) -> f64) -> Vec<El> {
    const MAX_SERIES_POINTS: u16 = 2_048;
    let steps = width.clamp(2, MAX_SERIES_POINTS);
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

/// Strokes a path with a one-pixel round line.
#[must_use]
pub fn stroke(path: Vec<El>, paint: Paint) -> Draw {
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

/// Returns a closed rectangular path in pixel coordinates.
#[must_use]
pub fn rect_path(left: f64, top: f64, right: f64, bottom: f64) -> [El; 5] {
    [
        El::Move(point(left, top)),
        El::Line(point(right, top)),
        El::Line(point(right, bottom)),
        El::Line(point(left, bottom)),
        El::Close,
    ]
}
