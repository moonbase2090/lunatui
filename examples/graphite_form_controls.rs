// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("README.md")]

use lunatui::{App, ControlFlow, RunOptions, run};
use lunatui_core::{ClusterTable, Grid, Rect, Style};
use lunatui_field::{Field, Form};
use lunatui_runtime::{AccessibilityRole, Act, Action, HitId, RenderFrame};
use lunatui_term::{Event, KeyCode, KeyKind, terminal_size};
use lunatui_theme::{Theme, Token, Variant};
use lunatui_widgets::{
    Block, ItemControls, NamedControl, RadioFlow, RadioGroup, RenderCx, TextInput, Toggle, Widget,
    WidgetState,
};

const PRIORITIES: [&str; 3] = ["Low priority", "Normal", "High"];
const TITLE: HitId = HitId(1);
const DUE: HitId = HitId(2);
const LOW: HitId = HitId(10);
const REMINDER: HitId = HitId(20);

#[derive(Clone, Debug, PartialEq, Eq)]
struct Task {
    title: String,
    due: String,
    priority: Option<usize>,
    reminder: bool,
    focus: HitId,
}

impl Default for Task {
    fn default() -> Self {
        Self {
            title: "Book Lisbon flights".into(),
            due: "Dec 1".into(),
            priority: Some(1),
            reminder: false,
            focus: TITLE,
        }
    }
}

impl Task {
    fn radio(&self) -> RadioGroup {
        RadioGroup::new(PRIORITIES)
            .flow(RadioFlow::Horizontal)
            .gap(2)
            .select(self.priority)
            .focus(self.radio_index())
            .controls(ItemControls::new(LOW))
    }

    fn radio_index(&self) -> Option<usize> {
        self.focus
            .0
            .checked_sub(LOW.0)
            .and_then(|n| usize::try_from(n).ok())
            .filter(|n| *n < PRIORITIES.len())
    }

    fn apply(&mut self, id: HitId, action: &Action) {
        if *action == Action::Focus {
            self.focus = id;
            return;
        }
        match id {
            TITLE => {
                self.title.act(action);
            }
            DUE => {
                self.due.act(action);
            }
            REMINDER => {
                self.reminder.act(action);
            }
            id => {
                if let Some(index) =
                    id.0.checked_sub(LOW.0)
                        .and_then(|n| usize::try_from(n).ok())
                {
                    self.radio().act(&mut self.priority, index, action);
                }
            }
        }
    }

    fn input(&mut self, code: KeyCode) {
        match code {
            KeyCode::Tab => {
                self.focus = match self.focus {
                    TITLE => DUE,
                    DUE => HitId(LOW.0 + u32::try_from(self.priority.unwrap_or(0)).unwrap_or(0)),
                    REMINDER => TITLE,
                    _ => REMINDER,
                };
            }
            KeyCode::Left | KeyCode::Right if self.radio_index().is_some() => {
                if let Some(i) = self
                    .radio()
                    .step(self.radio_index(), code == KeyCode::Right)
                {
                    self.focus = HitId(LOW.0 + u32::try_from(i).unwrap_or(0));
                    self.apply(self.focus, &Action::Select);
                }
            }
            KeyCode::Char(' ') if self.focus == REMINDER => self.apply(REMINDER, &Action::Toggle),
            KeyCode::Char(c) if self.focus == TITLE => self.title.push(c),
            KeyCode::Char(c) if self.focus == DUE => self.due.push(c),
            KeyCode::Backspace if self.focus == TITLE => {
                self.title.pop();
            }
            KeyCode::Backspace if self.focus == DUE => {
                self.due.pop();
            }
            _ => {}
        }
    }

    fn draw(&self, area: Rect, cx: &mut RenderCx<'_>) {
        Block::new()
            .style(Style::new().bg(cx.token(Token::Surface0)))
            .render(area, cx);
        let width = area.width.saturating_sub(4).min(44);
        let x = area.x + (area.width - width) / 2;
        let row = |y: u16, h: u16| {
            Rect::new(
                x,
                area.y.saturating_add(y),
                width,
                h.min(area.height.saturating_sub(y)),
            )
        };
        let title = TextInput::new(&self.title, self.title.len());
        Field::new("Task title")
            .body(&title)
            .required()
            .id(TITLE)
            .focused(self.focus == TITLE)
            .help("Shown in your task list")
            .render(row(1, 5), cx);
        let due = TextInput::new(&self.due, self.due.len());
        Form::new([Field::new("Due date").id(DUE).input_rows(2).body(&due)])
            .focus((self.focus == DUE).then_some(0))
            .render(row(7, 3), cx);
        self.radio().render(row(11, 1), cx);
        let toggle =
            Toggle::new(self.reminder)
                .label("Remind me")
                .state(if self.focus == REMINDER {
                    WidgetState::Focused
                } else {
                    WidgetState::Normal
                });
        NamedControl::new(REMINDER, AccessibilityRole::Checkbox, &toggle).render(row(14, 1), cx);
    }
}

impl App for Task {
    fn update(&mut self, event: &Event) -> ControlFlow {
        if let Event::Key(key) = event
            && key.kind != KeyKind::Release
        {
            if key.code == KeyCode::Esc {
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
    let (w, h) = terminal_size().unwrap_or((48, 17));
    run(Task::default(), RunOptions::new(w, h))
}

#[cfg(test)]
mod tests {
    use super::*;
    use lunatui_runtime::{Agent, ControlState, HitMap, Selector};
    use lunatui_term::KeyEvent;

    fn hits(task: &Task) -> HitMap {
        let mut map = HitMap::new();
        let mut grid = Grid::new(48, 17);
        let mut clusters = ClusterTable::new();
        let theme = Theme::builtin(Variant::Dark);
        task.draw(
            Rect::new(0, 0, 48, 17),
            &mut RenderCx::new(&mut grid, &mut clusters, &theme).hit_map(&mut map),
        );
        map
    }

    #[test]
    fn keyboard_and_named_actions_edit_the_same_task() -> Result<(), Box<dyn std::error::Error>> {
        use AccessibilityRole::{Checkbox, RadioButton, TextInput};
        let mut keyboard = Task::default();
        let mut automated = keyboard.clone();
        for code in [
            KeyCode::Char('!'),
            KeyCode::Tab,
            KeyCode::Char('2'),
            KeyCode::Tab,
            KeyCode::Right,
            KeyCode::Tab,
            KeyCode::Char(' '),
        ] {
            keyboard.update(&Event::Key(KeyEvent::press(code)));
        }
        let mut agent = Agent::new();
        for (role, name, action) in [
            (TextInput, "Task title", Action::Focus),
            (
                TextInput,
                "Task title",
                Action::SetValue("Book Lisbon flights!".into()),
            ),
            (TextInput, "Due date", Action::Focus),
            (TextInput, "Due date", Action::SetValue("Dec 12".into())),
            (RadioButton, "High", Action::Focus),
            (RadioButton, "High", Action::Select),
            (Checkbox, "Remind me", Action::Focus),
            (Checkbox, "Remind me", Action::Toggle),
        ] {
            agent.act(&hits(&automated), Selector::new(role, name), action)?;
            let request = agent.take().ok_or("missing control request")?;
            automated.apply(request.id, &request.action);
        }
        assert_eq!(keyboard, automated);
        let snapshot = Agent::snapshot(&hits(&automated), Some(automated.focus));
        let control = |role, name| snapshot.find(Selector::new(role, name)).ok().flatten();
        assert_eq!(
            control(TextInput, "Task title").and_then(|c| c.value.as_deref()),
            Some("Book Lisbon flights!")
        );
        assert_eq!(
            control(TextInput, "Due date").and_then(|c| c.value.as_deref()),
            Some("Dec 12")
        );
        assert!(
            control(RadioButton, "High")
                .is_some_and(|c| c.states.contains(&ControlState::Selected))
        );
        assert!(
            control(Checkbox, "Remind me").is_some_and(
                |c| c.checked == Some(true) && c.states.contains(&ControlState::Focused)
            )
        );
        Ok(())
    }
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

    fn frame(task: &Task, mode: lunatui_runtime::RenderMode, sink: &mut Capture) -> (Grid, HitMap) {
        let theme = Theme::builtin(Variant::Dark);
        let mut grid = Grid::new(48, 17);
        let mut clusters = ClusterTable::new();
        let mut hits = HitMap::new();
        task.draw(
            Rect::new(0, 0, 48, 17),
            &mut RenderCx::new(&mut grid, &mut clusters, &theme)
                .image_sink(sink)
                .render_mode(mode)
                .hit_map(&mut hits),
        );
        (grid, hits)
    }

    #[test]
    fn graphite_fields_keep_the_cell_hit_map_and_paint_the_focused_caret()
    -> Result<(), Box<dyn std::error::Error>> {
        use lunatui_runtime::RenderMode;
        let task = Task::default();
        let (cells, cell_hits) = frame(&task, RenderMode::Cell, &mut Capture::default());
        let (declined, _) = frame(&task, RenderMode::Graphite, &mut Capture::default());
        for y in 0..cells.height() {
            for x in 0..cells.width() {
                assert_eq!(cells.cell_bits(x, y), declined.cell_bits(x, y));
            }
        }
        let mut sink = Capture {
            accept: true,
            ..Default::default()
        };
        let (_, pixel_hits) = frame(&task, RenderMode::Graphite, &mut sink);
        assert_eq!(
            Agent::snapshot(&pixel_hits, Some(TITLE)),
            Agent::snapshot(&cell_hits, Some(TITLE))
        );
        let title = Selector::new(AccessibilityRole::TextInput, "Task title");
        let snapshot = Agent::snapshot(&pixel_hits, Some(TITLE));
        let area = snapshot.find(title)?.ok_or("missing title")?.area;
        let image_for = |capture: &Capture| {
            capture
                .images
                .iter()
                .find(|(r, _)| *r == area)
                .map(|(_, i)| i.clone())
                .ok_or("missing text field raster")
        };
        let focused = image_for(&sink)?;
        let mut other = Capture {
            accept: true,
            ..Default::default()
        };
        frame(
            &Task { focus: DUE, ..task },
            RenderMode::Graphite,
            &mut other,
        );
        let blurred = image_for(&other)?;
        let middle = usize::try_from(focused.size().height() / 2 * focused.size().width() * 4)?;
        let row_end = middle + usize::try_from(focused.size().width() * 4)?;
        assert_ne!(
            focused.rgba8_pixels()[middle + 12..row_end - 12],
            blurred.rgba8_pixels()[middle + 12..row_end - 12]
        );
        Ok(())
    }
}
