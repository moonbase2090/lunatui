// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use lunatui_core::Rect;
use lunatui_image::{Fit, ImageId, ImageRequest, ImageSink, ImageSource};
use lunatui_term::{
    Caps, GraphicsProtocol, Multiplexer, PIXEL_DEPTHS, PixelImage, PixelLayer, PixelMode, ProbeEnv,
    ProbeReply,
};

const PIXEL: [u8; 4] = [1, 2, 3, 4];

#[global_allocator]
static ALLOC: lunatui_bench::CountingAllocator = lunatui_bench::CountingAllocator::system();

fn frame(layer: &mut PixelLayer, build: impl FnOnce(&mut PixelLayer)) -> Vec<u8> {
    layer.begin_frame();
    build(layer);
    layer.finish_frame().to_vec()
}

fn one(layer: &mut PixelLayer, id: u32, generation: u64, rect: Rect, z: i32) -> Vec<u8> {
    let image = PixelImage::new(1, 1, &PIXEL);
    frame(layer, |layer| {
        if let Some(image) = image {
            layer.image(id, generation, &image, rect, z);
        }
    })
}

fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

fn decode(payload: &str) -> Vec<u8> {
    const ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = Vec::new();
    let mut bits = 0_u32;
    let mut count = 0;
    for ch in payload.chars().filter(|ch| *ch != '=') {
        let value = ALPHABET
            .find(ch)
            .map_or(0, |index| u32::try_from(index).unwrap_or(0));
        bits = bits << 6 | value;
        count += 6;
        if count >= 8 {
            count -= 8;
            out.push(u8::try_from((bits >> count) & 0xff).unwrap_or(0));
        }
    }
    out
}

#[test]
fn pixel_image_rejects_empty_sides_and_wrong_lengths() {
    assert!(PixelImage::new(1, 1, &PIXEL).is_some());
    assert!(PixelImage::new(0, 1, &[]).is_none());
    assert!(PixelImage::new(1, 0, &[]).is_none());
    assert!(PixelImage::new(2, 1, &PIXEL).is_none());
    assert!(PixelImage::new(1, 1, &[1, 2, 3]).is_none());
}

#[test]
fn mode_needs_the_kitty_reply_and_no_multiplexer() {
    let mut direct = Caps::default();
    direct.protocols.graphics = GraphicsProtocol::Kitty;
    assert_eq!(PixelMode::from_caps(&direct), PixelMode::Kitty);
    assert_eq!(PixelMode::from_caps(&Caps::default()), PixelMode::Cells);
    for multiplexer in [Multiplexer::Tmux, Multiplexer::Screen, Multiplexer::Both] {
        let mut wrapped = direct.clone();
        wrapped.identity.multiplexer = multiplexer;
        assert_eq!(
            PixelMode::from_caps(&wrapped),
            PixelMode::Cells,
            "{multiplexer:?}"
        );
    }
    assert!(PixelMode::Kitty.is_pixels());
    assert!(!PixelMode::Cells.is_pixels());
}

#[test]
fn kitty_placeholders_repaint_text_and_retire_only_their_own_image()
-> Result<(), Box<dyn std::error::Error>> {
    let image = PixelImage::new(1, 1, &PIXEL).ok_or("image")?;
    for tmux in [false, true] {
        let env = ProbeEnv::default()
            .term_program("prismattyc")
            .pmux(!tmux)
            .multiplexer(if tmux {
                Multiplexer::Tmux
            } else {
                Multiplexer::None
            });
        let mut caps = ProbeReply::from_replies(&env, b"\x1b_Gi=31;OK\x1b\\\x1b[6;20;10t").caps;
        caps.protocols.raster.kitty_placeholders = tmux;
        let mut layer = PixelLayer::from_caps(&caps);
        let area = Rect::new(3, 2, 2, 1);
        assert_eq!(layer.mode(), PixelMode::Kitty);
        assert!(
            !layer
                .pixel_target(area)
                .is_some_and(lunatui_image::PixelTarget::text_underlay)
        );
        assert_eq!(one(&mut layer, 7, 1, area, -1), [] as [u8; 0]);
        assert_eq!(
            one(&mut layer, 7, 1, Rect::new(0, 0, 298, 1), 0),
            [] as [u8; 0]
        );

        let placed = text(&one(&mut layer, 7, 1, area, 0));
        assert!(placed.contains("a=t,i=7,f=32,s=1,v=1,q=2;AQIDBA=="));
        assert!(placed.contains("a=p,U=1,i=7,c=2,r=1,q=2"));
        assert_eq!(placed.contains("\x1bPtmux;\x1b\x1b_G"), tmux);
        assert!(placed.contains(
            "\x1b[0;38;2;0;0;7m\x1b[3;4H\u{10eeee}\u{305}\u{305}\u{10eeee}\u{305}\u{30d}"
        ));

        let replacement = frame(&mut layer, |layer| {
            layer.image(7, 2, &image, area, 0);
            assert!(!layer.needs_cell_repaint());
        });
        let replacement = text(&replacement);
        assert!(replacement.contains("a=p,U=1,i=8,c=2,r=1,q=2"));
        assert_eq!(replacement.contains("a=d,d=I,i=7,q=2"), !tmux);

        let wire_id = if tmux { 9 } else { 7 };
        let replaced_again = text(&one(&mut layer, 7, 3, area, 0));
        let previous_id = if tmux { 7 } else { 8 };
        assert!(
            replaced_again
                .find(&format!("a=p,U=1,i={wire_id},"))
                .zip(replaced_again.find(&format!("a=d,d=I,i={previous_id},q=2")))
                .is_some_and(|(place, delete)| place < delete)
        );

        let moved = text(&one(&mut layer, 7, 3, Rect::new(6, 2, 2, 1), 0));
        assert!(!moved.contains("a=t"));
        assert!(!moved.contains("a=p"));
        assert_eq!(moved.contains("a=d,d=I,i=8,q=2"), tmux);
        assert!(moved.contains("\x1b[3;7H\u{10eeee}"));
        layer.begin_frame();
        assert!(layer.needs_cell_repaint());
        let removed = text(layer.finish_frame());
        let delete = format!("a=d,d=I,i={wire_id},q=2");
        assert_eq!(removed.contains(&delete), !tmux);
        assert!(!removed.contains('\u{10eeee}'));
        assert!(!layer.needs_cell_repaint());
        assert_eq!(text(layer.clear()).contains(&delete), tmux);
    }
    Ok(())
}

#[test]
fn kitty_placeholders_carry_the_high_id_byte_in_a_third_diacritic() {
    let env = ProbeEnv::default().term_program("prismattyc").pmux(true);
    let caps = ProbeReply::from_replies(&env, b"\x1b_Gi=31;OK\x1b\\\x1b[6;20;10t").caps;
    let mut layer = PixelLayer::from_caps(&caps);
    let placed = text(&one(&mut layer, 0x0203_0405, 1, Rect::new(3, 2, 2, 1), 0));
    assert!(
        placed.contains("a=p,U=1,i=33752069,c=2,r=1,q=2"),
        "{placed:?}"
    );
    assert!(
        placed.contains(
            "\x1b[0;38;2;3;4;5m\x1b[3;4H\u{10eeee}\u{305}\u{305}\u{30e}\u{10eeee}\u{305}\u{30d}\u{30e}"
        ),
        "{placed:?}"
    );
}

#[test]
fn cells_mode_emits_nothing() {
    let mut layer = PixelLayer::new(PixelMode::Cells);
    assert_eq!(
        one(&mut layer, 7, 1, Rect::new(0, 0, 4, 2), 0),
        Vec::<u8>::new()
    );
    assert_eq!(layer.clear(), b"");
}

#[test]
fn a_new_image_is_transmitted_then_placed() {
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    let bytes = one(&mut layer, 7, 1, Rect::new(3, 2, 10, 4), -1);
    assert_eq!(
        text(&bytes),
        "\x1b_Ga=t,i=7,f=32,s=1,v=1,q=2;AQIDBA==\x1b\\\
         \x1b[3;4H\x1b_Ga=p,i=7,p=1,c=10,r=4,z=-256,C=1,q=2\x1b\\"
    );
}

#[test]
fn an_unchanged_image_costs_nothing() {
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    one(&mut layer, 7, 1, Rect::new(3, 2, 10, 4), 0);
    assert_eq!(
        one(&mut layer, 7, 1, Rect::new(3, 2, 10, 4), 0),
        Vec::<u8>::new()
    );
    assert_eq!(
        one(&mut layer, 7, 1, Rect::new(3, 2, 10, 4), 0),
        Vec::<u8>::new()
    );
}

#[test]
fn moving_or_changing_depth_places_again_without_transmitting() {
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    one(&mut layer, 7, 1, Rect::new(3, 2, 10, 4), 0);
    let moved = one(&mut layer, 7, 1, Rect::new(5, 2, 10, 4), 0);
    assert_eq!(
        text(&moved),
        "\x1b[3;6H\x1b_Ga=p,i=7,p=1,c=10,r=4,z=0,C=1,q=2\x1b\\"
    );
    let deeper = one(&mut layer, 7, 1, Rect::new(5, 2, 10, 4), 3);
    assert_eq!(
        text(&deeper),
        "\x1b[3;6H\x1b_Ga=p,i=7,p=1,c=10,r=4,z=768,C=1,q=2\x1b\\"
    );
    let resized = one(&mut layer, 7, 1, Rect::new(5, 2, 12, 4), 3);
    assert!(text(&resized).contains("c=12,r=4"));
    assert!(!text(&resized).contains("a=t"));
}

#[test]
fn new_content_is_transmitted_and_placed_again() {
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    one(&mut layer, 7, 1, Rect::new(0, 0, 4, 2), 0);
    let bytes = text(&one(&mut layer, 7, 2, Rect::new(0, 0, 4, 2), 0));
    assert!(bytes.starts_with("\x1b_Ga=t,i=8,"));
    assert!(bytes.contains("a=p,i=8,"));
    assert!(bytes.ends_with("\x1b_Ga=d,d=I,i=7,q=2\x1b\\"));
}

#[test]
fn a_changed_size_with_the_same_generation_is_transmitted_again() {
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    one(&mut layer, 7, 1, Rect::new(0, 0, 4, 2), 0);
    let two = [9_u8; 8];
    let wide = PixelImage::new(2, 1, &two);
    let bytes = frame(&mut layer, |layer| {
        if let Some(image) = wide {
            layer.image(7, 1, &image, Rect::new(0, 0, 4, 2), 0);
        }
    });
    assert!(text(&bytes).starts_with("\x1b_Ga=t,i=8,f=32,s=2,v=1,"));
}

#[test]
fn an_image_that_is_no_longer_listed_is_deleted_and_forgotten() {
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    one(&mut layer, 7, 1, Rect::new(0, 0, 4, 2), 0);
    let gone = frame(&mut layer, |_| {});
    assert_eq!(text(&gone), "\x1b_Ga=d,d=I,i=7,q=2\x1b\\");
    assert_eq!(frame(&mut layer, |_| {}), Vec::<u8>::new());
    let back = text(&one(&mut layer, 7, 1, Rect::new(0, 0, 4, 2), 0));
    assert!(back.starts_with("\x1b_Ga=t,i=7,"));
}

#[test]
fn clear_deletes_everything_and_resets() {
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    let image = PixelImage::new(1, 1, &PIXEL);
    frame(&mut layer, |layer| {
        if let Some(image) = image {
            layer.image(1, 1, &image, Rect::new(0, 0, 2, 1), 0);
            layer.image(2, 1, &image, Rect::new(2, 0, 2, 1), 0);
        }
    });
    let cleared = text(layer.clear());
    assert_eq!(
        cleared,
        "\x1b_Ga=d,d=I,i=1,q=2\x1b\\\x1b_Ga=d,d=I,i=2,q=2\x1b\\"
    );
    assert_eq!(layer.clear(), b"");
    assert!(text(&one(&mut layer, 1, 1, Rect::new(0, 0, 2, 1), 0)).starts_with("\x1b_Ga=t,i=1,"));
}

#[test]
fn zero_ids_empty_rects_and_repeated_ids_are_ignored() {
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    assert_eq!(
        one(&mut layer, 0, 1, Rect::new(0, 0, 2, 1), 0),
        Vec::<u8>::new()
    );
    assert_eq!(
        one(&mut layer, 4, 1, Rect::new(0, 0, 0, 1), 0),
        Vec::<u8>::new()
    );
    assert_eq!(
        one(&mut layer, 4, 1, Rect::new(0, 0, 2, 0), 0),
        Vec::<u8>::new()
    );
    let image = PixelImage::new(1, 1, &PIXEL);
    let bytes = frame(&mut layer, |layer| {
        if let Some(image) = image {
            layer.image(5, 1, &image, Rect::new(0, 0, 2, 1), 0);
            layer.image(5, 9, &image, Rect::new(7, 7, 3, 3), 1);
        }
    });
    let bytes = text(&bytes);
    assert_eq!(bytes.matches("a=t").count(), 1);
    assert!(bytes.contains("c=2,r=1,z=0"));
}

#[test]
fn a_large_image_is_split_into_chunks_that_decode_to_the_pixels() {
    let rgba: Vec<u8> = (0..40 * 20 * 4)
        .map(|index| u8::try_from(index % 251).unwrap_or(0))
        .collect();
    let image = PixelImage::new(40, 20, &rgba);
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    let bytes = text(&frame(&mut layer, |layer| {
        if let Some(image) = image {
            layer.image(9, 1, &image, Rect::new(0, 0, 5, 2), 0);
        }
    }));
    let commands: Vec<&str> = bytes
        .split("\x1b\\")
        .filter(|part| !part.is_empty())
        .collect();
    assert_eq!(commands.len(), 3);
    assert!(commands[0].starts_with("\x1b_Ga=t,i=9,f=32,s=40,v=20,q=2,m=1;"));
    assert!(commands[1].starts_with("\x1b_Gm=0;"));
    assert!(commands[2].contains("a=p,i=9"));
    let first = commands[0]
        .split_once(';')
        .map_or("", |(_, payload)| payload);
    let second = commands[1]
        .split_once(';')
        .map_or("", |(_, payload)| payload);
    assert_eq!(first.len(), 4096);
    let mut decoded = decode(first);
    decoded.extend(decode(second));
    assert_eq!(decoded, rgba);
}

#[test]
fn three_chunks_mark_the_middle_one_as_more_to_come() {
    let rgba = vec![5_u8; 1537 * 4];
    let image = PixelImage::new(1537, 1, &rgba);
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    let bytes = text(&frame(&mut layer, |layer| {
        if let Some(image) = image {
            layer.image(2, 1, &image, Rect::new(0, 0, 1, 1), 0);
        }
    }));
    let commands: Vec<&str> = bytes
        .split("\x1b\\")
        .filter(|part| !part.is_empty())
        .collect();
    assert_eq!(commands.len(), 4);
    assert!(commands[0].contains(",q=2,m=1;"));
    assert!(commands[1].starts_with("\x1b_Gm=1;"));
    assert!(commands[2].starts_with("\x1b_Gm=0;"));
}

#[test]
fn depth_is_written_signed() {
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    assert!(
        text(&one(
            &mut layer,
            1,
            1,
            Rect::new(0, 0, 1, 1),
            *PIXEL_DEPTHS.start()
        ))
        .contains("z=-2147483648,")
    );
    assert!(text(&one(&mut layer, 1, 1, Rect::new(0, 0, 1, 1), 0)).contains("z=0,"));
}

#[test]
fn extreme_depths_keep_their_order_and_depths_beyond_them_are_refused() {
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    let image = PixelImage::new(1, 1, &PIXEL);
    let (top, bottom) = (*PIXEL_DEPTHS.end(), *PIXEL_DEPTHS.start());
    let bytes = text(&frame(&mut layer, |layer| {
        if let Some(image) = image {
            layer.image(1, 1, &image, Rect::new(0, 0, 2, 1), top);
            layer.image(2, 1, &image, Rect::new(0, 0, 2, 1), top - 1);
            layer.image(3, 1, &image, Rect::new(0, 0, 2, 1), bottom + 1);
            layer.image(4, 1, &image, Rect::new(0, 0, 2, 1), bottom);
            layer.image(5, 1, &image, Rect::new(0, 0, 2, 1), top + 1);
            layer.image(6, 1, &image, Rect::new(0, 0, 2, 1), bottom - 1);
            layer.image(7, 1, &image, Rect::new(0, 0, 2, 1), i32::MAX);
        }
    }));
    let z = |id| placed_z(&bytes, id);
    assert_eq!(z(1), Some(2_147_483_392));
    assert!(z(1) > z(2), "a deeper image listed first stays above");
    assert!(z(3) > z(4), "the lowest depths keep their order too");
    assert_eq!(z(4), Some(-2_147_483_645));
    for refused in [5, 6, 7] {
        assert_eq!(
            z(refused),
            None,
            "depth outside the range is refused: image {refused}"
        );
    }
    let source = ImageSource::rgba8(1, 1, PIXEL.to_vec().into_boxed_slice());
    let mut measured = PixelLayer::from_caps(&{
        let mut caps = Caps::default();
        caps.protocols.graphics = GraphicsProtocol::Kitty;
        caps.cell_pixels = lunatui_term::CellPixels::new(1, 1);
        caps
    });
    measured.begin_frame();
    let accepted = source
        .as_ref()
        .is_ok_and(|source| measured.submit_raster(source, Rect::new(0, 0, 1, 1), top + 1));
    assert!(
        !accepted,
        "a widget raster beyond the depth range is refused"
    );
}

#[test]
fn widget_image_request_crops_and_applies_opacity_before_kitty_upload()
-> Result<(), Box<dyn std::error::Error>> {
    let source = ImageSource::rgba8(1, 1, PIXEL.to_vec().into_boxed_slice())?;
    let request = ImageRequest::new(
        ImageId::new(13).ok_or("invalid image id")?,
        4,
        &source,
        Rect::new(2, 3, 1, 1),
        Fit::Stretch,
        -1,
        128,
    );
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    layer.begin_frame();
    assert!(layer.supports_pixels());
    assert!(layer.submit(request));
    assert_eq!(
        text(layer.finish_frame()),
        "\x1b_Ga=t,i=13,f=32,s=1,v=1,q=2;AQIDAg==\x1b\\\
         \x1b[4;3H\x1b_Ga=p,i=13,p=1,c=1,r=1,z=-256,C=1,q=2\x1b\\"
    );
    layer.begin_frame();
    assert!(layer.submit(request));
    assert_eq!(layer.finish_frame(), b"");
    Ok(())
}

#[test]
fn cover_request_crops_the_source_and_keeps_the_centered_cell_rectangle()
-> Result<(), Box<dyn std::error::Error>> {
    let pixels = vec![10, 0, 0, 255, 20, 0, 0, 255, 30, 0, 0, 255, 40, 0, 0, 255];
    let source = ImageSource::rgba8(2, 2, pixels.into_boxed_slice())?;
    let request = ImageRequest::new(
        ImageId::new(14).ok_or("invalid image id")?,
        1,
        &source,
        Rect::new(2, 3, 1, 1),
        Fit::Cover,
        0,
        u8::MAX,
    );
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    layer.begin_frame();
    assert!(layer.submit(request));
    let output = layer.finish_frame();
    let output_text = text(output);
    let payload = output_text.split_once(';').map_or("", |(_, payload)| {
        payload
            .split_once('\u{1b}')
            .map_or(payload, |(payload, _)| payload)
    });
    assert!(output_text.contains("s=1,v=2"));
    assert_eq!(decode(payload), vec![10, 0, 0, 255, 30, 0, 0, 255]);
    assert!(output_text.contains("\x1b[4;3H"));
    Ok(())
}

#[test]
fn kitty_probe_enables_native_resolution_upload_for_the_placement()
-> Result<(), Box<dyn std::error::Error>> {
    let pixels = vec![255; 640 * 360 * 4];
    let source = ImageSource::rgba8(640, 360, pixels.into_boxed_slice())?;
    let request = ImageRequest::new(
        ImageId::new(15).ok_or("invalid image id")?,
        1,
        &source,
        Rect::new(2, 3, 30, 10),
        Fit::Cover,
        0,
        u8::MAX,
    );
    let reply = ProbeReply::from_replies(&ProbeEnv::default(), b"\x1b_Gi=31;OK\x1b\\\x1b[?62c");
    let mut layer = PixelLayer::new(PixelMode::from_caps(&reply.caps));
    layer.begin_frame();
    assert!(layer.submit(request));
    let output = text(layer.finish_frame());
    let commands: Vec<_> = output
        .split("\x1b\\")
        .filter(|command| !command.is_empty())
        .collect();
    let transmitted = *commands.first().ok_or("missing image upload")?;
    let placed = *commands
        .iter()
        .find(|command| command.contains("a=p"))
        .ok_or("missing placement")?;
    let dimension = |command: &str, key: &str| {
        command
            .split(',')
            .find_map(|field| field.strip_prefix(key))
            .and_then(|value| value.split([';', ',']).next())
            .and_then(|value| value.parse::<u32>().ok())
    };
    let sent_width = dimension(transmitted, "s=").ok_or("missing transmitted width")?;
    let sent_height = dimension(transmitted, "v=").ok_or("missing transmitted height")?;
    let placed_columns = dimension(placed, "c=").ok_or("missing placement columns")?;
    let placed_rows = dimension(placed, "r=").ok_or("missing placement rows")?;
    let placement_width_pixels = placed_columns * 10;
    let placement_height_pixels = placed_rows * 20;
    assert!(sent_width >= placement_width_pixels);
    assert!(sent_height >= placement_height_pixels);
    assert_eq!((sent_width, sent_height), (540, 360));
    Ok(())
}

fn immediate_layer(protocol: GraphicsProtocol) -> PixelLayer {
    let mut caps = Caps::default();
    caps.protocols.graphics = protocol;
    caps.cell_pixels = lunatui_term::CellPixels::new(1, 2);
    caps.background_rgb = Some([0, 0, 0]);
    PixelLayer::from_caps(&caps)
}

fn inline_pixels(output: &[u8]) -> Result<(u32, u32, Vec<u8>), Box<dyn std::error::Error>> {
    let output = std::str::from_utf8(output)?;
    let payload = output
        .split_once(':')
        .ok_or("payload")?
        .1
        .split_once('\x1b')
        .ok_or("end")?
        .0;
    let file = decode(payload);
    let mut reader = png::Decoder::new(std::io::Cursor::new(file)).read_info()?;
    let mut pixels = vec![0; reader.output_buffer_size().ok_or("size")?];
    let info = reader.next_frame(&mut pixels)?;
    Ok((info.width, info.height, pixels))
}

#[test]
fn immediate_cache_updates_generation_size_crop_and_opacity()
-> Result<(), Box<dyn std::error::Error>> {
    let red = ImageSource::rgba8(2, 2, [255, 0, 0, 255].repeat(4).into_boxed_slice())?;
    let green = ImageSource::rgba8(2, 2, [0, 255, 0, 255].repeat(4).into_boxed_slice())?;
    let wide = ImageSource::rgba8(
        4,
        2,
        [
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
        ]
        .repeat(2)
        .into_boxed_slice(),
    )?;
    let mut layer = immediate_layer(GraphicsProtocol::Iterm2);
    for (generation, source, width, fit, opacity, expected) in [
        (0, &red, 2, Fit::Stretch, 255, [255, 0, 0, 255].repeat(4)),
        (1, &green, 2, Fit::Stretch, 255, [0, 255, 0, 255].repeat(4)),
        (1, &green, 1, Fit::Stretch, 255, [0, 255, 0, 255].repeat(2)),
        (1, &wide, 1, Fit::Cover, 255, [0, 255, 0, 255].repeat(2)),
        (1, &wide, 1, Fit::Stretch, 255, [255, 0, 0, 255].repeat(2)),
        (1, &wide, 1, Fit::Stretch, 127, [255, 0, 0, 127].repeat(2)),
    ] {
        layer.begin_frame();
        assert!(layer.submit(ImageRequest::new(
            ImageId::new(7).ok_or("ID")?,
            generation,
            source,
            Rect::new(3, 4, width, 1),
            fit,
            0,
            opacity,
        )));
        let output = layer.finish_frame();
        assert!(output.starts_with(b"\x1b7\x1b[5;4H"));
        assert_eq!(inline_pixels(output)?, (u32::from(width), 2, expected));
    }
    Ok(())
}

#[test]
fn immediate_cache_forgets_omitted_and_cleared_images() -> Result<(), Box<dyn std::error::Error>> {
    let red = PixelImage::new(1, 1, &[255, 0, 0, 255]).ok_or("red")?;
    let blue = PixelImage::new(1, 1, &[0, 0, 255, 255]).ok_or("blue")?;
    let mut layer = immediate_layer(GraphicsProtocol::Iterm2);
    let area = Rect::new(0, 0, 1, 1);
    let first = frame(&mut layer, |layer| layer.image(7, 0, &red, area, 0));
    assert_eq!(
        inline_pixels(&first)?,
        (1, 2, vec![255, 0, 0, 255, 255, 0, 0, 255])
    );
    assert_eq!(frame(&mut layer, |_| {}), b"");
    let returned = frame(&mut layer, |layer| layer.image(7, 0, &blue, area, 0));
    assert_eq!(
        inline_pixels(&returned)?,
        (1, 2, vec![0, 0, 255, 255, 0, 0, 255, 255])
    );
    assert_eq!(layer.clear(), b"\x1b[1;1H ");
    let returned = frame(&mut layer, |layer| layer.image(7, 0, &red, area, 0));
    assert_eq!(
        inline_pixels(&returned)?,
        (1, 2, vec![255, 0, 0, 255, 255, 0, 0, 255])
    );
    Ok(())
}

#[test]
fn immediate_cache_separates_caller_ids_from_raster_slots() -> Result<(), Box<dyn std::error::Error>>
{
    let red = ImageSource::rgba8(1, 2, Box::new([255, 0, 0, 255, 255, 0, 0, 255]))?;
    let blue = ImageSource::rgba8(1, 2, Box::new([0, 0, 255, 255, 0, 0, 255, 255]))?;
    let image = PixelImage::new(1, 2, red.rgba8_pixels()).ok_or("image")?;
    let mut layer = immediate_layer(GraphicsProtocol::Iterm2);
    for x in [0, 3, 5] {
        layer.begin_frame();
        layer.image(1, 0, &image, Rect::new(x, 0, 1, 1), 0);
        assert!(layer.submit_raster(&blue, Rect::new(x, 1, 1, 1), 0));
        let output = text(layer.finish_frame());
        let mut payloads = output.split("\x1b]1337;").skip(1);
        assert_eq!(
            inline_pixels(payloads.next().ok_or("red payload")?.as_bytes())?,
            (1, 2, vec![255, 0, 0, 255, 255, 0, 0, 255])
        );
        assert_eq!(
            inline_pixels(payloads.next().ok_or("blue payload")?.as_bytes())?,
            (1, 2, vec![0, 0, 255, 255, 0, 0, 255, 255])
        );
        assert!(payloads.next().is_none());
        assert!(output.starts_with(&format!("\x1b7\x1b[1;{}H", x + 1)));
    }
    Ok(())
}

#[test]
fn immediate_protocols_retransmit_without_allocating_after_warmup()
-> Result<(), Box<dyn std::error::Error>> {
    let source = ImageSource::rgba8(2, 2, [255, 0, 0, 255].repeat(4).into_boxed_slice())?;
    let image = PixelImage::new(2, 2, source.rgba8_pixels()).ok_or("image")?;
    for protocol in [GraphicsProtocol::Iterm2, GraphicsProtocol::Sixel] {
        let mut layer = immediate_layer(protocol);
        let mut draw = || {
            layer.begin_frame();
            layer.image(1, 0, &image, Rect::new(0, 0, 2, 1), 0);
            assert!(layer.submit(ImageRequest::new(
                ImageId::new(2).ok_or("ID")?,
                0,
                &source,
                Rect::new(2, 0, 2, 1),
                Fit::Stretch,
                0,
                255,
            )));
            assert!(layer.submit_raster(&source, Rect::new(4, 0, 2, 1), 0));
            let output = layer.finish_frame();
            assert!(output.starts_with(b"\x1b7\x1b[1;1H"));
            assert!(output.ends_with(b"\x1b\\\x1b8"));
            Ok::<(), Box<dyn std::error::Error>>(())
        };
        draw()?;
        draw()?;
        let (result, stats) = ALLOC.measure(|| {
            for _ in 0..32 {
                draw()?;
            }
            Ok::<(), Box<dyn std::error::Error>>(())
        });
        result?;
        assert_eq!(
            (stats.allocations, stats.reallocations),
            (0, 0),
            "{protocol:?}"
        );
    }
    Ok(())
}

#[test]
fn inline_payload_is_a_real_png_with_measured_dimensions_and_original_colors()
-> Result<(), Box<dyn std::error::Error>> {
    let mut layer = immediate_layer(GraphicsProtocol::Iterm2);
    let source = ImageSource::rgba8(2, 2, [255, 0, 0, 255].repeat(4).into_boxed_slice())?;
    let id = ImageId::new(8).ok_or("ID")?;
    let area = Rect::new(3, 4, 2, 1);
    layer.begin_frame();
    assert!(layer.submit(ImageRequest::new(
        id,
        0,
        &source,
        area,
        Fit::Stretch,
        0,
        255
    )));
    assert!(layer.needs_cell_repaint());
    let output = text(layer.finish_frame());
    assert!(output.starts_with("\x1b7\x1b[5;4H\x1b]1337;File=inline=1;"));
    assert!(output.contains(";width=2;height=1;preserveAspectRatio=0:"));
    let payload = output
        .split_once(':')
        .ok_or("payload")?
        .1
        .split_once('\x1b')
        .ok_or("end")?
        .0;
    let file = decode(payload);
    let decoder = png::Decoder::new(std::io::Cursor::new(file));
    let mut reader = decoder.read_info()?;
    let mut pixels = vec![0; reader.output_buffer_size().ok_or("size")?];
    let info = reader.next_frame(&mut pixels)?;
    assert_eq!((info.width, info.height), (2, 2));
    assert_eq!(pixels, [255, 0, 0, 255].repeat(4));
    assert!(output.ends_with("\x1b\\\x1b8"));
    for opacity in [255, 128] {
        layer.begin_frame();
        assert!(layer.submit(ImageRequest::new(
            id,
            0,
            &source,
            area,
            Fit::Stretch,
            0,
            opacity,
        )));
        assert_eq!(layer.needs_cell_repaint(), opacity != 255);
        assert_ne!(layer.finish_frame(), [] as [u8; 0]);
    }
    layer.begin_frame();
    assert!(
        layer.needs_cell_repaint(),
        "omission still needs cell erasure"
    );
    assert_eq!(layer.finish_frame(), b"");
    assert!(!layer.needs_cell_repaint());
    Ok(())
}

#[test]
fn sixel_uses_actual_pixels_and_retransmits_unchanged_frames()
-> Result<(), Box<dyn std::error::Error>> {
    let mut layer = immediate_layer(GraphicsProtocol::Sixel);
    let image = PixelImage::new(1, 1, &[255, 0, 0, 255]).ok_or("image")?;
    let first = frame(&mut layer, |layer| {
        layer.image(7, 0, &image, Rect::new(0, 0, 2, 1), 0);
    });
    assert_eq!(
        text(&first),
        "\x1b7\x1b[1;1H\x1bP0;1;0q\"1;1;2;2#0;2;100;0;0#0BB$\x1b\\\x1b8"
    );
    let second = frame(&mut layer, |layer| {
        layer.image(7, 0, &image, Rect::new(0, 0, 2, 1), 0);
        assert!(!layer.needs_cell_repaint());
    });
    assert_eq!(first, second);
    let moved = frame(&mut layer, |layer| {
        layer.image(7, 0, &image, Rect::new(1, 1, 2, 1), 0);
        assert!(layer.needs_cell_repaint());
    });
    assert!(text(&moved).contains("\x1b[2;2H\x1bP0;1;0q"));
    Ok(())
}

#[test]
fn protocol_choice_and_rejection_keep_unsupported_paths_on_cells()
-> Result<(), Box<dyn std::error::Error>> {
    for graphics in [GraphicsProtocol::Iterm2, GraphicsProtocol::Sixel] {
        let mut caps = Caps::default();
        caps.protocols.graphics = graphics;
        assert_eq!(
            PixelMode::from_caps(&caps),
            PixelMode::Cells,
            "missing metrics"
        );
        caps.cell_pixels = lunatui_term::CellPixels::new(10, 20);
        assert!(PixelMode::from_caps(&caps).is_pixels());
        for multiplexer in [Multiplexer::Tmux, Multiplexer::Screen, Multiplexer::Both] {
            caps.identity.multiplexer = multiplexer;
            assert_eq!(PixelMode::from_caps(&caps), PixelMode::Cells);
        }
        let mut layer = immediate_layer(graphics);
        let source = ImageSource::rgba8(1, 1, Box::new([255, 0, 0, 255]))?;
        layer.begin_frame();
        assert!(!layer.submit(ImageRequest::new(
            lunatui_image::ImageId::new(2).ok_or("ID")?,
            0,
            &source,
            Rect::new(0, 0, 2, 1),
            Fit::Stretch,
            -1,
            255
        )));
        assert_eq!(layer.finish_frame(), b"");
        assert!(
            layer
                .pixel_target(Rect::new(0, 0, u16::MAX, u16::MAX))
                .is_none()
        );
    }
    Ok(())
}

fn placed_z(bytes: &str, id: u32) -> Option<i64> {
    let start = bytes.find(&format!("a=p,i={id},"))?;
    let rest = &bytes[start..];
    let z = rest.find("z=")? + 2;
    rest[z..].split(',').next()?.parse().ok()
}

#[test]
fn a_later_image_at_the_same_depth_stays_above_one_that_is_uploaded_again() {
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    let image = PixelImage::new(1, 1, &PIXEL);
    let scene = |layer: &mut PixelLayer, row_generation: u64| {
        text(&frame(layer, |layer| {
            if let Some(image) = image {
                layer.image(1, row_generation, &image, Rect::new(0, 0, 10, 1), 0);
                layer.image(2, 1, &image, Rect::new(4, 0, 3, 1), 0);
            }
        }))
    };
    let first = scene(&mut layer, 1);
    assert_eq!(placed_z(&first, 1), Some(0), "{first:?}");
    assert_eq!(placed_z(&first, 2), Some(1), "{first:?}");
    let second = scene(&mut layer, 2);
    assert!(
        second.contains("a=t,i=3,"),
        "the row is uploaded again with a higher id: {second:?}"
    );
    assert_eq!(placed_z(&second, 3), Some(0), "{second:?}");
    assert!(
        !second.contains("a=p,i=2,"),
        "the unchanged badge keeps its z-index above the row"
    );
}

#[test]
fn depth_orders_images_before_their_place_in_the_frame() {
    let mut layer = PixelLayer::new(PixelMode::Kitty);
    let image = PixelImage::new(1, 1, &PIXEL);
    let bytes = text(&frame(&mut layer, |layer| {
        if let Some(image) = image {
            layer.image(1, 1, &image, Rect::new(0, 0, 2, 1), 1);
            layer.image(2, 1, &image, Rect::new(0, 0, 2, 1), 0);
            layer.image(3, 1, &image, Rect::new(0, 0, 2, 1), -1);
        }
    }));
    let (deep, middle, under) = (
        placed_z(&bytes, 1),
        placed_z(&bytes, 2),
        placed_z(&bytes, 3),
    );
    assert_eq!((deep, middle, under), (Some(256), Some(1), Some(-254)));
}
