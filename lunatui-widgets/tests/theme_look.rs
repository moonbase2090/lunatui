// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use std::path::PathBuf;

use lunatui_core::{ClusterTable, Grid, Rect, Style};
use lunatui_runtime::{AccessibilityRole, Agent, HitId, HitMap, ScrollPosition, Selector};
use lunatui_test::{assert_golden, look_sections, palette_fingerprint};
use lunatui_theme::{Theme, Token, Variant, load_bundled, theme_from_toml};
use lunatui_widgets::{Block, ItemControls, List, Paragraph, RenderCx, VecSource, Widget};

fn golden(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/theme_look")
        .join(format!("{name}.{}.txt", palette_fingerprint()))
}

fn block_scene(area: Rect, grid: &mut Grid, clusters: &mut ClusterTable, theme: &Theme) {
    let mut cx = RenderCx::new(grid, clusters, theme);
    let block = Block::bordered()
        .title("Panel")
        .border_style(Style::new().fg(cx.token(Token::FocusRing)));
    block.render(area, &mut cx);
    let inner = block.inner(area);
    Paragraph::new("body").render(inner, &mut cx);
}

fn list_scene(area: Rect, grid: &mut Grid, clusters: &mut ClusterTable, theme: &Theme) {
    let mut cx = RenderCx::new(grid, clusters, theme);
    let rows = ["Inbox", "Drafts", "Sent", "Archive"]
        .iter()
        .map(|row| vec![(*row).to_owned()])
        .collect();
    let highlight = Style::new()
        .fg(cx.token(Token::Surface0))
        .bg(cx.token(Token::Accent));
    List::new(VecSource::from_rows(rows))
        .selected(Some(1))
        .highlight_style(highlight)
        .render(area, &mut cx);
}

fn classic_scenes(theme: &Theme) -> String {
    let mut out = look_sections("block", theme, 12, 4, block_scene);
    out.push_str(&look_sections("list", theme, 10, 6, list_scene));
    out
}

#[test]
fn themes_without_look_tables_draw_as_before() -> Result<(), lunatui_theme::ThemeLoadError> {
    let builtin = Theme::builtin(Variant::Dark);
    let expected = classic_scenes(&builtin);
    assert_eq!(assert_golden(&golden("classic"), &expected), Ok(()));
    let classic = load_bundled("classic")?.for_background(Some(true));
    assert_eq!(classic_scenes(&classic), expected, "classic preset");
    let v1 = theme_from_toml("variant = \"dark\"\n[tokens]\n")?;
    assert_eq!(classic_scenes(&v1), expected, "v1 file with no tokens");
    Ok(())
}

fn themed(tables: &str) -> Theme {
    let parsed = theme_from_toml(&format!("variant = \"dark\"\n{tables}\n"));
    assert!(parsed.is_ok(), "test theme parses: {parsed:?}");
    parsed.unwrap_or_else(|_| Theme::builtin(Variant::Dark))
}

fn styled_block(focused: bool) -> impl Fn(Rect, &mut Grid, &mut ClusterTable, &Theme) {
    move |area, grid, clusters, theme| {
        let mut cx = RenderCx::new(grid, clusters, theme);
        let block = Block::bordered()
            .title("Panel")
            .border_style(Style::new().fg(cx.token(Token::TextPrimary)))
            .focused(focused);
        block.render(area, &mut cx);
        let inner = block.inner_for(area, theme);
        Paragraph::new("body").render(inner, &mut cx);
    }
}

fn rows_of(
    theme: &Theme,
    width: u16,
    height: u16,
    draw: impl Fn(Rect, &mut Grid, &mut ClusterTable, &Theme),
) -> Vec<String> {
    let mut grid = Grid::new(width, height);
    let mut clusters = ClusterTable::new();
    draw(
        Rect::new(0, 0, width, height),
        &mut grid,
        &mut clusters,
        theme,
    );
    (0..height)
        .map(|y| grid.row_display(y, &clusters))
        .collect()
}

const BORDERS: [&str; 4] = ["none", "thin", "thick", "double"];
const RADII: [&str; 2] = ["square", "rounded"];
const FOCUS_STYLES: [&str; 6] = ["outline", "thick", "glow", "underline", "bracket", "bar"];

#[test]
fn every_border_and_radius_matches_its_golden() {
    let mut out = String::new();
    for border in BORDERS {
        for radius in RADII {
            let theme = themed(&format!(
                "[shape]\nborder = \"{border}\"\nradius = \"{radius}\""
            ));
            let scene = format!("block border={border} radius={radius}");
            out.push_str(&look_sections(&scene, &theme, 12, 4, styled_block(false)));
        }
    }
    let ascii = themed("[shape]\nradius = \"rounded\"\nglyphs = \"ascii\"");
    out.push_str(&look_sections(
        "block glyphs=ascii",
        &ascii,
        12,
        4,
        styled_block(false),
    ));
    assert_eq!(assert_golden(&golden("shape"), &out), Ok(()));
}

#[test]
fn border_glyphs_follow_the_shape() {
    let top = |tables: &str| rows_of(&themed(tables), 8, 3, styled_block(false))[0].clone();
    assert_eq!(top("[shape]\nradius = \"square\""), "┌Panel─┐");
    assert_eq!(top("[shape]\nradius = \"rounded\""), "╭Panel─╮");
    assert_eq!(
        top("[shape]\nborder = \"thick\"\nradius = \"rounded\""),
        "┏Panel━┓"
    );
    assert_eq!(top("[shape]\nborder = \"double\""), "╔Panel═╗");
    assert_eq!(top("[shape]\nborder = \"none\""), " Panel  ");
    assert_eq!(top("[shape]\nglyphs = \"ascii\""), "+Panel-+");
    let none = rows_of(
        &themed("[shape]\nborder = \"none\""),
        8,
        3,
        styled_block(false),
    );
    assert_eq!(
        none[1], " body   ",
        "a blank border keeps its cells, so content does not move"
    );
}

#[test]
fn an_explicit_border_type_wins_over_the_shape_but_not_over_ascii() {
    let draw = |area: Rect, grid: &mut Grid, clusters: &mut ClusterTable, theme: &Theme| {
        let mut cx = RenderCx::new(grid, clusters, theme);
        Block::bordered()
            .border_type(lunatui_widgets::BorderType::Double)
            .render(area, &mut cx);
    };
    let rounded = themed("[shape]\nradius = \"rounded\"\nborder = \"thin\"");
    assert_eq!(rows_of(&rounded, 4, 2, draw)[0], "╔══╗");
    let ascii = themed("[shape]\nglyphs = \"ascii\"");
    assert_eq!(rows_of(&ascii, 4, 2, draw)[0], "+--+");
}

#[test]
fn every_focus_style_matches_its_golden() {
    let mut out = String::new();
    for style in FOCUS_STYLES {
        let theme = themed(&format!("[focus]\nstyle = \"{style}\"\nglow = 40"));
        out.push_str(&look_sections(
            &format!("block focus={style}"),
            &theme,
            12,
            4,
            styled_block(true),
        ));
    }
    let high = themed("contrast = \"high\"");
    out.push_str(&look_sections(
        "block contrast=high",
        &high,
        12,
        4,
        styled_block(true),
    ));
    let ascii = themed("[shape]\nglyphs = \"ascii\"\n[focus]\nstyle = \"bar\"");
    out.push_str(&look_sections(
        "block focus=bar glyphs=ascii",
        &ascii,
        12,
        4,
        styled_block(true),
    ));
    assert_eq!(assert_golden(&golden("focus"), &out), Ok(()));
}

#[test]
fn focus_styles_mark_only_the_focused_block() {
    let classic = Theme::builtin(Variant::Dark);
    assert_eq!(
        look_sections("b", &classic, 12, 4, styled_block(true)),
        look_sections("b", &classic, 12, 4, styled_block(false)),
        "the classic look has no block focus style"
    );
    for style in FOCUS_STYLES {
        let theme = themed(&format!("[focus]\nstyle = \"{style}\""));
        assert_ne!(
            look_sections("b", &theme, 12, 4, styled_block(true)),
            look_sections("b", &theme, 12, 4, styled_block(false)),
            "{style} marks focus"
        );
    }
    let thick = rows_of(
        &themed("[focus]\nstyle = \"thick\""),
        8,
        3,
        styled_block(true),
    );
    assert_eq!(thick[0], "┏Panel━┓");
    let bar = rows_of(
        &themed("[focus]\nstyle = \"bar\""),
        8,
        3,
        styled_block(true),
    );
    assert!(bar.iter().all(|row| row.starts_with('▌')), "{bar:?}");
    let bracket = rows_of(
        &themed("[focus]\nstyle = \"bracket\""),
        8,
        3,
        styled_block(true),
    );
    assert_eq!(bracket[1], "[body  ]");
    let underline = rows_of(
        &themed("[focus]\nstyle = \"underline\""),
        8,
        3,
        styled_block(true),
    );
    assert_eq!(underline[2], "━━━━━━━━");
}

#[test]
fn glow_tints_the_border_in_truecolor_only() {
    let theme = themed("[focus]\nstyle = \"glow\"\nglow = 50\ncolor = \"accent\"");
    let snap = look_sections("b", &theme, 6, 3, styled_block(true));
    let truecolor = snap.split("## b 256").next().unwrap_or_default();
    let surface = theme.resolve(Token::Surface0);
    let accent = theme.resolve(Token::Accent);
    let tint = lunatui_theme::look::mix_rgb(surface, accent, 50);
    assert!(tint.is_some(), "the classic palette is RGB");
    let tint = tint.unwrap_or_default();
    assert!(
        truecolor.contains(&format!("0:0-0 {accent:?} {tint:?}")),
        "{truecolor}"
    );
    let ansi16 = snap.split("## b 16").nth(1).unwrap_or_default();
    assert!(
        !ansi16.contains("Rgb("),
        "16 colors cannot be tinted: {ansi16}"
    );
}

fn density_scene(area: Rect, grid: &mut Grid, clusters: &mut ClusterTable, theme: &Theme) {
    let top = Rect::new(area.x, area.y, area.width, 5);
    styled_block(false)(top, grid, clusters, theme);
    let rest = Rect::new(area.x, area.y + 5, area.width, area.height - 5);
    list_scene(rest, grid, clusters, theme);
}

#[test]
fn every_density_matches_its_golden() {
    let mut out = String::new();
    for scale in ["compact", "comfortable", "spacious"] {
        let theme = themed(&format!("[density]\nscale = \"{scale}\""));
        out.push_str(&look_sections(
            &format!("block+list density={scale}"),
            &theme,
            12,
            13,
            density_scene,
        ));
    }
    assert_eq!(assert_golden(&golden("density"), &out), Ok(()));
}

#[test]
fn density_changes_padding_and_list_rows() {
    let spacious = themed("[density]\nscale = \"spacious\"");
    let rows = rows_of(&spacious, 12, 13, density_scene);
    assert_eq!(
        rows[1], "│          │",
        "pad_y keeps the first inner row empty"
    );
    assert_eq!(
        rows[2], "│  body    │",
        "pad_x insets the text by two columns"
    );
    assert_eq!(rows[5].trim_end(), "  Inbox");
    assert_eq!(rows[6].trim_end(), "", "one blank row after each item");
    assert_eq!(rows[7].trim_end(), "  Drafts");
    let compact = themed("[density]\nscale = \"compact\"");
    let rows = rows_of(&compact, 12, 13, density_scene);
    assert_eq!(rows[1], "│body      │");
    assert_eq!(rows[6].trim_end(), "Drafts");
    let list = List::new(VecSource::from_rows(vec![
        vec!["a".into()],
        vec!["b".into()],
    ]));
    let area = Rect::new(0, 0, 4, 4);
    assert_eq!(
        list.row_areas_for(area, &spacious),
        vec![(0, Rect::new(0, 0, 4, 1)), (1, Rect::new(0, 2, 4, 1))]
    );
    assert_eq!(
        list.row_areas_for(area, &Theme::builtin(Variant::Dark)),
        list.row_areas(area)
    );
    let padded = Block::bordered().padding(lunatui_widgets::Padding::ZERO);
    assert_eq!(
        padded.inner_for(Rect::new(0, 0, 10, 6), &spacious),
        Rect::new(1, 1, 8, 4),
        "an explicit padding wins over the theme"
    );
}

fn selection_scene(area: Rect, grid: &mut Grid, clusters: &mut ClusterTable, theme: &Theme) {
    let mut cx = RenderCx::new(grid, clusters, theme);
    let rows = ["Inbox", "Drafts", "Sent"]
        .iter()
        .map(|row| vec![(*row).to_owned()])
        .collect();
    List::new(VecSource::from_rows(rows))
        .selected(Some(1))
        .render(area, &mut cx);
}

#[test]
fn every_selection_style_and_marker_matches_its_golden() {
    let mut out = String::new();
    for selection in ["fill", "marker", "reverse"] {
        let theme = themed(&format!("[controls]\nselection = \"{selection}\""));
        out.push_str(&look_sections(
            &format!("list selection={selection}"),
            &theme,
            10,
            3,
            selection_scene,
        ));
    }
    let marker = themed("[focus]\nmarker = \"›\"\ncolor = \"accent\"");
    out.push_str(&look_sections(
        "list marker=›",
        &marker,
        10,
        3,
        selection_scene,
    ));
    let ascii = themed("[shape]\nglyphs = \"ascii\"\n[controls]\nselection = \"marker\"");
    out.push_str(&look_sections(
        "list selection=marker glyphs=ascii",
        &ascii,
        10,
        3,
        selection_scene,
    ));
    assert_eq!(assert_golden(&golden("selection"), &out), Ok(()));
}

#[test]
fn selection_marker_sits_in_a_gutter_on_the_selected_row() {
    let theme = themed("[controls]\nselection = \"marker\"");
    let rows = rows_of(&theme, 10, 3, selection_scene);
    assert_eq!(rows, ["  Inbox   ", "▌ Drafts  ", "  Sent    "]);
    let ascii = themed("[shape]\nglyphs = \"ascii\"\n[focus]\nmarker = \"▌\"");
    assert_eq!(rows_of(&ascii, 10, 3, selection_scene)[1], "> Drafts  ");
    let classic = rows_of(&Theme::builtin(Variant::Dark), 10, 3, selection_scene);
    assert_eq!(classic, ["Inbox     ", "Drafts    ", "Sent      "]);
}

fn named_list_scroll(theme: &Theme, offset: usize) -> (Option<ScrollPosition>, Vec<usize>, usize) {
    let rows = (0..20).map(|row| vec![format!("Item {row:02}")]).collect();
    let list = List::new(VecSource::from_rows(rows))
        .offset(offset)
        .controls(ItemControls::new(HitId(200)))
        .scroll_control(HitId(50), "Items");
    let area = Rect::new(0, 0, 16, 5);
    let mut grid = Grid::new(16, 5);
    let mut clusters = ClusterTable::new();
    let mut hits = HitMap::new();
    let mut cx = RenderCx::new(&mut grid, &mut clusters, theme).hit_map(&mut hits);
    list.render(area, &mut cx);
    let drawn = list
        .row_areas_for(area, theme)
        .into_iter()
        .map(|(index, _)| index)
        .collect();
    let capacity = list.visible_items_for(area, theme);
    let snapshot = Agent::snapshot(&hits, None);
    let scroll = snapshot
        .find(Selector::new(AccessibilityRole::List, "Items"))
        .ok()
        .flatten()
        .and_then(|control| control.scroll);
    (scroll, drawn, capacity)
}

#[test]
fn the_scroll_control_counts_items_not_padded_rows() {
    let padded = themed("[density]\npad_y = 1");
    let (scroll, drawn, capacity) = named_list_scroll(&padded, 17);
    assert_eq!(
        drawn,
        [17, 18, 19],
        "rows 0, 2 and 4 hold the last three items"
    );
    assert_eq!(capacity, 3);
    assert_eq!(scroll, Some(ScrollPosition::new(17, 3, 20)));
    assert_eq!(scroll.map(|position| position.offset), Some(17));

    let classic = Theme::builtin(Variant::Dark);
    let (scroll, drawn, capacity) = named_list_scroll(&classic, 15);
    assert_eq!(drawn, [15, 16, 17, 18, 19]);
    assert_eq!(capacity, 5);
    assert_eq!(scroll, Some(ScrollPosition::new(15, 5, 20)));
}
