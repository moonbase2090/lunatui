// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use std::error::Error;

use lunatui_core::{Attrs, ClusterTable, Color, Grid, Rect, Style};
use lunatui_image::{ImageRequest, ImageSink, ImageSource, PixelSize, PixelTarget};
use lunatui_runtime::{
    AccessibilityRole as Role, Action, Agent, HitId, HitMap, RenderMode, Selector,
};
use lunatui_theme::{Theme, Token, Variant};
use lunatui_widgets::{
    Accordion, AccordionSection, Alignment, Block, BorderType, Borders, ItemControls, RenderCx,
    TabMove, Tabs, TabsDrag, Widget,
};

const CELL: (u32, u32) = (16, 32);
const BACK: Color = Color::Rgb(10, 20, 30);
const BLUE: Color = Color::Rgb(60, 120, 250);
const GREEN: Color = Color::Rgb(40, 200, 90);

struct Host {
    accept: bool,
    underlay: bool,
    images: Vec<(Rect, i32, ImageSource)>,
}

impl Host {
    const fn new(accept: bool, underlay: bool) -> Self {
        Self {
            accept,
            underlay,
            images: Vec::new(),
        }
    }
}

impl ImageSink for Host {
    fn supports_pixels(&self) -> bool {
        true
    }
    fn pixel_target(&self, area: Rect) -> Option<PixelTarget> {
        Some(PixelTarget::new(
            PixelSize::new(
                u32::from(area.width) * CELL.0,
                u32::from(area.height) * CELL.1,
            )?,
            self.underlay,
            Some([10, 20, 30]),
        ))
    }
    fn submit(&mut self, _: ImageRequest<'_>) -> bool {
        false
    }
    fn submit_raster(&mut self, source: &ImageSource, area: Rect, depth: i32) -> bool {
        if self.accept {
            self.images.push((area, depth, source.clone()));
        }
        self.accept
    }
}

fn theme() -> Theme {
    Theme::builtin(Variant::Dark)
}

fn render(
    widget: &dyn Widget,
    area: Rect,
    mode: RenderMode,
    host: Option<&mut Host>,
    hits: Option<&mut HitMap>,
) -> (Grid, ClusterTable) {
    let theme = theme();
    let mut grid = Grid::new(area.x + area.width + 2, area.y + area.height + 1);
    let mut clusters = ClusterTable::new();
    let all = Rect::new(0, 0, grid.width(), grid.height());
    grid.fill(all, Style::new().bg(BACK), 'x', &mut clusters);
    let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme).render_mode(mode);
    if let Some(host) = host {
        cx = cx.image_sink(host);
    }
    if let Some(hits) = hits {
        cx = cx.hit_map(hits);
    }
    widget.render(area, &mut cx);
    (grid, clusters)
}

fn cells(grid: &Grid) -> Vec<u128> {
    (0..grid.height())
        .flat_map(|y| (0..grid.width()).map(move |x| (x, y)))
        .map(|(x, y)| grid.cell_bits(x, y))
        .collect()
}

fn pixel(image: &ImageSource, x: u32, y: u32) -> [u8; 3] {
    let index = usize::try_from((y * image.size().width() + x) * 4).unwrap_or(usize::MAX);
    let bytes = image.rgba8_pixels();
    [bytes[index], bytes[index + 1], bytes[index + 2]]
}

fn rgb(color: Color) -> [u8; 3] {
    match color {
        Color::Rgb(red, green, blue) => [red, green, blue],
        _ => [0, 0, 0],
    }
}

fn token(token: Token) -> [u8; 3] {
    rgb(theme().resolve(token))
}

fn inked(
    image: &ImageSource,
    x: std::ops::Range<u32>,
    y: std::ops::Range<u32>,
    not: [u8; 3],
) -> usize {
    y.flat_map(|y| x.clone().map(move |x| (x, y)))
        .filter(|&(x, y)| pixel(image, x, y) != not)
        .count()
}

fn same_cells_unless_painted(widget: &dyn Widget, area: Rect) {
    let (cell, _) = render(widget, area, RenderMode::Cell, None, None);
    let (plain, _) = render(widget, area, RenderMode::Graphite, None, None);
    assert_eq!(cells(&plain), cells(&cell), "Graphite mode without a sink");
    let (declined, _) = render(
        widget,
        area,
        RenderMode::Graphite,
        Some(&mut Host::new(false, true)),
        None,
    );
    assert_eq!(cells(&declined), cells(&cell), "a declining sink");
    let (cell_with_sink, _) = render(
        widget,
        area,
        RenderMode::Cell,
        Some(&mut Host::new(true, true)),
        None,
    );
    assert_eq!(
        cells(&cell_with_sink),
        cells(&cell),
        "Cell mode with a sink"
    );
}

fn sections(open_first: bool) -> Accordion {
    Accordion::new([
        AccordionSection::new("Details", 2)
            .open(open_first)
            .badge("3"),
        AccordionSection::new("Notes", 1),
    ])
}

#[test]
fn every_widget_keeps_its_cell_output_when_pixels_are_not_shown() {
    let styled = Style::new().fg(GREEN);
    let tabs = [
        Tabs::new(["Inbox", "Drafts", "Sent"]).select(1),
        Tabs::new(["Inbox", "Drafts"]).indent(2).style(styled),
        Tabs::new(["Inbox", "Drafts", "Sent"])
            .select(2)
            .boxed(styled, styled),
    ];
    for strip in &tabs {
        same_cells_unless_painted(strip, Rect::new(1, 1, 24, 3));
        same_cells_unless_painted(strip, Rect::new(0, 0, 9, 1));
    }
    for focus in [None, Some(0), Some(1)] {
        same_cells_unless_painted(&sections(true).focus(focus), Rect::new(1, 0, 20, 5));
    }
    let blocks = [
        Block::bordered().title("Deploy"),
        Block::bordered()
            .border_type(BorderType::Rounded)
            .title_top_aligned("Right", Alignment::Right)
            .title("Left"),
        Block::new()
            .borders(Borders::TOP | Borders::BOTTOM)
            .title("Partial"),
    ];
    for block in &blocks {
        same_cells_unless_painted(block, Rect::new(1, 1, 18, 5));
    }
}

#[test]
fn a_tab_strip_draws_one_smooth_image_with_the_selected_tab_raised() {
    let area = Rect::new(1, 1, 24, 1);
    let surface = token(Token::Surface1);
    for selected in [0, 1, 2] {
        let tabs = Tabs::new(["Inbox", "Drafts", "Sent"]).select(selected);
        let mut host = Host::new(true, false);
        let (grid, clusters) = render(&tabs, area, RenderMode::Graphite, Some(&mut host), None);
        assert_eq!(host.images.len(), 1, "one image for the strip");
        let (at, depth, image) = &host.images[0];
        assert_eq!((*at, *depth), (area, 0));
        assert_eq!(
            grid.row_display(1, &clusters).trim_matches('x').trim(),
            "",
            "the cells under the image are blank"
        );
        let slots = tabs.tab_areas(area);
        let edge = |index: usize| (u32::from(slots[index].1.x - area.x) * CELL.0).saturating_sub(4);
        let raised: Vec<bool> = (0..3)
            .map(|index| pixel(image, edge(index).max(1), CELL.1 / 2) == surface)
            .collect();
        for (index, raised) in raised.iter().enumerate() {
            assert_eq!(
                *raised,
                index == selected,
                "tab {index} with {selected} selected"
            );
        }
        let text = |index: usize| {
            let left = edge(index);
            inked(image, left..left + 60, 6..26, surface)
        };
        assert!(text(selected) > 30, "the selected title is drawn");
    }
}

#[test]
fn a_boxed_strip_draws_its_track_on_the_label_row_and_leaves_the_rows_around_it() {
    let area = Rect::new(1, 1, 24, 3);
    let tabs = Tabs::new(["Inbox", "Drafts"]).boxed(Style::new().fg(BLUE), Style::new().fg(BLUE));
    let mut host = Host::new(true, false);
    render(&tabs, area, RenderMode::Graphite, Some(&mut host), None);
    assert_eq!(host.images.len(), 1);
    let (at, _, image) = &host.images[0];
    assert_eq!(*at, area);
    let width = image.size().width();
    let back = [10, 20, 30];
    assert_eq!(
        inked(image, 0..width, 0..CELL.1, back),
        0,
        "the row above is blank"
    );
    assert_eq!(
        inked(image, 0..width, CELL.1 * 2..CELL.1 * 3, back),
        0,
        "the row below is blank"
    );
    assert_eq!(
        pixel(image, 40, CELL.1 + CELL.1 / 2),
        token(Token::Surface1),
        "the selected tab is raised on the label row"
    );
    assert_ne!(pixel(image, 40, CELL.1 + CELL.1 / 2), back);
}

#[test]
fn accordion_headers_turn_their_chevron_and_mark_the_focused_one() {
    let area = Rect::new(0, 0, 24, 4);
    let render_one = |accordion: &Accordion| {
        let mut host = Host::new(true, false);
        render(accordion, area, RenderMode::Graphite, Some(&mut host), None);
        host.images
    };
    let open = render_one(&sections(true).focus(Some(1)));
    let closed = render_one(&sections(false).focus(Some(1)));
    assert_eq!(open.len(), 2, "one image per header");
    assert_eq!(closed.len(), 2);
    let chevron = |images: &[(Rect, i32, ImageSource)]| {
        let image = &images[0].2;
        (0..CELL.1)
            .flat_map(|y| (0..CELL.0 * 2).map(move |x| (x, y)))
            .map(|(x, y)| pixel(image, x, y))
            .collect::<Vec<_>>()
    };
    assert_ne!(
        chevron(&open),
        chevron(&closed),
        "open and closed carets differ"
    );
    let back = pixel(&open[0].2, 1, 1);
    let ink_row = |image: &ImageSource, y: u32| inked(image, 8..26, y..y + 1, back);
    let ink_column = |image: &ImageSource, x: u32| inked(image, x..x + 1, 6..26, back);
    assert!(
        ink_row(&open[0].2, 13) > ink_row(&open[0].2, 19) + 4,
        "an open caret points down: wide above, narrow below"
    );
    assert!(
        ink_column(&closed[0].2, 13) > ink_column(&closed[0].2, 19) + 4,
        "a closed caret points right: tall on the left, short on the right"
    );
    assert!(
        ink_column(&open[0].2, 13) <= ink_column(&open[0].2, 19) + 4,
        "an open caret is not a right-pointing one"
    );
    assert!(
        ink_row(&closed[0].2, 13) <= ink_row(&closed[0].2, 19) + 4,
        "a closed caret is not a down-pointing one"
    );
    let accent = token(Token::Accent);
    assert_eq!(
        pixel(&open[1].2, 1, CELL.1 / 2),
        accent,
        "the focused header has a bar"
    );
    assert_ne!(
        pixel(&open[0].2, 1, CELL.1 / 2),
        accent,
        "an unfocused one does not"
    );
    let badge = |images: &[(Rect, i32, ImageSource)]| {
        let image = &images[0].2;
        inked(
            image,
            image.size().width() - 40..image.size().width(),
            6..26,
            token(Token::Surface0),
        )
    };
    assert!(badge(&open) > 20, "the badge is drawn at the right edge");
}

#[test]
fn a_block_draws_a_hairline_card_under_its_text_with_the_title_cut_into_the_line() {
    let area = Rect::new(1, 1, 20, 5);
    let block = Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(Style::new().fg(BLUE))
        .title_style(Style::new().fg(GREEN))
        .title_inset(2)
        .title("Deploy");
    let mut host = Host::new(true, true);
    let (grid, clusters) = render(&block, area, RenderMode::Graphite, Some(&mut host), None);
    assert_eq!(host.images.len(), 1);
    let (at, depth, image) = &host.images[0];
    assert_eq!((*at, *depth), (area, -1), "under the cell text");
    for row in 1..6 {
        let text = grid.row_display(row, &clusters);
        assert!(!text.contains(['╭', '│', '─', 'D']), "row {row}: {text:?}");
    }
    let blue = rgb(BLUE);
    assert_eq!(pixel(image, 9, CELL.1 * 3), blue, "the left edge");
    assert_eq!(
        pixel(image, 20 * CELL.0 - 9, CELL.1 * 3),
        blue,
        "the right edge"
    );
    assert_eq!(
        pixel(image, 30, CELL.1 / 2),
        blue,
        "the top line before the title"
    );
    let title_left = 3 * CELL.0;
    assert_eq!(
        pixel(image, title_left - 3, CELL.1 / 2),
        [10, 20, 30],
        "the line stops short of the title"
    );
    let green = rgb(GREEN);
    let drawn = (CELL.1 / 4..CELL.1 * 3 / 4)
        .flat_map(|y| (title_left..title_left + 90).map(move |x| (x, y)))
        .filter(|&(x, y)| pixel(image, x, y) == green)
        .count();
    assert!(drawn > 40, "the title is drawn in its own color: {drawn}");
}

#[test]
fn a_block_whose_sink_cannot_put_pixels_under_text_draws_cells() {
    let area = Rect::new(1, 1, 20, 5);
    let block = Block::bordered().title("Deploy");
    let mut host = Host::new(true, false);
    let (grid, clusters) = render(&block, area, RenderMode::Graphite, Some(&mut host), None);
    assert_eq!(host.images.len(), 0);
    assert!(grid.row_display(1, &clusters).contains('┌'));
    let mut partial = Host::new(true, true);
    render(
        &Block::new().borders(Borders::TOP).title("Top"),
        area,
        RenderMode::Graphite,
        Some(&mut partial),
        None,
    );
    assert!(
        partial.images.is_empty(),
        "a block without all four edges stays in cells"
    );
}

fn controls(first: u32) -> ItemControls {
    ItemControls::new(HitId(first))
}

#[test]
fn an_agent_reorders_tabs_to_the_same_result_as_a_drag() -> Result<(), Box<dyn Error>> {
    let titles = ["Inbox", "Drafts", "Sent", "Spam"];
    let area = Rect::new(0, 0, 40, 1);
    let tabs = Tabs::new(titles).select(1).controls(controls(100));
    let mut hits = HitMap::new();
    render(&tabs, area, RenderMode::Cell, None, Some(&mut hits));

    let mut by_drag: Vec<&str> = titles.to_vec();
    let mut drag = TabsDrag::new();
    let slots = tabs.tab_areas(area);
    assert!(drag.press(&slots, slots[1].1.x, 0));
    drag.drag(&slots, slots[3].1.x, 0);
    let moved = drag.release().into_value().flatten();
    assert_eq!(moved, Some(TabMove { from: 1, to: 3 }));
    let mut drag_selected = 1;
    if let Some(moved) = moved {
        moved.apply(&mut by_drag);
        drag_selected = moved.selection(drag_selected);
    }

    let mut agent = Agent::new();
    agent
        .act(&hits, Selector::new(Role::Tab, "Drafts"), Action::Move(2))
        .map_err(|error| format!("{error:?}"))?;
    let request = agent.take().ok_or("a queued request")?;
    let from = usize::try_from(request.id.0 - 100).unwrap_or(usize::MAX);
    let asked = TabMove::from_action(from, titles.len(), &request.action);
    assert_eq!(asked, moved, "the agent asks for the move the drag made");
    let mut by_agent: Vec<&str> = titles.to_vec();
    let mut agent_selected = 1;
    if let Some(asked) = asked {
        asked.apply(&mut by_agent);
        agent_selected = asked.selection(agent_selected);
    }
    assert_eq!(by_agent, by_drag);
    assert_eq!(agent_selected, drag_selected);
    assert_eq!(by_agent, ["Inbox", "Sent", "Spam", "Drafts"]);
    Ok(())
}

#[test]
fn a_tab_move_stops_at_the_ends_and_refuses_what_is_not_a_move() {
    let far = |from, places| TabMove::from_action(from, 4, &Action::Move(places));
    assert_eq!(far(1, 100), Some(TabMove { from: 1, to: 3 }));
    assert_eq!(far(2, -100), Some(TabMove { from: 2, to: 0 }));
    assert_eq!(far(3, 5), None, "already last");
    assert_eq!(far(0, -1), None, "already first");
    assert_eq!(far(1, 0), None);
    assert_eq!(far(9, 1), None, "not a tab");
    assert_eq!(TabMove::from_action(0, 4, &Action::Select), None);
}

#[test]
fn an_agent_opens_an_accordion_section_to_the_same_state_as_the_keyboard_path()
-> Result<(), Box<dyn Error>> {
    let area = Rect::new(0, 0, 24, 6);
    let mut by_keys = sections(false);
    let mut by_agent = sections(false);
    let register = |accordion: &Accordion| {
        let mut hits = HitMap::new();
        render(
            &accordion.clone().controls(controls(300)),
            area,
            RenderMode::Cell,
            None,
            Some(&mut hits),
        );
        hits
    };

    let focus = by_keys.step(None, true);
    assert_eq!(focus, Some(0));
    by_keys.act(0, &Action::Toggle);

    let hits = register(&by_agent);
    let snapshot = Agent::snapshot(&hits, None);
    let header = snapshot
        .find(Selector::new(Role::Disclosure, "Details"))?
        .ok_or("a Details header")?;
    assert_eq!(header.checked, Some(false), "closed before the request");
    let mut agent = Agent::new();
    agent
        .act(
            &hits,
            Selector::new(Role::Disclosure, "Details"),
            Action::Toggle,
        )
        .map_err(|error| format!("{error:?}"))?;
    let request = agent.take().ok_or("a queued request")?;
    let index = usize::try_from(request.id.0 - 300).unwrap_or(usize::MAX);
    by_agent.act(index, &request.action);

    assert_eq!(by_agent, by_keys, "the same accordion either way");
    let after = Agent::snapshot(&register(&by_agent), None);
    let header = after
        .find(Selector::new(Role::Disclosure, "Details"))?
        .ok_or("a Details header")?;
    assert_eq!(header.checked, Some(true), "open after it");
    let notes = after
        .find(Selector::new(Role::Disclosure, "Notes"))?
        .ok_or("a Notes header")?;
    assert_eq!(notes.checked, Some(false));
    Ok(())
}

#[test]
fn an_agent_reads_a_blocks_title_whichever_way_it_is_drawn() {
    let area = Rect::new(1, 1, 20, 5);
    let block = Block::bordered().title("Deploy").control(HitId(7));
    let mut seen = Vec::new();
    for (mode, mut host) in [
        (RenderMode::Cell, None),
        (RenderMode::Graphite, Some(Host::new(true, true))),
    ] {
        let mut hits = HitMap::new();
        render(&block, area, mode, host.as_mut(), Some(&mut hits));
        let snapshot = Agent::snapshot(&hits, None);
        let controls: Vec<_> = snapshot
            .controls()
            .iter()
            .map(|control| {
                (
                    control.role,
                    control.name.clone(),
                    control.value.clone(),
                    control.area,
                )
            })
            .collect();
        seen.push(controls);
    }
    assert_eq!(seen[0], seen[1], "the same control in both modes");
    assert_eq!(
        seen[0],
        vec![(
            Role::Text,
            "Deploy".to_owned(),
            Some("Deploy".to_owned()),
            area
        )]
    );
    let mut empty = HitMap::new();
    render(
        &Block::bordered().control(HitId(8)),
        area,
        RenderMode::Cell,
        None,
        Some(&mut empty),
    );
    assert_eq!(
        Agent::snapshot(&empty, None).controls(),
        &[],
        "no title, no control"
    );
}

#[test]
fn a_bold_unselected_style_does_not_leak_into_the_selected_tab() {
    let bold = Style::new().with_attrs(Attrs::new().set_bold(true));
    let tabs = Tabs::new(["Inbox", "Drafts"]).style(bold).select(0);
    same_cells_unless_painted(&tabs, Rect::new(0, 0, 20, 1));
}
