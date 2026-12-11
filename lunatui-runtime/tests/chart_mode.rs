// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use lunatui_core::subcell::GlyphCapabilities;
use lunatui_runtime::{ChartCapabilities, ChartRenderMode as Mode, ChartRenderState};
use lunatui_term::{Multiplexer, ProbeEnv, ProbeReply};

#[test]
fn terminal_profiles_use_probe_replies_and_detect_placeholder_connections() {
    let kitty = b"\x1b_Gi=31;OK\x1b\\\x1b[?62c";
    let sixel = b"\x1b[?62;4c";
    let iterm = b"\x1bP>|iTerm2(3.5)\x1b\\\x1b]1337;Capabilities=FF\x1b\\\x1b[?62c";
    for (env, replies, expected, draws_blocks, placeholders) in [
        (
            ProbeEnv::default().term_program("kitty"),
            kitty.as_slice(),
            Some(Mode::Kitty),
            true,
            false,
        ),
        (
            ProbeEnv::default().term_program("WezTerm"),
            sixel.as_slice(),
            Some(Mode::Sixel),
            true,
            false,
        ),
        (
            ProbeEnv::default().term_program("Ghostty"),
            b"".as_slice(),
            None,
            true,
            false,
        ),
        (
            ProbeEnv::default().term_program("iTerm2"),
            iterm.as_slice(),
            Some(Mode::Iterm2),
            false,
            false,
        ),
        (
            ProbeEnv::default().multiplexer(Multiplexer::Tmux),
            kitty.as_slice(),
            None,
            false,
            true,
        ),
        (
            ProbeEnv::default().term_program("prismattyc").pmux(true),
            kitty.as_slice(),
            Some(Mode::Kitty),
            false,
            true,
        ),
        (
            ProbeEnv::default().pmux(true),
            sixel.as_slice(),
            None,
            false,
            true,
        ),
        (
            ProbeEnv::default().multiplexer(Multiplexer::Screen),
            kitty.as_slice(),
            None,
            false,
            false,
        ),
        (ProbeEnv::default(), b"".as_slice(), None, false, false),
    ] {
        let caps = ChartCapabilities::from_terminal(&ProbeReply::from_replies(&env, replies).caps);
        let state =
            ChartRenderState::resolve(Mode::Auto, caps, &[Mode::Kitty, Mode::Sixel, Mode::Iterm2]);
        assert_eq!(state.effective(), expected, "{env:?}");
        assert_eq!(caps.raster_mode(), expected, "{env:?}");
        assert_eq!(caps.terminal_draws_blocks(), draws_blocks, "{env:?}");
        assert_eq!(caps.kitty_needs_placeholders(), placeholders, "{env:?}");
        assert_eq!(
            caps.direct_raster_mode(),
            expected.filter(|_| !placeholders),
            "{env:?}"
        );
    }
}

#[test]
fn every_unsupported_request_moves_down_to_an_available_renderer() {
    let caps = ChartCapabilities::default()
        .with_glyphs(GlyphCapabilities::default().blocks(true).sextants(true));
    let renderers = [
        Mode::LumenVector,
        Mode::Kitty,
        Mode::Sixel,
        Mode::Iterm2,
        Mode::Octants,
        Mode::DiagonalWedges,
        Mode::Sextants,
        Mode::BlendedEighths,
        Mode::PlainEighths,
        Mode::Braille,
        Mode::TwoColorHalfBlocks,
    ];
    for (requested, expected) in [
        (Mode::LumenVector, Some(Mode::Sextants)),
        (Mode::Kitty, Some(Mode::Sextants)),
        (Mode::Sixel, Some(Mode::Sextants)),
        (Mode::Iterm2, Some(Mode::Sextants)),
        (Mode::Octants, Some(Mode::Sextants)),
        (Mode::DiagonalWedges, Some(Mode::Sextants)),
        (Mode::BlendedEighths, Some(Mode::PlainEighths)),
        (Mode::Braille, Some(Mode::TwoColorHalfBlocks)),
    ] {
        let state = ChartRenderState::resolve(requested, caps, &renderers);
        assert_eq!(state.requested(), requested);
        assert_eq!(state.effective(), expected, "{requested:?}");
        assert_eq!(
            state.supported().collect::<Vec<_>>(),
            [Mode::Sextants, Mode::PlainEighths, Mode::TwoColorHalfBlocks]
        );
    }
    for requested in [Mode::Auto].into_iter().chain(renderers) {
        assert_eq!(
            ChartRenderState::resolve(requested, caps, &[]).effective(),
            None,
            "{requested:?}"
        );
    }
}

#[test]
fn auto_skips_unimplemented_modes_and_modes_reserved_for_explicit_requests() {
    let caps = ChartCapabilities::default()
        .with_lumen_vector(true)
        .with_glyphs(
            GlyphCapabilities::default()
                .octants(true)
                .braille(true)
                .blocks(true),
        );
    let available = [Mode::PlainEighths, Mode::TwoColorHalfBlocks, Mode::Braille];
    let auto = ChartRenderState::resolve(Mode::Auto, caps, &available);
    assert_eq!(auto.effective(), Some(Mode::PlainEighths));
    assert_eq!(
        auto.supported().collect::<Vec<_>>(),
        [Mode::PlainEighths, Mode::Braille, Mode::TwoColorHalfBlocks]
    );
    assert_eq!(
        ChartRenderState::resolve(Mode::Auto, caps, &available[1..]).effective(),
        None
    );
    assert_eq!(
        ChartRenderState::resolve(Mode::Braille, caps, &available).effective(),
        Some(Mode::Braille)
    );
    assert_eq!(
        ChartRenderState::resolve(Mode::Auto, caps, &[Mode::Octants, Mode::LumenVector])
            .effective(),
        Some(Mode::LumenVector)
    );
}

#[test]
fn reported_versions_enable_their_built_in_glyph_families() {
    for (reply, expected) in [
        (
            b"\x1bP>|kitty(0.40.0)\x1b\\".as_slice(),
            &[
                Mode::Octants,
                Mode::DiagonalWedges,
                Mode::Sextants,
                Mode::PlainEighths,
                Mode::Braille,
                Mode::TwoColorHalfBlocks,
            ][..],
        ),
        (
            b"\x1bP>|kitty(0.39.0)\x1b\\".as_slice(),
            &[Mode::PlainEighths, Mode::TwoColorHalfBlocks][..],
        ),
        (
            b"\x1bP>|ghostty 1.2.0\x1b\\".as_slice(),
            &[
                Mode::Octants,
                Mode::DiagonalWedges,
                Mode::Sextants,
                Mode::PlainEighths,
                Mode::TwoColorHalfBlocks,
            ][..],
        ),
        (
            b"\x1bP>|WezTerm 20240203-110809-5046fc22\x1b\\".as_slice(),
            &[
                Mode::Sextants,
                Mode::PlainEighths,
                Mode::Braille,
                Mode::TwoColorHalfBlocks,
            ][..],
        ),
    ] {
        let caps = ChartCapabilities::from_terminal(
            &ProbeReply::from_replies(&ProbeEnv::default(), reply).caps,
        );
        assert_eq!(caps.supported().collect::<Vec<_>>(), expected);
    }
}
