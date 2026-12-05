// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("README.md")]

use std::env;
use std::error::Error;
use std::fs;
use std::path::PathBuf;

use lunatui_core::{ClusterTable, Color, Grid, Rect, Style};
use lunatui_image::{ImageRequest, ImageSink, ImageSource, PixelSize, PixelTarget};
use lunatui_runtime::RenderMode;
use lunatui_theme::{Theme, Token, Variant};
use lunatui_widgets::{
    Alignment, BigText, Block, LineGauge, PixelSize as BigPixelSize, ProgressBar, ProgressTone,
    RenderCx, Widget, WidgetState,
};

const COLUMNS: u16 = 60;
const ROWS: u16 = 20;
const CELL: (u32, u32) = (16, 32);
const FRAMES: usize = 12;

type Failure = Box<dyn Error>;

#[derive(Default)]
struct Host {
    background: Option<[u8; 3]>,
    images: Vec<(Rect, ImageSource)>,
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
        Some(PixelTarget::new(size, false, self.background))
    }

    fn submit(&mut self, _: ImageRequest<'_>) -> bool {
        false
    }

    fn submit_raster(&mut self, source: &ImageSource, area: Rect, _: i32) -> bool {
        self.images.push((area, source.clone()));
        true
    }
}

fn rgb(color: Color) -> Result<[u8; 3], Failure> {
    match color {
        Color::Rgb(red, green, blue) => Ok([red, green, blue]),
        other => Err(format!("{other:?} is not an RGB color").into()),
    }
}

fn covers(area: Rect, column: u16, row: u16) -> bool {
    (area.x..area.x.saturating_add(area.width)).contains(&column)
        && (area.y..area.y.saturating_add(area.height)).contains(&row)
}

fn composite(grid: &Grid, clusters: &ClusterTable, host: &Host) -> Result<Vec<u8>, Failure> {
    let (width, height) = (u32::from(COLUMNS) * CELL.0, u32::from(ROWS) * CELL.1);
    let stride = usize::try_from(width)? * 4;
    let mut frame = vec![0_u8; stride * usize::try_from(height)?];
    let cell_bytes = usize::try_from(CELL.0)? * 4;
    for row in 0..ROWS {
        for column in 0..COLUMNS {
            let cell = grid.get(column, row).ok_or("cell outside the grid")?;
            let covered = host
                .images
                .iter()
                .any(|(area, _)| covers(*area, column, row));
            if !covered && cell.glyph().decode() != lunatui_core::DecodedGlyph::Inline(' ') {
                return Err(format!(
                    "cell text left outside an image at {column},{row}: {:?}",
                    grid.row_display(row, clusters)
                )
                .into());
            }
            let [red, green, blue] = rgb(cell.style().bg)?;
            for y in 0..usize::try_from(CELL.1)? {
                let top = usize::from(row) * usize::try_from(CELL.1)? + y;
                let start = top * stride + usize::from(column) * cell_bytes;
                for pixel in frame[start..start + cell_bytes].as_chunks_mut::<4>().0 {
                    *pixel = [red, green, blue, 255];
                }
            }
        }
    }
    for (area, image) in &host.images {
        let line_bytes = usize::try_from(image.size().width())? * 4;
        for (y, line) in image.rgba8_pixels().chunks_exact(line_bytes).enumerate() {
            let top = usize::from(area.y) * usize::try_from(CELL.1)? + y;
            let start = top * stride + usize::from(area.x) * cell_bytes;
            frame[start..start + line_bytes].copy_from_slice(line);
        }
    }
    Ok(frame)
}

fn share(index: usize, offset: usize) -> f32 {
    let step = (index * 7 + offset * 3) % 20;
    f32::from(u8::try_from(step).unwrap_or(0)) / 19.0
}

fn draw(cx: &mut RenderCx<'_>, index: usize) {
    let background = cx.token(Token::Surface0);
    let area = Rect::new(0, 0, COLUMNS, ROWS);
    Block::new()
        .style(Style::new().bg(background))
        .render(area, cx);
    let score = 38 + index * 5;
    let text = score.to_string();
    BigText::new(&text)
        .pixel_size(BigPixelSize::HalfHeight)
        .style(Style::new().fg(cx.token(Token::Accent)))
        .alignment(Alignment::Left)
        .render(Rect::new(2, 1, 56, 4), cx);
    LineGauge::new(share(index, 0)).render(Rect::new(2, 6, 56, 1), cx);
    let fine = 0.12 + 0.07 * f64::from(u8::try_from(index).unwrap_or(0));
    ProgressBar::new()
        .ratio(fine)
        .label("build")
        .show_percent(true)
        .render(Rect::new(2, 8, 56, 1), cx);
    let pass = 0.5 + 0.03 * f64::from(u8::try_from(index).unwrap_or(0));
    ProgressBar::new()
        .segment(pass, ProgressTone::Ok)
        .segment(0.1, ProgressTone::Warn)
        .segment(0.04, ProgressTone::Fail)
        .label("tests")
        .show_percent(true)
        .render(Rect::new(2, 10, 56, 1), cx);
    ProgressBar::new()
        .indeterminate(u32::try_from(index * 9).unwrap_or(0))
        .label("sync ")
        .render(Rect::new(2, 12, 56, 1), cx);
    ProgressBar::new()
        .ratio(0.8)
        .label("disk ")
        .show_percent(true)
        .state(WidgetState::Focused)
        .render(Rect::new(2, 14, 56, 1), cx);
    ProgressBar::new()
        .ratio(0.6)
        .label("idle ")
        .show_percent(true)
        .state(WidgetState::Disabled)
        .render(Rect::new(2, 16, 56, 1), cx);
}

fn main() -> Result<(), Failure> {
    let out = PathBuf::from(
        env::args()
            .nth(1)
            .ok_or("usage: graphite_gauges OUTPUT_DIR")?,
    );
    fs::create_dir_all(&out)?;
    let theme = Theme::builtin(Variant::Dark);
    for index in 0..FRAMES {
        let mut grid = Grid::new(COLUMNS, ROWS);
        let mut clusters = ClusterTable::new();
        let mut host = Host {
            background: Some(rgb(theme.resolve(Token::Surface0))?),
            images: Vec::new(),
        };
        {
            let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme)
                .image_sink(&mut host)
                .render_mode(RenderMode::Graphite);
            draw(&mut cx, index);
        }
        let frame = composite(&grid, &clusters, &host)?;
        let path = out.join(format!("graphite-{index:02}.png"));
        image::save_buffer(
            &path,
            &frame,
            u32::from(COLUMNS) * CELL.0,
            u32::from(ROWS) * CELL.1,
            image::ExtendedColorType::Rgba8,
        )?;
        println!("wrote {}", path.display());
    }
    Ok(())
}
