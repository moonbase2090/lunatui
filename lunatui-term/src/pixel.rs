// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::num::NonZeroU32;
use std::time::Instant;

use lunatui_core::Rect;
use lunatui_image::{
    ImageGeometry, ImageRequest, ImageSink, ImageSource, PixelSize, PixelTarget, VectorPackets,
};

mod immediate;
mod kitty;
mod vector;

use crate::caps::{Caps, CellPixels, GraphicsProtocol, Multiplexer};
use crate::encode::write_cup;
use kitty::Placeholders;
use vector::VectorLayer;

const MAX_CHUNK_BYTES: usize = 3072;
const BASE64: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

/// How images reach the screen.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PixelMode {
    /// Use the cell fallback for raster images.
    #[default]
    Cells,
    /// Send true pixels with the kitty graphics protocol.
    Kitty,
    /// Send PNG files with the iTerm2 inline-image protocol.
    Iterm2,
    /// Send a palette-based Sixel raster.
    Sixel,
}

impl PixelMode {
    /// Chooses a reported terminal protocol. Multiplexed Kitty uses Unicode
    /// placeholder cells when the connection can display them.
    #[must_use]
    pub fn from_caps(caps: &Caps) -> Self {
        if caps.supports_kitty_placeholders() {
            return Self::Kitty;
        }
        if caps.identity.multiplexer != Multiplexer::None || caps.identity.pmux {
            return Self::Cells;
        }
        match caps.protocols.graphics {
            GraphicsProtocol::Kitty => Self::Kitty,
            GraphicsProtocol::Iterm2 if caps.cell_pixels.is_some() => Self::Iterm2,
            GraphicsProtocol::Sixel if caps.cell_pixels.is_some() => Self::Sixel,
            _ => Self::Cells,
        }
    }

    /// Whether this mode draws true pixels.
    #[must_use]
    pub const fn is_pixels(self) -> bool {
        !matches!(self, Self::Cells)
    }
}

/// A borrowed RGBA8 image, four bytes per pixel, rows top to bottom.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PixelImage<'a> {
    width: u32,
    height: u32,
    rgba: &'a [u8],
}

impl<'a> PixelImage<'a> {
    /// Wraps `rgba`, or returns `None` when a side is zero or the length is not `width * height * 4`.
    #[must_use]
    pub fn new(width: u32, height: u32, rgba: &'a [u8]) -> Option<Self> {
        let pixels = usize::try_from(width)
            .ok()?
            .checked_mul(usize::try_from(height).ok()?)?;
        if width == 0 || height == 0 || rgba.len() != pixels.checked_mul(4)? {
            return None;
        }
        Some(Self {
            width,
            height,
            rgba,
        })
    }

    /// Width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ImageKey {
    Caller(u32),
    RasterSlot(u16),
}

impl ImageKey {
    fn wire_hint(self) -> u32 {
        match self {
            Self::Caller(id) => id,
            Self::RasterSlot(slot) => u32::from(slot) + 1,
        }
    }
}

#[derive(Clone, Debug)]
struct CachedRaster {
    source: ImageSource,
    generation: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Uploaded {
    id: ImageKey,
    generation: u64,
    source_width: u32,
    source_height: u32,
    crop_x: u32,
    crop_y: u32,
    width: u32,
    height: u32,
    opacity: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Placed {
    id: ImageKey,
    wire_id: u32,
    rect: Rect,
    z: i32,
    fresh: bool,
}

#[derive(Clone, Copy, Debug)]
struct StoredImage {
    image: Uploaded,
    wire_id: u32,
}

#[derive(Clone, Debug)]
struct ImmediateImage {
    image: Uploaded,
    size: (u16, u16),
    encoded: Vec<u8>,
}

/// Presents true pixels using the selected terminal protocol. Kitty transmits content changes,
/// updates moved placements, and deletes omitted images. iTerm2 and Sixel retransmit cached
/// payloads every frame and rely on cell repaints to erase old placements.
///
/// Use [`finish_frame_parts`](Self::finish_frame_parts) to upload images before changing
/// cells, then present cells and graphics placements together. In [`PixelMode::Cells`] the
/// caller draws the raster fallback. Vector drawings use the same synchronized frame when the
/// terminal reports vector support.
#[derive(Clone, Debug)]
pub struct PixelLayer {
    mode: PixelMode,
    placeholders: Option<Placeholders>,
    cell_pixels: Option<CellPixels>,
    background: Option<[u8; 3]>,
    uploaded: Vec<StoredImage>,
    immediate: Vec<ImmediateImage>,
    retired: Vec<u32>,
    tmux_retired: Vec<u32>,
    placed: Vec<Placed>,
    frame: Vec<Placed>,
    frame_pixels: u64,
    raster_slots: Vec<CachedRaster>,
    raster_cursor: usize,
    vectors: Option<VectorLayer>,
    out: Vec<u8>,
    scratch: Vec<u8>,
}

impl PixelLayer {
    /// A layer with nothing on screen.
    #[must_use]
    pub fn new(mode: PixelMode) -> Self {
        Self {
            mode,
            placeholders: None,
            cell_pixels: None,
            background: None,
            uploaded: Vec::new(),
            immediate: Vec::new(),
            retired: Vec::new(),
            tmux_retired: Vec::new(),
            placed: Vec::new(),
            frame: Vec::new(),
            frame_pixels: 0,
            raster_slots: Vec::new(),
            raster_cursor: 0,
            vectors: None,
            out: Vec::new(),
            scratch: Vec::new(),
        }
    }

    /// Builds a presenter with queried protocol, physical metrics, and background.
    #[must_use]
    pub fn from_caps(caps: &Caps) -> Self {
        let mut layer = Self::new(PixelMode::from_caps(caps));
        if caps.supports_kitty_placeholders() {
            layer.placeholders = Some(if caps.identity.multiplexer == Multiplexer::Tmux {
                Placeholders::Tmux
            } else {
                Placeholders::Pmux
            });
        }
        layer.cell_pixels = caps.cell_pixels;
        layer.background = caps.background_rgb;
        layer.vectors = caps.supports_lumen_vector().then(VectorLayer::new);
        layer
    }

    /// Whether the runtime must repaint cells to remove images or placeholder cells.
    #[must_use]
    pub fn needs_cell_repaint(&self) -> bool {
        if self.mode == PixelMode::Iterm2 {
            return !self.placed.is_empty() || !self.frame.is_empty();
        }
        if self.placeholders.is_none() && self.mode != PixelMode::Sixel {
            return false;
        }
        if self.placed.is_empty() {
            return !self.frame.is_empty();
        }
        self.placed
            .iter()
            .any(|old| !self.frame.iter().any(|next| next.rect == old.rect))
    }

    /// The mode this layer was built for.
    #[must_use]
    pub const fn mode(&self) -> PixelMode {
        self.mode
    }

    /// The size of a cell in pixels that images are drawn at, when the terminal reported one.
    #[must_use]
    pub const fn cell_pixels(&self) -> Option<CellPixels> {
        self.cell_pixels
    }

    /// Draws later images at `cell` pixels per cell, as after the terminal's font changed. Images
    /// already placed keep their pixels until they are drawn again.
    pub const fn set_cell_pixels(&mut self, cell: CellPixels) {
        self.cell_pixels = Some(cell);
    }

    /// Enables vector presentation after the active terminal confirms the capability.
    pub fn enable_lumen_vector(&mut self) {
        self.vectors.get_or_insert_with(VectorLayer::new);
    }

    /// Starts a frame; call before the first [`image`](Self::image).
    pub fn begin_frame(&mut self) {
        self.out.clear();
        self.frame.clear();
        self.frame_pixels = 0;
        self.raster_cursor = 0;
        if let Some(vectors) = &mut self.vectors {
            vectors.begin(Instant::now());
        }
    }

    /// Lists `image` for this frame at the cell rectangle `at` and depth `z` (negative draws
    /// under text). At the same depth, an image listed later in the frame is drawn above one
    /// listed earlier: Kitty stacks equal z-indexes by image id, so the layer sends
    /// `256 × z` plus the image's place in the frame as the z-index. A depth outside
    /// [`PIXEL_DEPTHS`] is ignored; depths below −4,194,304 draw under cell backgrounds.
    ///
    /// `generation` identifies the content: send a new number whenever the pixels change and
    /// keep it while they do not, so unchanged images reuse their encoded content. Kitty
    /// transmits only changes; iTerm2 and Sixel retransmit cached content. `id` must be
    /// nonzero and is listed once per frame; a zero or repeated id is ignored.
    pub fn image(&mut self, id: u32, generation: u64, image: &PixelImage<'_>, at: Rect, z: i32) {
        if !self.mode.is_pixels()
            || self.frame.len() >= 256
            || id == 0
            || !PIXEL_DEPTHS.contains(&z)
            || at.width == 0
            || at.height == 0
            || self
                .frame
                .iter()
                .any(|placed| placed.id == ImageKey::Caller(id))
        {
            return;
        }
        let _accepted = self.present_image(ImageKey::Caller(id), generation, image, at, z);
    }

    /// Ends the frame and returns the bytes that bring the terminal up to date.
    pub fn finish_frame(&mut self) -> &[u8] {
        self.raster_slots.truncate(self.raster_cursor);
        if let Some(vectors) = &mut self.vectors {
            vectors.finish(&mut self.out);
        }
        if self.mode != PixelMode::Kitty {
            self.immediate
                .retain(|cached| self.frame.iter().any(|placed| placed.id == cached.image.id));
            core::mem::swap(&mut self.placed, &mut self.frame);
            self.frame.clear();
            return &self.out;
        }
        let passthrough = self.kitty_passthrough();
        for wire_id in self.tmux_retired.drain(..) {
            write_delete(&mut self.out, wire_id, true);
        }
        for placed in &self.frame {
            let previous = self.placed.iter().find(|old| old.id == placed.id);
            if let Some(transport) = self.placeholders {
                if placed.fresh
                    || previous.is_none_or(|old| {
                        (old.rect.width, old.rect.height) != (placed.rect.width, placed.rect.height)
                    })
                {
                    kitty::place(&mut self.out, placed, transport);
                }
                kitty::draw_cells(&mut self.out, placed);
            } else if placed.fresh
                || previous.is_none_or(|old| old.rect != placed.rect || old.z != placed.z)
            {
                write_place(&mut self.out, placed);
            }
        }
        for old in &self.placed {
            if !self.frame.iter().any(|placed| placed.id == old.id) {
                if passthrough {
                    self.retired.push(old.wire_id);
                } else {
                    write_delete(&mut self.out, old.wire_id, false);
                }
                self.uploaded.retain(|known| known.image.id != old.id);
            }
        }
        if passthrough {
            // tmux can forward graphics commands before it sends the updated pane cells.
            core::mem::swap(&mut self.retired, &mut self.tmux_retired);
        } else {
            for wire_id in self.retired.drain(..) {
                write_delete(&mut self.out, wire_id, false);
            }
        }
        core::mem::swap(&mut self.placed, &mut self.frame);
        self.frame.clear();
        &self.out
    }

    /// Ends the frame and separates invisible uploads from visible updates.
    ///
    /// Write the first part before changing cells. Then write cells and the second part
    /// in one new synchronized frame. Kitty uploads can take longer than a terminal's
    /// synchronization timeout; retaining the old cells until uploads finish avoids a
    /// blank when replacing a cell fallback with pixels. Immediate protocols return an
    /// empty first part because their uploads also display the image.
    pub fn finish_frame_parts(&mut self) -> (&[u8], &[u8]) {
        let uploads = if self.mode == PixelMode::Kitty {
            self.out.len()
        } else {
            0
        };
        self.finish_frame().split_at(uploads)
    }

    /// Deletes every image, for exit or a size change, and returns the bytes to send.
    pub fn clear(&mut self) -> &[u8] {
        self.out.clear();
        if let Some(vectors) = &mut self.vectors {
            vectors.clear(&mut self.out);
        }
        let passthrough = self.kitty_passthrough();
        for wire_id in self.tmux_retired.drain(..) {
            write_delete(&mut self.out, wire_id, true);
        }
        for old in &self.placed {
            if self.mode == PixelMode::Kitty {
                write_delete(&mut self.out, old.wire_id, passthrough);
            } else {
                for y in old.rect.y..old.rect.y.saturating_add(old.rect.height) {
                    write_cup(&mut self.out, old.rect.x, y);
                    self.out
                        .extend(std::iter::repeat_n(b' ', usize::from(old.rect.width)));
                }
            }
        }
        self.placed.clear();
        self.frame.clear();
        self.uploaded.clear();
        self.immediate.clear();
        self.retired.clear();
        self.raster_slots.clear();
        self.raster_cursor = 0;
        &self.out
    }
}

impl PixelLayer {
    fn kitty_passthrough(&self) -> bool {
        self.placeholders == Some(Placeholders::Tmux)
    }

    fn supports_text_underlay(&self) -> bool {
        self.mode == PixelMode::Kitty && self.placeholders.is_none()
    }

    fn present_image(
        &mut self,
        id: ImageKey,
        generation: u64,
        image: &PixelImage<'_>,
        area: Rect,
        depth: i32,
    ) -> bool {
        if self.placeholders.is_some() && (depth < 0 || !kitty::fits(area)) {
            return false;
        }
        let current = Uploaded {
            id,
            generation,
            source_width: image.width,
            source_height: image.height,
            crop_x: 0,
            crop_y: 0,
            width: image.width,
            height: image.height,
            opacity: u8::MAX,
        };
        if self.mode != PixelMode::Kitty {
            return self.immediate_image(current, image, area, depth);
        }
        let (wire_id, fresh) = self.update_upload(current);
        if fresh {
            let passthrough = self.kitty_passthrough();
            write_transmit(&mut self.out, wire_id, image, passthrough);
        }
        self.frame_pixels += u64::from(image.width) * u64::from(image.height);
        let z = stacked(depth, self.frame.len());
        self.frame.push(Placed {
            id,
            wire_id,
            rect: area,
            z,
            fresh,
        });
        true
    }

    fn update_upload(&mut self, current: Uploaded) -> (u32, bool) {
        let previous = self
            .uploaded
            .iter()
            .position(|known| known.image.id == current.id);
        if let Some(index) = previous {
            let known = self.uploaded[index];
            if known.image == current {
                return (known.wire_id, false);
            }
        }
        let mut wire_id = current.id.wire_hint();
        while self.uploaded.iter().any(|known| known.wire_id == wire_id)
            || self.retired.contains(&wire_id)
            || self.tmux_retired.contains(&wire_id)
        {
            wire_id = wire_id.wrapping_add(1).max(1);
        }
        let stored = StoredImage {
            image: current,
            wire_id,
        };
        if let Some(index) = previous {
            self.retired.push(self.uploaded[index].wire_id);
            self.uploaded[index] = stored;
        } else {
            self.uploaded.push(stored);
        }
        (wire_id, true)
    }

    fn submit_cropped(
        &mut self,
        request: ImageRequest<'_>,
        crop_x: u32,
        crop_y: u32,
        crop_width: u32,
        crop_height: u32,
        destination: Rect,
    ) -> bool {
        if self.placeholders.is_some() && !kitty::fits(destination) {
            return false;
        }
        let source = request.source();
        if self.mode != PixelMode::Kitty
            && crop_width
                .checked_mul(crop_height)
                .is_none_or(|n| n > 1_048_576)
        {
            return false;
        }
        let Some(crop_len) = usize::try_from(crop_width)
            .ok()
            .and_then(|width| {
                usize::try_from(crop_height)
                    .ok()
                    .and_then(|height| width.checked_mul(height))
            })
            .and_then(|pixels| pixels.checked_mul(4))
        else {
            return false;
        };
        let Some(row_len) = usize::try_from(crop_width)
            .ok()
            .and_then(|width| width.checked_mul(4))
        else {
            return false;
        };
        let source_width = source.size().width();
        let source_bytes = source.rgba8_pixels();
        let row_offset = |row: u32| {
            usize::try_from(row)
                .ok()?
                .checked_mul(usize::try_from(source_width).ok()?)?
                .checked_mul(4)
        };
        let current = Uploaded {
            id: ImageKey::Caller(request.id().get()),
            generation: request.generation(),
            source_width,
            source_height: source.size().height(),
            crop_x,
            crop_y,
            width: crop_width,
            height: crop_height,
            opacity: request.opacity(),
        };
        if self.mode != PixelMode::Kitty {
            let Some(image) = PixelImage::new(source_width, source.size().height(), source_bytes)
            else {
                return false;
            };
            return self.immediate_image(current, &image, destination, request.depth());
        }
        let (wire_id, fresh) = self.update_upload(current);
        if fresh {
            self.scratch.clear();
            self.scratch.reserve(crop_len);
            for row in crop_y..crop_y.saturating_add(crop_height) {
                let Some(offset) = row_offset(row).and_then(|offset| {
                    offset.checked_add(usize::try_from(crop_x).ok()?.checked_mul(4)?)
                }) else {
                    return false;
                };
                let Some(end) = offset.checked_add(row_len) else {
                    return false;
                };
                let Some(bytes) = source_bytes.get(offset..end) else {
                    return false;
                };
                self.scratch.extend_from_slice(bytes);
            }
            if request.opacity() != u8::MAX {
                for alpha in self.scratch.iter_mut().skip(3).step_by(4) {
                    *alpha = u8::try_from(
                        u16::from(*alpha) * u16::from(request.opacity()) / u16::from(u8::MAX),
                    )
                    .unwrap_or(u8::MAX);
                }
            }
            let Some(image) = PixelImage::new(crop_width, crop_height, &self.scratch) else {
                return false;
            };
            let passthrough = self.placeholders == Some(Placeholders::Tmux);
            write_transmit(&mut self.out, wire_id, &image, passthrough);
        }
        self.frame_pixels += u64::from(crop_width) * u64::from(crop_height);
        self.frame.push(Placed {
            id: ImageKey::Caller(request.id().get()),
            wire_id,
            rect: destination,
            z: stacked(request.depth(), self.frame.len()),
            fresh,
        });
        true
    }
}

impl ImageSink for PixelLayer {
    fn supports_pixels(&self) -> bool {
        self.mode.is_pixels()
    }

    fn vector_target(&self, area: Rect) -> Option<PixelSize> {
        self.vectors.as_ref()?;
        let cell = self.cell_pixels?;
        PixelSize::new(
            u32::from(area.width) * u32::from(cell.width()),
            u32::from(area.height) * u32::from(cell.height()),
        )
    }

    fn submit_vector(
        &mut self,
        area: Rect,
        encode: &mut dyn FnMut(NonZeroU32) -> Option<VectorPackets>,
    ) -> bool {
        self.vector_target(area).is_some()
            && self
                .vectors
                .as_mut()
                .is_some_and(|vectors| vectors.submit(area, encode))
    }

    fn pixel_target(&self, area: Rect) -> Option<PixelTarget> {
        if !self.supports_pixels()
            || self.frame.len() >= 256
            || (self.placeholders.is_some() && !kitty::fits(area))
        {
            return None;
        }
        let cell = self.cell_pixels?;
        let width = u32::from(area.width).checked_mul(u32::from(cell.width()))?;
        let height = u32::from(area.height).checked_mul(u32::from(cell.height()))?;
        if width > 4096
            || height > 4096
            || width.checked_mul(height)? > 1_048_576
            || self
                .frame_pixels
                .saturating_add(u64::from(width) * u64::from(height))
                > 4 * 1_048_576
        {
            return None;
        }
        Some(PixelTarget::new(
            PixelSize::new(width, height)?,
            self.supports_text_underlay(),
            self.background,
        ))
    }

    fn submit_raster(&mut self, source: &ImageSource, area: Rect, depth: i32) -> bool {
        let size = source.size();
        if !PIXEL_DEPTHS.contains(&depth)
            || size.width() > 4096
            || size.height() > 4096
            || size
                .width()
                .checked_mul(size.height())
                .is_none_or(|n| n > 1_048_576)
            || self
                .pixel_target(area)
                .is_none_or(|target| target.size() != size)
            || (!self.supports_text_underlay() && depth < 0)
        {
            return false;
        }
        let Ok(slot) = u16::try_from(self.raster_cursor) else {
            return false;
        };
        let cached = self.raster_slots.get(self.raster_cursor);
        let generation = match cached {
            Some(cached) if cached.source == *source => cached.generation,
            Some(cached) => {
                let Some(generation) = cached.generation.checked_add(1) else {
                    return false;
                };
                generation
            }
            None => 0,
        };
        let Some(image) = PixelImage::new(size.width(), size.height(), source.rgba8_pixels())
        else {
            return false;
        };
        if !self.present_image(ImageKey::RasterSlot(slot), generation, &image, area, depth) {
            return false;
        }
        let cached = CachedRaster {
            source: source.clone(),
            generation,
        };
        if let Some(previous) = self.raster_slots.get_mut(self.raster_cursor) {
            *previous = cached;
        } else {
            self.raster_slots.push(cached);
        }
        self.raster_cursor += 1;
        true
    }

    fn submit(&mut self, request: ImageRequest<'_>) -> bool {
        let area = request.area();
        if !self.mode.is_pixels()
            || area.width == 0
            || area.height == 0
            || self.frame.len() >= 256
            || !PIXEL_DEPTHS.contains(&request.depth())
            || (!self.supports_text_underlay() && request.depth() < 0)
        {
            return false;
        }
        self.frame
            .retain(|placed| placed.id != ImageKey::Caller(request.id().get()));
        let cell_width = self.cell_pixels.map_or(1, CellPixels::width);
        let cell_height = self.cell_pixels.map_or(2, CellPixels::height);
        let Some(viewport_height) = u32::from(area.height).checked_mul(u32::from(cell_height))
        else {
            return false;
        };
        let Some(viewport) = PixelSize::new(
            u32::from(area.width) * u32::from(cell_width),
            viewport_height,
        ) else {
            return false;
        };
        let geometry = ImageGeometry::fit(request.source().size(), viewport, request.fit());
        let source = geometry.source;
        let destination = geometry.destination;
        let top = destination.origin.y / u32::from(cell_height);
        let bottom = destination
            .origin
            .y
            .saturating_add(destination.size.height())
            .saturating_add(u32::from(cell_height) - 1)
            / u32::from(cell_height);
        let Ok(x) = u16::try_from(destination.origin.x / u32::from(cell_width)) else {
            return false;
        };
        let Ok(y) = u16::try_from(top) else {
            return false;
        };
        let Ok(width) = u16::try_from(destination.size.width().div_ceil(u32::from(cell_width)))
        else {
            return false;
        };
        let Ok(height) = u16::try_from(bottom.saturating_sub(top)) else {
            return false;
        };
        let placement = Rect::new(
            area.x.saturating_add(x),
            area.y.saturating_add(y),
            width,
            height,
        );
        self.submit_cropped(
            request,
            source.origin.x,
            source.origin.y,
            source.size.width(),
            source.size.height(),
            placement,
        )
    }
}

fn write_transmit(out: &mut Vec<u8>, id: u32, image: &PixelImage<'_>, passthrough: bool) {
    let mut chunks = image.rgba.chunks(MAX_CHUNK_BYTES).peekable();
    let mut first = true;
    while let Some(chunk) = chunks.next() {
        kitty::begin_apc(out, passthrough);
        if first {
            out.extend_from_slice(b"a=t,i=");
            push_decimal(out, u64::from(id));
            out.extend_from_slice(b",f=32,s=");
            push_decimal(out, u64::from(image.width));
            out.extend_from_slice(b",v=");
            push_decimal(out, u64::from(image.height));
            out.extend_from_slice(b",q=2");
            if chunks.peek().is_some() {
                out.extend_from_slice(b",m=1");
            }
        } else if chunks.peek().is_some() {
            out.extend_from_slice(b"m=1");
        } else {
            out.extend_from_slice(b"m=0");
        }
        out.push(b';');
        push_base64(out, chunk);
        kitty::end_apc(out, passthrough);
        first = false;
    }
}

/// The depths a layer accepts. Kitty gets `256 × depth` plus the image's place in the frame as
/// its z-index, and every depth in this range keeps that value distinct within an `i32`.
pub const PIXEL_DEPTHS: std::ops::RangeInclusive<i32> = -8_388_608..=8_388_607;

fn stacked(depth: i32, order: usize) -> i32 {
    let order = i32::try_from(order).unwrap_or(255).min(255);
    depth.clamp(*PIXEL_DEPTHS.start(), *PIXEL_DEPTHS.end()) * 256 + order
}

fn write_place(out: &mut Vec<u8>, placed: &Placed) {
    write_cup(out, placed.rect.x, placed.rect.y);
    out.extend_from_slice(b"\x1b_Ga=p,i=");
    push_decimal(out, u64::from(placed.wire_id));
    out.extend_from_slice(b",p=1,c=");
    push_decimal(out, u64::from(placed.rect.width));
    out.extend_from_slice(b",r=");
    push_decimal(out, u64::from(placed.rect.height));
    out.extend_from_slice(b",z=");
    if placed.z < 0 {
        out.push(b'-');
    }
    push_decimal(out, u64::from(placed.z.unsigned_abs()));
    out.extend_from_slice(b",C=1,q=2\x1b\\");
}

fn write_delete(out: &mut Vec<u8>, id: u32, passthrough: bool) {
    kitty::begin_apc(out, passthrough);
    out.extend_from_slice(b"a=d,d=I,i=");
    push_decimal(out, u64::from(id));
    out.extend_from_slice(b",q=2");
    kitty::end_apc(out, passthrough);
}

fn push_decimal(out: &mut Vec<u8>, value: u64) {
    let mut digits = [0_u8; 20];
    let mut len = 0;
    let mut rest = value;
    loop {
        digits[len] = b'0' + u8::try_from(rest % 10).unwrap_or(0);
        len += 1;
        rest /= 10;
        if rest == 0 {
            break;
        }
    }
    while len > 0 {
        len -= 1;
        out.push(digits[len]);
    }
}

fn push_base64(out: &mut Vec<u8>, data: &[u8]) {
    let symbol = |index: u8| BASE64[usize::from(index & 63)];
    let start = out.len();
    out.resize(start + data.len().div_ceil(3) * 4, b'=');
    let (groups, rest) = data.as_chunks::<3>();
    let (quads, _) = out[start..].as_chunks_mut::<4>();
    for (&[a, b, c], quad) in groups.iter().zip(quads.iter_mut()) {
        *quad = [
            symbol(a >> 2),
            symbol(a << 4 | b >> 4),
            symbol(b << 2 | c >> 6),
            symbol(c),
        ];
    }
    if let (Some(&a), Some(quad)) = (rest.first(), quads.last_mut()) {
        let b = rest.get(1).copied();
        quad[0] = symbol(a >> 2);
        quad[1] = symbol(a << 4 | b.unwrap_or(0) >> 4);
        if let Some(b) = b {
            quad[2] = symbol(b << 2);
        }
    }
}

#[cfg(test)]
mod tests;

#[cfg(test)]
mod raster_tests;
