// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use lunatui_core::{Attrs, ClusterTable, Color, Grid, Rect, Style};
use lunatui_theme::{Theme, Token, Variant};
use lunatui_widgets::{Block, Date, Monthly, Padding, RenderCx, WeekStart, Widget, WidgetState};
use ratatui::buffer::Buffer;
use ratatui::layout::Rect as RatRect;
use ratatui::style::{Color as RatColor, Modifier, Style as RatStyle};
use ratatui::widgets::Widget as RatWidget;
use ratatui::widgets::calendar::{DateStyler, Monthly as RatMonthly};
use time::{Date as TimeDate, Month};

struct Empty;

impl DateStyler for Empty {
    fn get_style(&self, _date: TimeDate) -> RatStyle {
        RatStyle::new()
    }
}

struct Mark {
    date: TimeDate,
    style: RatStyle,
}

impl DateStyler for Mark {
    fn get_style(&self, date: TimeDate) -> RatStyle {
        if date == self.date {
            self.style
        } else {
            RatStyle::new()
        }
    }
}

fn ymd(year: i32, month: u8, day: u8) -> Result<Date, String> {
    Date::from_ymd(year, month, day).ok_or_else(|| format!("bad date {year}-{month}-{day}"))
}

fn rat_ymd(year: i32, month: Month, day: u8) -> Result<TimeDate, String> {
    TimeDate::from_calendar_date(year, month, day)
        .map_err(|_| format!("bad date {year}-{month:?}-{day}"))
}

fn paint(
    monthly: &Monthly<impl lunatui_widgets::DateStyle>,
    width: u16,
    height: u16,
) -> (Grid, ClusterTable) {
    let theme = Theme::builtin(Variant::Dark);
    let mut grid = Grid::new(width, height);
    let mut clusters = ClusterTable::new();
    let mut cx = RenderCx::new(&mut grid, &mut clusters, &theme);
    monthly.render(Rect::new(0, 0, width, height), &mut cx);
    (grid, clusters)
}

fn rat_paint(monthly: &RatMonthly<'_, impl DateStyler>, width: u16, height: u16) -> Buffer {
    let area = RatRect::new(0, 0, width, height);
    let mut buffer = Buffer::empty(area);
    RatWidget::render(monthly, area, &mut buffer);
    buffer
}

fn rows(grid: &Grid, clusters: &ClusterTable) -> Vec<String> {
    (0..grid.height())
        .map(|row| grid.row_display(row, clusters))
        .collect()
}

fn rat_rows(buffer: &Buffer) -> Vec<String> {
    (0..buffer.area.height)
        .map(|y| {
            (0..buffer.area.width)
                .map(|x| buffer[(x, y)].symbol().to_owned())
                .collect()
        })
        .collect()
}

fn rat_color(color: RatColor) -> Color {
    match color {
        RatColor::Reset => Color::Default,
        RatColor::Rgb(red, green, blue) => Color::Rgb(red, green, blue),
        RatColor::Indexed(index) => Color::Indexed(index),
        RatColor::Black => Color::Indexed(0),
        RatColor::Red => Color::Indexed(1),
        RatColor::Green => Color::Indexed(2),
        RatColor::Yellow => Color::Indexed(3),
        RatColor::Blue => Color::Indexed(4),
        RatColor::Magenta => Color::Indexed(5),
        RatColor::Cyan => Color::Indexed(6),
        RatColor::Gray => Color::Indexed(7),
        RatColor::DarkGray => Color::Indexed(8),
        RatColor::LightRed => Color::Indexed(9),
        RatColor::LightGreen => Color::Indexed(10),
        RatColor::LightYellow => Color::Indexed(11),
        RatColor::LightBlue => Color::Indexed(12),
        RatColor::LightMagenta => Color::Indexed(13),
        RatColor::LightCyan => Color::Indexed(14),
        RatColor::White => Color::Indexed(15),
    }
}

fn assert_same_cells(grid: &Grid, clusters: &ClusterTable, buffer: &Buffer) -> Result<(), String> {
    let ours = rows(grid, clusters);
    let theirs = rat_rows(buffer);
    if ours != theirs {
        return Err(format!("symbols\nours={ours:?}\ntheirs={theirs:?}"));
    }
    for y in 0..buffer.area.height {
        for x in 0..buffer.area.width {
            let Some(cell) = grid.get(x, y) else {
                return Err(format!("missing cell at {x},{y}"));
            };
            let want = &buffer[(x, y)];
            let style = cell.style();
            if style.fg != rat_color(want.fg) || style.bg != rat_color(want.bg) {
                return Err(format!(
                    "color at {x},{y}: {:?} vs {:?}",
                    (style.fg, style.bg),
                    (rat_color(want.fg), rat_color(want.bg))
                ));
            }
            if style.attrs.bold() != want.modifier.contains(Modifier::BOLD)
                || style.attrs.dim() != want.modifier.contains(Modifier::DIM)
            {
                return Err(format!("attrs at {x},{y}"));
            }
        }
    }
    Ok(())
}

fn styled(red: u8, green: u8, blue: u8) -> (Style, RatStyle) {
    (
        Style::new().fg(Color::Rgb(red, green, blue)).bg(Color::Rgb(
            red.wrapping_add(1),
            green,
            blue,
        )),
        RatStyle::new()
            .fg(RatColor::Rgb(red, green, blue))
            .bg(RatColor::Rgb(red.wrapping_add(1), green, blue)),
    )
}

#[test]
fn week_counts_match_ratatui() -> Result<(), String> {
    let feb_2015 = ymd(2015, 2, 1)?;
    assert_eq!(Monthly::new(feb_2015, ()).height(), 4);
    assert_eq!(Monthly::new(feb_2015, ()).width(), 21);
    let decorated = Monthly::new(feb_2015, ())
        .show_month_header(Style::new())
        .show_weekdays_header(Style::new());
    assert_eq!(decorated.height(), 6);

    let feb_2024 = ymd(2024, 2, 29)?;
    assert_eq!(Monthly::new(feb_2024, ()).height(), 5);
    let apr_2023 = ymd(2023, 4, 9)?;
    assert_eq!(Monthly::new(apr_2023, ()).height(), 6);
    let dec_2024 = ymd(2024, 12, 1)?;
    assert_eq!(Monthly::new(dec_2024, ()).height(), 5);
    Ok(())
}

#[test]
fn block_padding_grows_the_frame() -> Result<(), String> {
    let date = ymd(2015, 2, 1)?;
    let padded = Padding {
        left: 2,
        right: 3,
        top: 1,
        bottom: 2,
    };
    let calendar = Monthly::new(date, ()).block(Block::bordered().padding(padded));
    assert_eq!(calendar.width(), 28);
    assert_eq!(calendar.height(), 9);

    let bordered = Monthly::new(ymd(2024, 2, 1)?, ()).block(Block::bordered());
    assert_eq!(bordered.width(), 23);
    assert_eq!(bordered.height(), 7);
    Ok(())
}

#[test]
fn february_2015_matches_ratatui() -> Result<(), String> {
    let (days, rat_days) = styled(20, 30, 40);
    let (month, rat_month) = styled(50, 60, 70);
    let (week, rat_week) = styled(80, 90, 100);
    let (event, rat_event) = styled(200, 40, 40);
    let date = ymd(2015, 2, 14)?;
    let events = [(ymd(2015, 2, 14)?, event)];
    let ours = Monthly::new(date, events.as_slice())
        .default_style(days)
        .show_month_header(month)
        .show_weekdays_header(week);
    let rat = RatMonthly::new(
        rat_ymd(2015, Month::February, 14)?,
        Mark {
            date: rat_ymd(2015, Month::February, 14)?,
            style: rat_event,
        },
    )
    .default_style(rat_days)
    .show_month_header(rat_month)
    .show_weekdays_header(rat_week);
    let (grid, clusters) = paint(&ours, 30, 8);
    let buffer = rat_paint(&rat, 30, 8);
    assert_same_cells(&grid, &clusters, &buffer)?;
    assert!(rows(&grid, &clusters)[0].contains("February 2015"));
    Ok(())
}

#[test]
fn april_2023_surrounding_days_match_ratatui() -> Result<(), String> {
    let (days, rat_days) = styled(10, 20, 30);
    let (around, rat_around) = styled(90, 90, 90);
    let date = ymd(2023, 4, 1)?;
    let ours = Monthly::new(date, ())
        .default_style(days)
        .show_surrounding(around)
        .show_month_header(days)
        .show_weekdays_header(days);
    let rat = RatMonthly::new(rat_ymd(2023, Month::April, 1)?, Empty)
        .default_style(rat_days)
        .show_surrounding(rat_around)
        .show_month_header(rat_days)
        .show_weekdays_header(rat_days);
    let (grid, clusters) = paint(&ours, 24, 10);
    let buffer = rat_paint(&rat, 24, 10);
    assert_same_cells(&grid, &clusters, &buffer)?;
    Ok(())
}

#[test]
fn december_rolls_into_january_without_a_sixth_week() -> Result<(), String> {
    let (days, rat_days) = styled(1, 2, 3);
    let date = ymd(2024, 12, 31)?;
    let ours = Monthly::new(date, ()).default_style(days);
    let rat = RatMonthly::new(rat_ymd(2024, Month::December, 31)?, Empty).default_style(rat_days);
    let (grid, clusters) = paint(&ours, 21, 6);
    let buffer = rat_paint(&rat, 21, 6);
    assert_same_cells(&grid, &clusters, &buffer)?;
    Ok(())
}

#[test]
fn minimal_area_stays_inside_the_rect() -> Result<(), String> {
    let date = ymd(1984, 1, 1)?;
    let (grid, clusters) = paint(&Monthly::new(date, ()), 1, 1);
    let buffer = rat_paint(
        &RatMonthly::new(rat_ymd(1984, Month::January, 1)?, Empty),
        1,
        1,
    );
    assert_same_cells(&grid, &clusters, &buffer)?;
    assert_eq!(rows(&grid, &clusters), [" "]);
    let (grid, clusters) = paint(&Monthly::new(date, ()), 0, 0);
    assert_eq!(grid.row_display(0, &clusters), "");
    Ok(())
}

#[test]
fn rejects_impossible_days() {
    assert!(Date::from_ymd(2023, 2, 29).is_none());
    assert!(Date::from_ymd(2024, 2, 29).is_some());
    assert!(Date::from_ymd(2024, 13, 1).is_none());
    assert!(Date::from_ymd(2024, 4, 31).is_none());
}

#[test]
fn themed_states_color_the_selected_day() -> Result<(), String> {
    let date = ymd(2023, 4, 9)?;
    let theme = Theme::builtin(Variant::Dark);
    for state in [
        WidgetState::Normal,
        WidgetState::Focused,
        WidgetState::Disabled,
    ] {
        let (grid, _) = paint(&Monthly::new(date, ()).state(state), 21, 8);
        let Some(selected) = grid.get(2, 4).map(lunatui_core::Cell::style) else {
            return Err("missing selected day".to_owned());
        };
        let Some(other) = grid.get(5, 4).map(lunatui_core::Cell::style) else {
            return Err("missing neighboring day".to_owned());
        };
        let Some(outside) = grid.get(2, 2).map(lunatui_core::Cell::style) else {
            return Err("missing surrounding day".to_owned());
        };
        match state {
            WidgetState::Normal => {
                assert_eq!(selected.fg, theme.resolve(Token::Accent));
                assert_eq!(other.fg, theme.resolve(Token::TextPrimary));
                assert!(outside.attrs.dim());
            }
            WidgetState::Focused => {
                assert_eq!(selected.fg, theme.resolve(Token::FocusRing));
                assert!(selected.attrs.bold());
                assert_eq!(other.fg, theme.resolve(Token::TextPrimary));
            }
            WidgetState::Disabled => {
                assert_eq!(selected.fg, theme.resolve(Token::TextPrimary));
                assert!(selected.attrs.dim());
                assert_eq!(selected.attrs, Attrs::new().set_dim(true));
            }
            _ => return Err("untested state".to_owned()),
        }
    }
    Ok(())
}

#[test]
fn last_event_style_wins() -> Result<(), String> {
    let date = ymd(2024, 6, 2)?;
    let first = Style::new().fg(Color::Rgb(1, 0, 0));
    let second = Style::new().fg(Color::Rgb(0, 1, 0));
    let events = [(date, first), (date, second)];
    let (grid, _) = paint(
        &Monthly::new(date, events.as_slice())
            .default_style(Style::new().fg(Color::Rgb(9, 9, 9)).bg(Color::Rgb(8, 8, 8))),
        21,
        6,
    );
    let Some(cell) = grid.get(2, 1).map(lunatui_core::Cell::style) else {
        return Err("missing event cell".to_owned());
    };
    assert_eq!(cell.fg, Color::Rgb(0, 1, 0));
    Ok(())
}

#[test]
fn monday_start_renders_event_dot_in_date_gutter() -> Result<(), String> {
    let date = ymd(2024, 6, 3)?;
    let event_style = Style::new().fg(Color::Rgb(185, 167, 240));
    let events = [(date, event_style)];
    let monthly = Monthly::new(date, events.as_slice())
        .week_start(WeekStart::Monday)
        .event_markers(true)
        .show_weekdays_header(Style::new());
    let (grid, clusters) = paint(&monthly, 21, 6);
    let rows = rows(&grid, &clusters);
    assert_eq!(rows[0], " Mo Tu We Th Fr Sa Su");
    assert!(
        rows[2].starts_with("• 3"),
        "unexpected second week: {}",
        rows[2]
    );
    let Some(dot_style) = grid.get(0, 2).map(lunatui_core::Cell::style) else {
        return Err("missing first-day event marker".to_owned());
    };
    assert_eq!(dot_style.fg, Color::Rgb(185, 167, 240));
    Ok(())
}

#[test]
fn monday_start_counts_four_week_february() -> Result<(), String> {
    let date = ymd(2021, 2, 1)?;
    let monday = Monthly::new(date, ()).week_start(WeekStart::Monday);
    let sunday = Monthly::new(date, ()).week_start(WeekStart::Sunday);
    assert_eq!(monday.height(), 4);
    assert_eq!(sunday.height(), 5);

    let decorated = monday
        .show_month_header(Style::new())
        .show_weekdays_header(Style::new());
    assert_eq!(decorated.height(), 6);
    Ok(())
}

#[test]
fn monday_markers_skip_events_on_surrounding_days() -> Result<(), String> {
    let visible = ymd(2024, 5, 31)?;
    let current = ymd(2024, 6, 3)?;
    let events = [(visible, Style::new().fg(Color::Rgb(185, 167, 240)))];
    let calendar = Monthly::new(current, events.as_slice())
        .week_start(WeekStart::Monday)
        .event_markers(true);
    let (grid, clusters) = paint(&calendar, 21, 6);
    let rows = rows(&grid, &clusters);
    assert_eq!(rows[0].chars().nth(12), Some(' '));
    Ok(())
}

#[test]
fn centered_month_grid_uses_the_wider_area() -> Result<(), String> {
    let date = ymd(2024, 6, 3)?;
    let calendar = Monthly::new(date, ())
        .week_start(WeekStart::Monday)
        .show_weekdays_header(Style::new())
        .centered();
    let (grid, clusters) = paint(&calendar, 25, 7);
    assert!(rows(&grid, &clusters)[0].starts_with("   Mo Tu We Th Fr Sa Su"));
    Ok(())
}

#[test]
fn weekend_event_and_today_styles_have_distinct_priority() -> Result<(), String> {
    let today = ymd(2024, 6, 30)?;
    let event = ymd(2024, 6, 29)?;
    let event_style = Style::new().fg(Color::Rgb(240, 80, 80));
    let events = [(event, event_style)];
    let today_style = Style::new()
        .fg(Color::Rgb(255, 220, 100))
        .bg(Color::Rgb(90, 60, 160));
    let calendar = Monthly::new(today, events.as_slice())
        .week_start(WeekStart::Monday)
        .event_markers(true)
        .weekend_style(Style::new().fg(Color::Rgb(80, 120, 240)))
        .today_style(today_style);
    let (grid, _) = paint(&calendar, 21, 6);

    assert_eq!(
        grid.get(17, 4).map(lunatui_core::Cell::style).map(|s| s.fg),
        Some(Color::Rgb(240, 80, 80))
    );
    assert_eq!(
        grid.get(20, 4).map(lunatui_core::Cell::style).map(|s| s.fg),
        Some(Color::Rgb(255, 220, 100))
    );
    assert_eq!(
        grid.get(20, 4).map(lunatui_core::Cell::style).map(|s| s.bg),
        Some(Color::Rgb(90, 60, 160))
    );
    assert_eq!(
        grid.get(15, 4).map(lunatui_core::Cell::style).map(|s| s.fg),
        Some(Color::Rgb(240, 80, 80))
    );
    Ok(())
}
