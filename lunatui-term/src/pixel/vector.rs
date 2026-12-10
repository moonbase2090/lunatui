// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::collections::VecDeque;
use std::num::NonZeroU32;
use std::time::{Duration, Instant};

use lunatui_core::Rect;
use lunatui_image::VectorPackets;

const MAX_LIVE: usize = 64;
const MAX_PUTS_PER_SECOND: usize = 480;
const MAX_BYTES_PER_SECOND: usize = 8 * 1024 * 1024;
// Round up one one-hundred-and-twentieth of a second.
const PUT_INTERVAL: Duration = Duration::from_nanos(8_333_334);

#[derive(Clone, Debug)]
struct Drawing {
    area: Rect,
    id: NonZeroU32,
    last_put: Instant,
    seen: bool,
    put: Vec<u8>,
    delete: Vec<u8>,
}

#[derive(Clone, Debug)]
pub(super) struct VectorLayer {
    drawings: Vec<Drawing>,
    next_id: u32,
    now: Instant,
    puts: VecDeque<(Instant, usize)>,
    recent_bytes: usize,
    pending: Vec<u8>,
}

impl VectorLayer {
    pub(super) fn new() -> Self {
        Self {
            drawings: Vec::new(),
            next_id: 1,
            now: Instant::now(),
            puts: VecDeque::new(),
            recent_bytes: 0,
            pending: Vec::new(),
        }
    }

    pub(super) fn begin(&mut self, now: Instant) {
        self.now = now;
        self.pending.clear();
        for drawing in &mut self.drawings {
            drawing.seen = false;
        }
        while self
            .puts
            .front()
            .is_some_and(|(time, _)| now.duration_since(*time) >= Duration::from_secs(1))
        {
            if let Some((_, bytes)) = self.puts.pop_front() {
                self.recent_bytes -= bytes;
            }
        }
    }

    pub(super) fn submit(
        &mut self,
        area: Rect,
        encode: &mut dyn FnMut(NonZeroU32) -> Option<VectorPackets>,
    ) -> bool {
        let index = self
            .drawings
            .iter()
            .position(|drawing| drawing.area == area);
        let new_id = NonZeroU32::new(self.next_id).filter(|_| self.drawings.len() < MAX_LIVE);
        let existing = index.and_then(|index| self.drawings.get_mut(index));
        if existing.as_ref().is_some_and(|drawing| drawing.seen) {
            return true;
        }
        let retain = self.puts.len() >= MAX_PUTS_PER_SECOND
            || existing
                .as_ref()
                .is_some_and(|drawing| self.now.duration_since(drawing.last_put) < PUT_INTERVAL);
        if retain {
            return keep(existing);
        }
        let Some(id) = existing.as_ref().map(|drawing| drawing.id).or(new_id) else {
            return false;
        };
        let Some(VectorPackets { put, delete }) = encode(id) else {
            return false;
        };
        if put.is_empty() || delete.is_empty() {
            return false;
        }
        if existing.as_ref().is_some_and(|drawing| drawing.put == put) {
            return keep(existing);
        }
        let bytes = self.recent_bytes.saturating_add(put.len());
        if bytes > MAX_BYTES_PER_SECOND {
            return keep(existing);
        }
        self.recent_bytes = bytes;
        self.puts.push_back((self.now, put.len()));
        self.pending.extend_from_slice(&put);
        let drawing = Drawing {
            area,
            id,
            last_put: self.now,
            seen: true,
            put,
            delete,
        };
        if let Some(existing) = existing {
            *existing = drawing;
        } else {
            self.next_id = self.next_id.checked_add(1).unwrap_or(0);
            self.drawings.push(drawing);
        }
        true
    }

    pub(super) fn finish(&mut self, out: &mut Vec<u8>) {
        out.append(&mut self.pending);
        self.drawings.retain(|drawing| {
            if !drawing.seen {
                out.extend_from_slice(&drawing.delete);
            }
            drawing.seen
        });
    }

    pub(super) fn clear(&mut self, out: &mut Vec<u8>) {
        self.pending.clear();
        for drawing in self.drawings.drain(..) {
            out.extend(drawing.delete);
        }
    }
}

fn keep(existing: Option<&mut Drawing>) -> bool {
    if let Some(drawing) = existing {
        drawing.seen = true;
        true
    } else {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(id: NonZeroU32, value: u8) -> Option<VectorPackets> {
        let id = u8::try_from(id.get()).ok()?;
        Some(VectorPackets {
            put: vec![b'+', id, value],
            delete: vec![b'-', id],
        })
    }

    #[test]
    fn visible_drawings_replace_in_place_and_omitted_drawings_are_deleted() {
        let area = Rect::new(3, 4, 8, 2);
        let time = Instant::now();
        let mut layer = VectorLayer::new();
        let mut out = Vec::new();

        layer.begin(time);
        assert!(layer.submit(area, &mut |id| encode(id, 10)));
        assert!(layer.submit(area, &mut |id| encode(id, 99)));
        layer.finish(&mut out);
        assert_eq!(out, [b'+', 1, 10]);

        out.clear();
        layer.begin(time + Duration::from_millis(4));
        assert!(layer.submit(area, &mut |id| encode(id, 20)));
        layer.finish(&mut out);
        assert!(out.is_empty());

        layer.begin(time + Duration::from_millis(17));
        assert!(layer.submit(area, &mut |id| encode(id, 20)));
        layer.finish(&mut out);
        assert_eq!(out, [b'+', 1, 20]);

        out.clear();
        layer.begin(time + Duration::from_millis(30));
        assert!(layer.submit(area, &mut |id| encode(id, 20)));
        layer.finish(&mut out);
        assert!(out.is_empty());

        layer.begin(time + Duration::from_millis(34));
        layer.finish(&mut out);
        assert_eq!(out, [b'-', 1]);
    }
}
