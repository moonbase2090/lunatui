// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use core::num::NonZeroU32;

use lumen_vector_wire::{
    Action, CellRect, Draw, El, Frame, Paint, Place, Pt, Scan, decode, scan_envelope,
};
use lunatui_core::{ClusterTable, Color, Grid, Rect};
use lunatui_image::{ImageRequest, ImageSink, PixelSize, VectorPackets};
use lunatui_theme::{Theme, Variant};
use lunatui_widgets::{ChartCapabilities, ChartRenderConfig, ChartRenderMode, RenderCx};

use crate::{Area, GradientBar, Ramp, Spark, fade_rect, wipe};

const GROUND: Color = Color::Rgb(5, 15, 14);

fn ramp() -> Ramp {
    Ramp::new(&[[0, 200, 100], [0, 100, 200], [60, 60, 60]])
}

fn draw(width: u16, height: u16, paint: impl FnOnce(&mut RenderCx<'_>)) -> (Grid, ClusterTable) {
    let theme = Theme::builtin(Variant::Dark);
    let mut grid = Grid::new(width, height);
    let mut clusters = ClusterTable::new();
    {
        let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme);
        paint(&mut cx);
    }
    (grid, clusters)
}

#[test]
fn ramp_hits_its_stops_and_blends_between_them() {
    let ramp = ramp();
    assert_eq!(ramp.at(0.0), [0, 200, 100]);
    assert_eq!(ramp.at(0.5), [0, 100, 200]);
    assert_eq!(ramp.at(1.0), [60, 60, 60]);
    let middle = ramp.at(0.25);
    assert!(middle[1] < 200 && middle[1] > 100);
}

#[test]
fn cycling_bounces_instead_of_seaming() {
    let ramp = ramp();
    let color = |[r, g, b]: [u8; 3]| lunatui_core::Color::Rgb(r, g, b);
    assert_eq!(crate::cycle(&ramp, 0.0, 1.0), color(ramp.at(1.0)));
    assert_eq!(crate::cycle(&ramp, 0.5, 1.0), color(ramp.at(0.5)));
    assert_eq!(crate::cycle(&ramp, 0.0, 2.0), color(ramp.at(0.0)));
}

#[test]
fn a_bar_colours_cells_by_gradient_and_dots_the_tail() {
    let ramp = ramp();
    let (grid, clusters) = draw(8, 1, |cx| {
        GradientBar::new(&ramp, 8.0, GROUND)
            .part(4.0, 0.0, 1.0)
            .render(Rect::new(0, 0, 8, 1), cx);
    });
    let left = grid.get(0, 0).map(|cell| cell.style().bg);
    let right = grid.get(3, 0).map(|cell| cell.style().bg);
    assert_ne!(left, right);
    assert_eq!(grid.row_display(0, &clusters), "    ····");
}

#[test]
fn a_spark_follows_the_series_and_a_flat_one_stays_low() {
    let ramp = ramp();
    let (grid, clusters) = draw(4, 1, |cx| {
        Spark::new(&ramp, &[0.0, 1.0, 2.0, 3.0], GROUND)
            .least_span(1.0)
            .render(Rect::new(0, 0, 4, 1), cx);
    });
    assert_eq!(grid.row_display(0, &clusters), "⣀⣤⣶⣿");
    let (grid, clusters) = draw(4, 1, |cx| {
        Spark::new(&ramp, &[5.0, 5.0, 5.0, 5.0], GROUND)
            .least_span(16.0)
            .render(Rect::new(0, 0, 4, 1), cx);
    });
    assert_eq!(grid.row_display(0, &clusters), "⣀⣀⣀⣀");
}

#[test]
fn an_area_rises_with_the_values_and_scrolling_moves_the_line() {
    let ramp = ramp();
    let values = [0.0, 0.0, 4.0, 4.0];
    let top_row = |scroll: f64| {
        let (grid, _) = draw(4, 4, |cx| {
            Area::new(&ramp, &values, (0.0, 4.0), GROUND)
                .scroll(scroll)
                .render(Rect::new(0, 0, 4, 4), cx);
        });
        (0..4)
            .map(|x| grid.get(x, 0).map(|cell| cell.style().bg != GROUND))
            .collect::<Vec<_>>()
    };
    let glyphs = |scroll: f64| {
        let (grid, clusters) = draw(4, 4, |cx| {
            Area::new(&ramp, &values, (0.0, 4.0), GROUND)
                .scroll(scroll)
                .render(Rect::new(0, 0, 4, 4), cx);
        });
        (0..4)
            .map(|row| grid.row_display(row, &clusters))
            .collect::<String>()
    };
    let before = top_row(0.0);
    assert_eq!(before.first(), Some(&Some(false)));
    assert_eq!(before.last(), Some(&Some(true)));
    assert_ne!(glyphs(0.0), glyphs(1.0));
}

#[test]
fn fading_and_wiping_move_cells_to_the_ground() {
    let ramp = ramp();
    let (mut grid, _) = draw(8, 1, |cx| {
        GradientBar::new(&ramp, 8.0, GROUND)
            .part(8.0, 0.0, 1.0)
            .render(Rect::new(0, 0, 8, 1), cx);
    });
    let full = grid.get(7, 0).map(|cell| cell.style().bg);
    wipe(&mut grid, Rect::new(0, 0, 8, 1), GROUND, 0.5);
    assert_eq!(grid.get(7, 0).map(|cell| cell.style().bg), Some(GROUND));
    assert_ne!(grid.get(0, 0).map(|cell| cell.style().bg), Some(GROUND));
    fade_rect(&mut grid, Rect::new(0, 0, 8, 1), GROUND, 1.0);
    assert_eq!(grid.get(0, 0).map(|cell| cell.style().bg), Some(GROUND));
    assert_ne!(full, Some(GROUND));
}

#[derive(Default)]
struct VectorCapture(Vec<VectorPackets>);

impl ImageSink for VectorCapture {
    fn supports_pixels(&self) -> bool {
        false
    }

    fn vector_target(&self, area: Rect) -> Option<PixelSize> {
        PixelSize::new(u32::from(area.width) * 8, u32::from(area.height) * 16)
    }

    fn submit_vector(
        &mut self,
        _area: Rect,
        encode: &mut dyn FnMut(NonZeroU32) -> Option<VectorPackets>,
    ) -> bool {
        let Some(packets) = encode(NonZeroU32::MIN) else {
            return false;
        };
        self.0.push(packets);
        true
    }

    fn submit(&mut self, _request: ImageRequest<'_>) -> bool {
        false
    }
}

fn decoded(packet: &[u8]) -> Result<Frame, Box<dyn std::error::Error>> {
    let Scan::Frame { consumed, payload } = scan_envelope(packet) else {
        return Err("missing vector envelope".into());
    };
    assert_eq!(consumed, packet.len());
    Ok(decode(payload)?)
}

#[test]
fn startup_probe_is_terminated_and_finds_only_the_supported_capability_reply()
-> Result<(), Box<dyn std::error::Error>> {
    use lumen_vector_wire::{Capabilities, encode_capabilities, encode_envelope};

    let probe = crate::vector_probe().ok_or("failed to build the query")?;
    let query = probe
        .query
        .strip_suffix(b"\x1b\\")
        .ok_or("missing APC terminator")?;
    assert_eq!(
        decoded(query)?,
        Frame {
            id: 0,
            action: Action::Query
        }
    );
    assert_eq!((probe.reply)(query), None);

    let smaller = encode_envelope(&encode_capabilities(&Capabilities::format(16, 120, 480)))?;
    assert_eq!((probe.reply)(&smaller), None);
    let response = encode_envelope(&encode_capabilities(&Capabilities::format(64, 120, 480)))?;
    let typed = [b"a".as_slice(), &response, b"b"].concat();
    assert_eq!((probe.reply)(&typed), Some(1..1 + response.len()));
    assert_eq!((probe.reply)(&response[..response.len() - 1]), None);
    Ok(())
}

fn assert_gradient_bar(bar: &VectorPackets) -> Result<(), Box<dyn std::error::Error>> {
    let Action::Put(bar_frame) = decoded(&bar.put)?.action else {
        return Err("bar is not a put".into());
    };
    assert_eq!(bar_frame.place, Place::Grid);
    assert_eq!(bar_frame.size_px, (64, 16));
    let [
        Draw::Fill {
            paint: Paint::Solid(ground),
            ..
        },
        Draw::Fill {
            path,
            paint: Paint::Linear { stops, .. },
            ..
        },
    ] = bar_frame.ops.as_slice()
    else {
        return Err("bar needs its ground and gradient fills".into());
    };
    assert_eq!(*ground, [5, 15, 14, 255]);
    assert_eq!(path.get(1), Some(&El::Line(Pt { x: 32 * 256, y: 0 })));
    assert_eq!(
        stops.iter().map(|stop| stop.offset).collect::<Vec<_>>(),
        [0, 21_845, 43_690, 65_535]
    );
    assert_eq!(
        stops.first().map(|stop| stop.rgba),
        Some([0, 200, 100, 255])
    );
    assert_eq!(stops.last().map(|stop| stop.rgba), Some([60, 60, 60, 255]));
    Ok(())
}

#[test]
fn shared_dashboard_painters_encode_their_actual_geometry_and_leave_cells_as_fallback()
-> Result<(), Box<dyn std::error::Error>> {
    let mut sink = VectorCapture::default();
    let ramp = ramp();
    let note = GradientBar::new(&ramp, 8.0, GROUND).part(4.0, 0.0, 1.0);
    let values = [0.0, 1.0, 2.0, 3.0];
    let spark = Spark::new(&ramp, &values, GROUND);
    let area = Area::new(&ramp, &values, (0.0, 3.0), GROUND);
    let render = |cx: &mut RenderCx<'_>| {
        note.render(Rect::new(0, 0, 8, 1), cx);
        spark.render(Rect::new(2, 1, 4, 1), cx);
        area.render(Rect::new(0, 2, 8, 2), cx);
    };
    let theme = Theme::builtin(Variant::Dark);
    let mut grid = Grid::new(8, 4);
    let mut clusters = ClusterTable::new();
    render(&mut RenderCx::new(&mut grid, &mut clusters, &theme).image_sink(&mut sink));
    assert_eq!(sink.0.len(), 0);
    assert_eq!(grid.row_display(0, &clusters), "    ····");
    assert_eq!(grid.row_display(1, &clusters), "  ⣀⣤⣶⣿  ");

    let charts = ChartRenderConfig::new(
        ChartRenderMode::Auto,
        ChartCapabilities::default().with_lumen_vector(true),
    );
    render(
        &mut RenderCx::new(&mut grid, &mut clusters, &theme)
            .image_sink(&mut sink)
            .chart_render_config(charts),
    );
    let [bar, spark, area] = sink.0.as_slice() else {
        return Err("expected one drawing for each painter".into());
    };
    assert_gradient_bar(bar)?;

    let Action::Put(spark_frame) = decoded(&spark.put)?.action else {
        return Err("spark is not a put".into());
    };
    assert_eq!(
        spark_frame.cells,
        CellRect {
            col: 2,
            row: 1,
            cols: 4,
            rows: 1
        }
    );
    let [Draw::Fill { .. }, Draw::Stroke { path, .. }] = spark_frame.ops.as_slice() else {
        return Err("spark needs its ground fill and a stroke".into());
    };
    assert_eq!(path.first(), Some(&El::Move(Pt { x: 128, y: 3_968 })));
    assert_eq!(path.last(), Some(&El::Line(Pt { x: 8_064, y: 128 })));

    let Action::Put(area_frame) = decoded(&area.put)?.action else {
        return Err("area is not a put".into());
    };
    assert_eq!(area_frame.size_px, (64, 32));
    assert!(matches!(
        area_frame.ops.as_slice(),
        [Draw::Fill { .. }, Draw::Fill { .. }, Draw::Stroke { .. }]
    ));
    for packet in [bar, spark, area] {
        assert_eq!(
            decoded(&packet.delete)?,
            Frame {
                id: decoded(&packet.put)?.id,
                action: Action::Delete
            }
        );
    }
    assert_eq!(grid.row_display(1, &clusters), "        ");
    for rect in [
        Rect::new(0, 0, 8, 1),
        Rect::new(2, 1, 4, 1),
        Rect::new(0, 2, 8, 2),
    ] {
        for y in rect.y..rect.y + rect.height {
            for x in rect.x..rect.x + rect.width {
                assert_eq!(
                    grid.get(x, y).map(|cell| cell.style().bg),
                    Some(Color::Default)
                );
            }
        }
    }
    Ok(())
}
