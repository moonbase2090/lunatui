// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("README.md")]

use lunatui::{App, ControlFlow, RunOptions, run};
use lunatui_core::{ClusterTable, Grid, Rect, Style};
use lunatui_data_table::{Column, Constraint, DataTable, TableControls, TableState, VecSource};
use lunatui_field::Field;
use lunatui_runtime::{AccessibilityRole as Role, Act, Action, HitId, RenderFrame};
use lunatui_term::{Event, KeyCode, KeyKind, terminal_size};
use lunatui_theme::{Theme, Token, Variant};
use lunatui_widgets::{
    Block, Date, ItemControls, LogBuffer, LogEntry, LogLevel, LogView, LogViewState, Monthly,
    NamedControl, RenderCx, TextInput, Toggle, Widget, WidgetState,
};

const TABLE: HitId = HitId(1);
const HEADER: HitId = HitId(10);
const ROW: HitId = HitId(20);
const LOG: HitId = HitId(40);
const FILTER: HitId = HitId(41);
const FOLLOW: HitId = HitId(42);
const CALENDAR: HitId = HitId(43);

struct Dashboard {
    source: VecSource,
    table: TableState,
    entries: LogBuffer,
    log: LogViewState,
    date: Date,
    typing: bool,
    log_height: u16,
}

impl Default for Dashboard {
    fn default() -> Self {
        let source = VecSource::from_rows(
            [
                ["Gateway", "Ready", "24 ms"],
                ["Search", "Restarting", "92 ms"],
                ["Indexer", "Ready", "36 ms"],
                ["Worker", "Ready", "31 ms"],
                ["Cache", "Ready", "12 ms"],
                ["Scheduler", "Ready", "18 ms"],
            ]
            .map(|row| row.map(str::to_owned).to_vec())
            .to_vec(),
        );
        let mut entries = LogBuffer::new(32);
        for (stamp, level, target, message) in [
            ("14:02:01", LogLevel::Info, "deploy", "Pulled image"),
            ("14:02:02", LogLevel::Info, "gateway", "Routes ready"),
            ("14:02:03", LogLevel::Info, "deploy", "Started release"),
            (
                "14:02:04",
                LogLevel::Warn,
                "search",
                "Readiness check delayed",
            ),
            (
                "14:02:05",
                LogLevel::Info,
                "deploy",
                "Four of six pods ready",
            ),
            ("14:02:06", LogLevel::Warn, "search", "Restarting replica"),
            (
                "14:02:07",
                LogLevel::Info,
                "deploy",
                "Six of six pods ready",
            ),
            ("14:02:08", LogLevel::Info, "gateway", "Traffic shifted"),
        ] {
            entries.push(LogEntry::new(level, target, message).stamp(stamp));
        }
        let mut table = TableState::new();
        table.fit(6, 4);
        table.set_cursor(Some(0));
        Self {
            source,
            table,
            entries,
            log: LogViewState::default(),
            date: Date::from_ymd(2026, 12, 4).unwrap_or(Date::UNIX_EPOCH),
            typing: false,
            log_height: 5,
        }
    }
}

impl Dashboard {
    fn apply(&mut self, id: HitId, action: &Action) {
        match id {
            TABLE => {
                self.table.act_viewport(action);
            }
            LOG | FOLLOW | FILTER => {
                let position = LogView::new(&self.entries)
                    .view_state(&self.log)
                    .position(self.log_height);
                self.log.act(position, action);
            }
            CALENDAR => {
                self.date.act(action);
            }
            HitId(i) if (HEADER.0..HEADER.0 + 3).contains(&i) => {
                self.table
                    .act_header(&self.source, (i - HEADER.0) as usize, 3, action);
            }
            HitId(i) if (ROW.0..LOG.0).contains(&i) => {
                self.table.act((i - ROW.0) as usize, action);
            }
            _ => {}
        }
    }

    fn input(&mut self, code: KeyCode) {
        if self.typing {
            match code {
                KeyCode::Enter | KeyCode::Esc => self.typing = false,
                KeyCode::Char(c) => {
                    let mut query = self.log.query.clone();
                    query.push(c);
                    self.apply(FILTER, &Action::SetValue(query));
                }
                KeyCode::Backspace => {
                    let mut query = self.log.query.clone();
                    query.pop();
                    self.apply(FILTER, &Action::SetValue(query));
                }
                _ => {}
            }
            return;
        }
        match code {
            KeyCode::Up => self.table.up(1, false),
            KeyCode::Down => self.table.down(1, false),
            KeyCode::Enter => {
                if let Some(index) = self.table.cursor() {
                    self.table.act(index, &Action::Activate);
                }
            }
            KeyCode::Char(']') => self.apply(TABLE, &Action::Scroll(1)),
            KeyCode::Char('[') => self.apply(TABLE, &Action::Scroll(-1)),
            KeyCode::Char('s') => self.table.toggle_sort(&self.source, 0),
            KeyCode::Char('j') => self.apply(LOG, &Action::Scroll(1)),
            KeyCode::Char('k') => self.apply(LOG, &Action::Scroll(-1)),
            KeyCode::Char('f') => self.apply(FOLLOW, &Action::Toggle),
            KeyCode::Char('/') => self.typing = true,
            KeyCode::PageDown => self.date = self.date.shift_months(1),
            KeyCode::PageUp => self.date = self.date.shift_months(-1),
            _ => {}
        }
    }

    fn draw(&mut self, area: Rect, cx: &mut RenderCx<'_>) {
        let background = cx.token(Token::Surface0);
        let text = Style::new().bg(background).fg(cx.token(Token::TextPrimary));
        Block::new().style(text).render(area, cx);
        let part = |x: u16, y: u16, w: u16, h: u16| {
            Rect::new(
                area.x.saturating_add(x),
                area.y.saturating_add(y),
                w.min(area.width.saturating_sub(x)),
                h.min(area.height.saturating_sub(y)),
            )
        };
        let left = area.width.saturating_sub(25);
        let table_area = part(1, 1, left, 7);
        let table = DataTable::new(
            &self.source,
            vec![
                Column::new("Service", Constraint::Fill(2)),
                Column::new("State", Constraint::Fill(2)),
                Column::new("p50", Constraint::Fill(1)),
            ],
        );
        table.sync(table_area, &mut self.table);
        table
            .state(&self.table)
            .controls(TableControls::new(
                TABLE,
                "Services",
                ItemControls::new(ROW),
                ItemControls::new(HEADER),
            ))
            .render(table_area, cx);
        let event = [(
            Date::from_ymd(2026, 12, 8).unwrap_or(Date::UNIX_EPOCH),
            Style::new().fg(cx.token(Token::Ok)),
        )];
        Monthly::new(self.date, event.as_slice())
            .state(WidgetState::Normal)
            .event_markers(true)
            .control(CALENDAR, "Release date")
            .render(part(left + 3, 1, 21, 8), cx);
        let log_rect = part(2, 10, area.width.saturating_sub(4), 5);
        self.log_height = log_rect.height;
        LogView::new(&self.entries)
            .target_width(8)
            .view_state(&self.log)
            .control(LOG, "Release log")
            .render(log_rect, cx);
        let filter = TextInput::new(&self.log.query, self.log.query.len())
            .style(text)
            .field_style(text.bg(cx.token(Token::Surface1)))
            .padding(1)
            .show_cursor(self.typing);
        Field::new("Filter")
            .id(FILTER)
            .focused(self.typing)
            .body(&filter)
            .render(part(2, 16, left.saturating_sub(2), 3), cx);
        let toggle = Toggle::new(self.log.follow).style(text).label("Follow log");
        NamedControl::new(FOLLOW, Role::Checkbox, &toggle).render(part(left + 3, 17, 19, 1), cx);
    }
}

impl App for Dashboard {
    fn update(&mut self, event: &Event) -> ControlFlow {
        if let Event::Key(key) = event
            && key.kind != KeyKind::Release
        {
            if key.code == KeyCode::Esc && !self.typing {
                return ControlFlow::Break;
            }
            self.input(key.code);
        }
        ControlFlow::Continue
    }

    fn render(&mut self, grid: &mut Grid, area: Rect, clusters: &mut ClusterTable) {
        let theme = Theme::builtin(Variant::Dark);
        self.draw(area, &mut RenderCx::new(grid, clusters, &theme));
    }

    fn render_frame(&mut self, frame: &mut RenderFrame<'_>, area: Rect) {
        let theme = Theme::builtin(Variant::Dark);
        let mode = frame.mode();
        let (grid, clusters, images) = frame.parts();
        self.draw(
            area,
            &mut RenderCx::new(grid, clusters, &theme)
                .render_mode(mode)
                .image_sink(images),
        );
    }
}

fn main() -> std::io::Result<()> {
    let (w, h) = terminal_size().unwrap_or((70, 20));
    run(Dashboard::default(), RunOptions::new(w, h))
}

#[cfg(test)]
mod tests {
    use super::*;
    use lunatui_runtime::{Agent, ControlState, HitMap, RenderMode, Selector};
    use lunatui_term::KeyEvent;

    #[derive(Default)]
    struct Capture {
        accept: bool,
        images: Vec<(Rect, lunatui_image::ImageSource)>,
    }

    impl lunatui_image::ImageSink for Capture {
        fn supports_pixels(&self) -> bool {
            true
        }
        fn pixel_target(&self, area: Rect) -> Option<lunatui_image::PixelTarget> {
            Some(lunatui_image::PixelTarget::new(
                lunatui_image::PixelSize::new(
                    u32::from(area.width) * 12,
                    u32::from(area.height) * 24,
                )?,
                false,
                Some([0, 0, 0]),
            ))
        }
        fn submit(&mut self, _: lunatui_image::ImageRequest<'_>) -> bool {
            false
        }
        fn submit_raster(
            &mut self,
            image: &lunatui_image::ImageSource,
            area: Rect,
            _: i32,
        ) -> bool {
            if self.accept {
                self.images.push((area, image.clone()));
            }
            self.accept
        }
    }

    fn frame(
        dashboard: &mut Dashboard,
        mode: lunatui_runtime::RenderMode,
        sink: &mut Capture,
    ) -> (Grid, HitMap) {
        let theme = Theme::builtin(Variant::Dark);
        let mut grid = Grid::new(70, 20);
        let mut clusters = ClusterTable::new();
        let mut hits = HitMap::new();
        dashboard.draw(
            Rect::new(0, 0, 70, 20),
            &mut RenderCx::new(&mut grid, &mut clusters, &theme)
                .image_sink(sink)
                .render_mode(mode)
                .hit_map(&mut hits),
        );
        (grid, hits)
    }

    type Test = Result<(), Box<dyn std::error::Error>>;

    fn hits(d: &mut Dashboard) -> HitMap {
        frame(d, RenderMode::Cell, &mut Capture::default()).1
    }

    fn named(d: &mut Dashboard, role: Role, name: &str, action: Action) -> Test {
        let mut agent = Agent::new();
        agent.act(&hits(d), Selector::new(role, name), action)?;
        let request = agent.take().ok_or("no request")?;
        d.apply(request.id, &request.action);
        Ok(())
    }

    fn key(d: &mut Dashboard, code: KeyCode) {
        d.update(&Event::Key(KeyEvent::press(code)));
    }

    #[test]
    fn sorted_rows_and_headers_agree_on_selection_and_scroll() -> Test {
        let mut by_key = Dashboard::default();
        let mut by_name = Dashboard::default();
        hits(&mut by_key);
        key(&mut by_key, KeyCode::Down);
        key(&mut by_key, KeyCode::Enter);
        named(&mut by_name, Role::ListItem, "Search", Action::Select)?;
        named(&mut by_name, Role::ListItem, "Search", Action::Activate)?;
        for d in [&mut by_key, &mut by_name] {
            let snap = Agent::snapshot(&hits(d), None);
            assert!(
                snap.find(Selector::new(Role::ListItem, "Search"))?
                    .ok_or("missing row")?
                    .states
                    .contains(&ControlState::Selected)
            );
        }
        key(&mut by_key, KeyCode::Char('s'));
        named(
            &mut by_name,
            Role::ColumnHeader,
            "Service",
            Action::Activate,
        )?;
        let before = Agent::snapshot(&hits(&mut by_name), None);
        let viewport = before
            .find(Selector::new(Role::Table, "Services"))?
            .ok_or("missing table before scrolling")?;
        assert_eq!(viewport.scroll.ok_or("missing scroll")?.offset, 1);
        key(&mut by_key, KeyCode::Char(']'));
        named(&mut by_name, Role::Table, "Services", Action::Scroll(1))?;
        let a = Agent::snapshot(&hits(&mut by_key), None);
        let b = Agent::snapshot(&hits(&mut by_name), None);
        assert_eq!(a, b);
        let table = a
            .find(Selector::new(Role::Table, "Services"))?
            .ok_or("missing table")?;
        assert_eq!(table.value.as_deref(), Some("Service ascending"));
        assert_eq!(table.scroll.ok_or("missing scroll")?.offset, 2);
        Ok(())
    }

    #[test]
    fn log_filter_follow_and_calendar_navigation_match_named_requests() -> Test {
        let mut keys = Dashboard::default();
        let mut api = Dashboard::default();
        hits(&mut keys);
        key(&mut keys, KeyCode::Char('k'));
        named(&mut api, Role::Log, "Release log", Action::Scroll(-1))?;
        assert_eq!(api.log.offset, 2);
        assert!(!api.log.follow);
        key(&mut keys, KeyCode::Char('f'));
        named(&mut api, Role::Checkbox, "Follow log", Action::Toggle)?;
        key(&mut keys, KeyCode::Char('/'));
        for c in "search".chars() {
            key(&mut keys, KeyCode::Char(c));
        }
        key(&mut keys, KeyCode::Enter);
        named(
            &mut api,
            Role::TextInput,
            "Filter",
            Action::SetValue("search".into()),
        )?;
        key(&mut keys, KeyCode::PageDown);
        named(
            &mut api,
            Role::Calendar,
            "Release date",
            Action::SetValue("2027-01-04".into()),
        )?;
        let snapshot = Agent::snapshot(&hits(&mut keys), None);
        assert_eq!(snapshot, Agent::snapshot(&hits(&mut api), None));
        let log = snapshot
            .find(Selector::new(Role::Log, "Release log"))?
            .ok_or("missing log")?;
        assert_eq!(log.scroll.ok_or("missing range")?.total, 2);
        assert_eq!(
            log.value.as_deref(),
            Some(
                "14:02:04 WARN search Readiness check delayed\n14:02:06 WARN search Restarting replica"
            )
        );
        assert_eq!(
            snapshot
                .find(Selector::new(Role::Checkbox, "Follow log"))?
                .ok_or("missing follow")?
                .checked,
            Some(true)
        );
        assert_eq!(
            snapshot
                .find(Selector::new(Role::Calendar, "Release date"))?
                .ok_or("missing date")?
                .value
                .as_deref(),
            Some("2027-01-04")
        );
        assert_eq!(
            Date::from_ymd(2024, 1, 31).map(|d| d.shift_months(1)),
            Date::from_ymd(2024, 2, 29)
        );
        Ok(())
    }

    #[test]
    fn pausing_follow_keeps_the_same_lines_after_append() -> Test {
        let mut d = Dashboard::default();
        named(&mut d, Role::Checkbox, "Follow log", Action::Toggle)?;
        let visible = |d: &mut Dashboard| -> Result<String, Box<dyn std::error::Error>> {
            Ok(Agent::snapshot(&hits(d), None)
                .find(Selector::new(Role::Log, "Release log"))?
                .and_then(|log| log.value.clone())
                .ok_or("missing visible log")?)
        };
        let before = visible(&mut d)?;
        d.entries
            .push(LogEntry::new(LogLevel::Info, "proxy", "Release complete"));
        assert_eq!(before, visible(&mut d)?);
        named(&mut d, Role::Checkbox, "Follow log", Action::Toggle)?;
        assert!(visible(&mut d)?.ends_with("INFO proxy Release complete"));
        Ok(())
    }

    #[test]
    fn sorting_flips_the_marker_inside_the_header_column() -> Test {
        let mut dashboard = Dashboard::default();
        let mut halves = Vec::new();
        for _ in 0..2 {
            key(&mut dashboard, KeyCode::Char('s'));
            let mut drawn = Capture {
                accept: true,
                ..Default::default()
            };
            let (_, map) = frame(&mut dashboard, RenderMode::Graphite, &mut drawn);
            let snap = Agent::snapshot(&map, None);
            let header = snap
                .find(Selector::new(Role::ColumnHeader, "Service"))?
                .ok_or("missing header")?
                .area;
            let raster = &drawn
                .images
                .iter()
                .find(|(r, _)| *r == header)
                .ok_or("missing header image")?
                .1;
            let stride = usize::try_from(raster.size().width())?;
            let height = usize::try_from(raster.size().height())?;
            let pixels = raster.rgba8_pixels().as_chunks::<4>().0;
            let mut count = [0, 0];
            for (y, row) in pixels.chunks(stride).enumerate() {
                count[usize::from(y >= height / 2)] += row[stride - 12..]
                    .iter()
                    .filter(|p| **p != pixels[0])
                    .count();
            }
            halves.push(count);
        }
        assert!(halves[0][1] > halves[0][0]);
        assert!(halves[1][0] > halves[1][1]);
        Ok(())
    }

    #[test]
    fn data_views_preserve_cells_on_decline_and_rasterize_each_region() -> Test {
        let mut d = Dashboard::default();
        let (cells, cell_hits) = frame(&mut d, RenderMode::Cell, &mut Capture::default());
        let (declined, _) = frame(&mut d, RenderMode::Graphite, &mut Capture::default());
        for y in 0..cells.height() {
            for x in 0..cells.width() {
                assert_eq!(cells.cell_bits(x, y), declined.cell_bits(x, y));
            }
        }
        let mut drawn = Capture {
            accept: true,
            ..Default::default()
        };
        let (_, graph_hits) = frame(&mut d, RenderMode::Graphite, &mut drawn);
        let snap = Agent::snapshot(&graph_hits, None);
        assert_eq!(snap, Agent::snapshot(&cell_hits, None));
        for target in [
            Selector::new(Role::ColumnHeader, "Service"),
            Selector::new(Role::Calendar, "Release date"),
            Selector::new(Role::Log, "Release log"),
        ] {
            let area = snap.find(target)?.ok_or("region is missing")?.area;
            assert!(drawn.images.iter().any(|(r, img)| {
                r.x >= area.x
                    && r.x < area.x + area.width
                    && r.y >= area.y
                    && r.y < area.y + area.height
                    && img
                        .rgba8_pixels()
                        .as_chunks::<4>()
                        .0
                        .iter()
                        .any(|rgb| rgb != &img.rgba8_pixels()[..4])
            }));
        }
        Ok(())
    }
}
