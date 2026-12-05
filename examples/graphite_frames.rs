// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("README.md")]

use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

use lunatui_core::{ClusterTable, Grid, Rect, Style};
use lunatui_image::{ImageRequest, ImageSink, ImageSource, PixelSize, PixelTarget};
use lunatui_runtime::{
    AccessibilityRole as Role, Action, Agent, HitId, HitMap, RenderMode, Selector,
};
use lunatui_theme::{Theme, Token, Variant};
use lunatui_widgets::{
    Accordion, AccordionSection, Block, BorderType, ItemControls, RenderCx, TabMove, Tabs,
    TabsDrag, Widget,
};

const COLUMNS: u16 = 84;
const ROWS: u16 = 26;
const CELL: (u32, u32) = (16, 32);
const TABS: u32 = 100;
const SECTIONS: u32 = 200;

type Failure = Box<dyn Error>;

struct Host {
    background: [u8; 3],
    images: Vec<(Rect, i32, ImageSource)>,
}

impl ImageSink for Host {
    fn supports_pixels(&self) -> bool {
        true
    }

    fn pixel_target(&self, area: Rect) -> Option<PixelTarget> {
        let size = PixelSize::new(
            u32::from(area.width) * CELL.0,
            u32::from(area.height) * CELL.1,
        )?;
        Some(PixelTarget::new(size, true, Some(self.background)))
    }

    fn submit(&mut self, _: ImageRequest<'_>) -> bool {
        false
    }

    fn submit_raster(&mut self, source: &ImageSource, area: Rect, depth: i32) -> bool {
        self.images.push((area, depth, source.clone()));
        true
    }
}

#[derive(Clone)]
struct Board {
    titles: Vec<&'static str>,
    selected: usize,
    sections: Accordion,
    focus: Option<usize>,
    caption: &'static str,
}

impl Board {
    fn new() -> Self {
        Self {
            titles: vec!["Inbox", "Drafts", "Sent"],
            selected: 0,
            sections: Self::accordion([false, false]),
            focus: None,
            caption: "start",
        }
    }

    fn accordion(open: [bool; 2]) -> Accordion {
        Accordion::new([
            AccordionSection::new("Build", 3)
                .open(open[0])
                .badge("passing"),
            AccordionSection::new("Deploy", 3)
                .open(open[1])
                .badge("2 regions"),
        ])
        .gap(1)
    }

    fn tabs(&self) -> Tabs {
        Tabs::new(self.titles.iter().copied())
            .select(self.selected)
            .controls(ItemControls::new(HitId(TABS)))
    }

    fn accordion_widget(&self) -> Accordion {
        self.sections
            .clone()
            .focus(self.focus)
            .controls(ItemControls::new(HitId(SECTIONS)))
    }
}

const TAB_AREA: Rect = Rect::new(3, 3, 40, 1);
const ACCORDION_AREA: Rect = Rect::new(3, 6, 70, 13);

fn draw(cx: &mut RenderCx<'_>, board: &Board) {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .title("Release board")
        .title_inset(2)
        .render(Rect::new(1, 1, COLUMNS - 2, ROWS - 5), cx);
    board.tabs().render(TAB_AREA, cx);
    let accordion = board.accordion_widget();
    accordion.render(ACCORDION_AREA, cx);
    for area in accordion.layout(ACCORDION_AREA) {
        if area.body.height > 0 {
            Block::bordered()
                .border_type(BorderType::Rounded)
                .title(if area.index == 0 {
                    "12 of 12 checks"
                } else {
                    "us-west-2, eu-west-1"
                })
                .render(area.body, cx);
        }
    }
    Block::bordered()
        .border_type(BorderType::Rounded)
        .title(board.caption)
        .title_inset(2)
        .render(Rect::new(1, ROWS - 4, COLUMNS - 2, 3), cx);
}

fn render(board: &Board, theme: &Theme, background: [u8; 3]) -> Result<Vec<u8>, Failure> {
    let mut grid = Grid::new(COLUMNS, ROWS);
    let mut clusters = ClusterTable::new();
    let all = Rect::new(0, 0, COLUMNS, ROWS);
    let base = theme.resolve(Token::Surface0);
    grid.fill(all, Style::new().bg(base), ' ', &mut clusters);
    let mut host = Host {
        background,
        images: Vec::new(),
    };
    {
        let mut cx = RenderCx::new(&mut grid, &mut clusters, theme)
            .image_sink(&mut host)
            .render_mode(RenderMode::Graphite);
        draw(&mut cx, board);
    }
    for row in 0..ROWS {
        let text = grid.row_display(row, &clusters);
        if !text.trim().is_empty() {
            return Err(format!("cell text left at row {row}: {text:?}").into());
        }
    }
    let (width, height) = (
        usize::from(COLUMNS) * usize::try_from(CELL.0)?,
        usize::from(ROWS) * usize::try_from(CELL.1)?,
    );
    let mut frame = vec![0_u8; width * height * 4];
    for pixel in frame.as_chunks_mut::<4>().0 {
        *pixel = [background[0], background[1], background[2], 255];
    }
    host.images.sort_by_key(|(_, depth, _)| *depth);
    for (area, _, image) in &host.images {
        let line = usize::try_from(image.size().width())?;
        for (y, row) in image.rgba8_pixels().chunks_exact(line * 4).enumerate() {
            let top = usize::from(area.y) * usize::try_from(CELL.1)? + y;
            let left = usize::from(area.x) * usize::try_from(CELL.0)?;
            for (x, source) in row.as_chunks::<4>().0.iter().enumerate() {
                let at = (top * width + left + x) * 4;
                let alpha = u32::from(source[3]);
                for channel in 0..3 {
                    let below = u32::from(frame[at + channel]);
                    let blended =
                        (u32::from(source[channel]) * alpha + below * (255 - alpha)) / 255;
                    frame[at + channel] = u8::try_from(blended)?;
                }
            }
        }
    }
    Ok(frame)
}

fn hits(board: &Board, theme: &Theme) -> HitMap {
    let mut grid = Grid::new(COLUMNS, ROWS);
    let mut clusters = ClusterTable::new();
    let mut map = HitMap::new();
    {
        let mut cx = RenderCx::new(&mut grid, &mut clusters, theme).hit_map(&mut map);
        draw(&mut cx, board);
    }
    map
}

fn agent_request(
    board: &Board,
    theme: &Theme,
    role: Role,
    name: &str,
    action: Action,
) -> Result<(u32, Action), Failure> {
    let map = hits(board, theme);
    let mut agent = Agent::new();
    agent
        .act(&map, Selector::new(role, name), action)
        .map_err(|error| format!("{error:?}"))?;
    let request = agent.take().ok_or("the agent queued no request")?;
    Ok((request.id.0, request.action))
}

fn move_tab(board: &mut Board, moved: TabMove) {
    board.selected = moved.selection(board.selected);
    moved.apply(&mut board.titles);
}

fn main() -> Result<(), Failure> {
    let out = PathBuf::from(
        env::args()
            .nth(1)
            .ok_or("usage: graphite_frames OUTPUT_DIR")?,
    );
    fs::create_dir_all(&out)?;
    let theme = Theme::builtin(Variant::Dark);
    let background = match theme.resolve(Token::Surface0) {
        lunatui_core::Color::Rgb(red, green, blue) => [red, green, blue],
        other => return Err(format!("{other:?} is not an RGB color").into()),
    };
    let mut board = Board::new();
    let mut frames = vec![board.clone()];

    board.selected = 1;
    board.caption = "person: Right arrow selects Drafts";
    frames.push(board.clone());

    let (id, action) = agent_request(&board, &theme, Role::Tab, "Sent", Action::Select)?;
    if action == Action::Select {
        board.selected = usize::try_from(id - TABS)?;
    }
    board.caption = "agent: select Sent";
    frames.push(board.clone());

    let tabs = board.tabs();
    let slots = tabs.tab_areas(TAB_AREA);
    let mut drag = TabsDrag::new();
    if drag.press(&slots, slots[2].1.x, TAB_AREA.y) {
        drag.drag(&slots, slots[0].1.x, TAB_AREA.y);
    }
    if let Some(moved) = drag.release().into_value().flatten() {
        move_tab(&mut board, moved);
    }
    board.caption = "person: drag Sent to the front";
    frames.push(board.clone());

    let (id, action) = agent_request(&board, &theme, Role::Tab, "Sent", Action::Move(2))?;
    let from = usize::try_from(id - TABS)?;
    if let Some(moved) = TabMove::from_action(from, board.titles.len(), &action) {
        move_tab(&mut board, moved);
    }
    board.caption = "agent: move Sent two places later";
    frames.push(board.clone());

    board.focus = board.sections.step(None, true);
    if let Some(index) = board.focus {
        board.sections.act(index, &Action::Toggle);
    }
    board.caption = "person: Down arrow and Enter open Build";
    frames.push(board.clone());

    let (id, action) = agent_request(&board, &theme, Role::Disclosure, "Deploy", Action::Toggle)?;
    let index = usize::try_from(id - SECTIONS)?;
    board.sections.act(index, &action);
    board.focus = Some(index);
    board.caption = "agent: toggle Deploy";
    frames.push(board.clone());

    let (id, action) = agent_request(&board, &theme, Role::Disclosure, "Build", Action::Toggle)?;
    let index = usize::try_from(id - SECTIONS)?;
    board.sections.act(index, &action);
    board.focus = Some(index);
    board.caption = "agent: toggle Build closed";
    frames.push(board.clone());

    let (width, height) = (u32::from(COLUMNS) * CELL.0, u32::from(ROWS) * CELL.1);
    for (index, frame) in frames.iter().enumerate() {
        let pixels = render(frame, &theme, background)?;
        let path = out.join(format!("graphite-{index:02}.png"));
        image::save_buffer(
            &path,
            &pixels,
            width,
            height,
            image::ExtendedColorType::Rgba8,
        )?;
        println!("wrote {}", path.display());
    }
    Ok(())
}
