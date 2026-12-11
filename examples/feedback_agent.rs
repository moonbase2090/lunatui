// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("README.md")]

use std::error::Error;
use std::io::{self, Write};
use std::thread;
use std::time::Duration;

use lunatui_core::{ClusterTable, Grid, Rect, Size, Style};
use lunatui_runtime::{
    AccessibilityRole as Role, ActWith, Action, Agent, FocusManager, HitId, HitMap, LayerStack,
    Selector,
};
use lunatui_term::{ColorMode, Encoder};
use lunatui_theme::{Theme, Token, Variant};
use lunatui_widgets::{
    Block, ItemControls, NamedControl, NotificationCenter, NotificationId, NotificationLog,
    Paragraph, Popover, PopoverState, Popup, PopupState, RenderCx, ToastId, ToastKind, ToastScope,
    ToastStack, Widget,
};
use serde_json::json;

const SCREEN: Rect = Rect::new(0, 0, 90, 22);
const WORK: Rect = Rect::new(2, 5, 56, 14);
const FILTER: Rect = Rect::new(3, 3, 13, 1);
const POPOVER: HitId = HitId(2);
const INSPECTOR: HitId = HitId(3);
const FILTERS: HitId = HitId(4);
const HISTORY: HitId = HitId(5);
const TOASTS: u32 = 100;
const ENTRIES: u32 = 200;

struct Screen {
    layers: LayerStack,
    focus: FocusManager,
    inspector: PopupState,
    filters: PopoverState,
    toasts: ToastStack,
    history: NotificationLog,
    selected: Option<usize>,
}

impl Screen {
    fn new() -> Self {
        let mut history = NotificationLog::new(8);
        for (kind, message, time) in [
            (ToastKind::Info, "Queue started", "08:55"),
            (ToastKind::Info, "Worker connected", "09:02"),
            (ToastKind::Info, "Preview opened", "09:10"),
            (ToastKind::Info, "Assets synced", "09:14"),
            (ToastKind::Warning, "Retry queued", "09:23"),
            (ToastKind::Success, "Index ready", "09:29"),
            (ToastKind::Success, "Build ready", "09:32"),
        ] {
            history.push(kind, message, time);
        }
        let mut toasts = ToastStack::new();
        toasts.push(
            Duration::ZERO,
            None,
            ToastScope::Status,
            ToastKind::Success,
            "Build ready",
        );
        Self {
            layers: LayerStack::new(),
            focus: FocusManager::new(),
            inspector: PopupState::new(),
            filters: PopoverState::new(),
            toasts,
            history,
            selected: None,
        }
    }

    fn render(&mut self, line: &str, grid: &mut Grid, clusters: &mut ClusterTable) -> HitMap {
        let theme = Theme::builtin(Variant::Dark);
        let mut hits = HitMap::new();
        let mut cx = RenderCx::new(grid, clusters, &theme).hit_map(&mut hits);
        let surface = Style::new()
            .bg(cx.token(Token::Surface0))
            .fg(cx.token(Token::TextPrimary));
        let accent = surface.fg(cx.token(Token::Accent));
        cx.fill(SCREEN, surface, ' ');
        Paragraph::new("Deployments  /  Production")
            .style(accent)
            .render(Rect::new(2, 1, 55, 1), &mut cx);
        NamedControl::new(
            FILTERS,
            Role::Button,
            &Paragraph::new("[ Filters ]").style(accent),
        )
        .name("Filters")
        .render(FILTER, &mut cx);
        let table = Block::bordered().title(" Activity ");
        table.render(WORK, &mut cx);
        Paragraph::new(" Service       Result             Time\n api           healthy            09:32\n search        indexing finished  09:29\n worker        retry queued       09:23")
            .style(surface)
            .render(table.inner(WORK), &mut cx);
        let inspector = Popup::new(Paragraph::new("Production • api\nCommit ready to deploy"))
            .title("Inspector")
            .size(Size::new(24, 2))
            .backdrop(0.0)
            .position(&self.inspector)
            .control(INSPECTOR, None, 1);
        inspector.sync(WORK, &mut self.inspector);
        inspector.render(WORK, &mut cx);
        if let Some(layer) = self.filters.layer() {
            let panel = Popover::new(
                Paragraph::new("Environment: Production\nInclude completed builds"),
                FILTER,
            )
            .title("Filters")
            .size(Size::new(28, 2))
            .control(POPOVER, layer, self.layers.z(layer).unwrap_or(0));
            self.filters.place(&mut self.layers, panel.area(SCREEN));
            panel.render(SCREEN, &mut cx);
        }
        NotificationCenter::new(&self.history)
            .selected(self.selected)
            .controls(HISTORY, ItemControls::new(HitId(ENTRIES)))
            .render(Rect::new(59, 5, 29, 5), &mut cx);
        Paragraph::new(line)
            .style(accent)
            .render(Rect::new(2, 20, 86, 1), &mut cx);
        self.toasts.render_named(
            Duration::ZERO,
            SCREEN,
            |_| None,
            ItemControls::new(HitId(TOASTS)),
            &mut cx,
        );
        hits
    }

    fn act(
        &mut self,
        hits: &HitMap,
        selector: Selector<'_>,
        action: Action,
    ) -> Result<(), Box<dyn Error>> {
        let mut agent = Agent::new();
        agent.act(hits, selector, action)?;
        let request = agent.take().ok_or("action was not queued")?;
        let context = request.context();
        let accepted = match request.id {
            INSPECTOR => request
                .apply(&mut self.inspector, context)
                .value()
                .is_some_and(|outcome| outcome.is_taken()),
            FILTERS => self
                .filters
                .toggle_with(
                    &mut self.layers,
                    &mut self.focus,
                    FILTER,
                    Some(FILTERS),
                    context,
                )
                .value()
                .is_some(),
            POPOVER => self
                .filters
                .act(&mut self.layers, &mut self.focus, &request.action, context)
                .value()
                .is_some(),
            HitId(id) if id >= ENTRIES => request
                .apply(
                    &mut ActWith(|action: &Action| {
                        self.history.act(
                            &mut self.selected,
                            Some(NotificationId(id - ENTRIES)),
                            action,
                        )
                    }),
                    context,
                )
                .value()
                .is_some_and(|outcome| outcome.is_taken()),
            HitId(id) if id >= TOASTS => request
                .apply(
                    &mut ActWith(|action: &Action| {
                        self.toasts
                            .act(Duration::ZERO, ToastId(id - TOASTS), action)
                    }),
                    context,
                )
                .value()
                .is_some_and(|outcome| outcome.is_taken()),
            HISTORY => request
                .apply(
                    &mut ActWith(|action: &Action| {
                        self.history.act(&mut self.selected, None, action)
                    }),
                    context,
                )
                .value()
                .is_some_and(|outcome| outcome.is_taken()),
            _ => false,
        };
        if accepted {
            Ok(())
        } else {
            Err("action was ignored".into())
        }
    }
}

const STEPS: [(Role, &str, Action, &str); 8] = [
    (
        Role::Popup,
        "Inspector",
        Action::MoveBy {
            columns: 8,
            rows: 3,
        },
        "Move the inspector",
    ),
    (
        Role::Popup,
        "Inspector",
        Action::Reset,
        "Reset the inspector",
    ),
    (
        Role::Button,
        "Filters",
        Action::Activate,
        "Open the filter popover",
    ),
    (
        Role::Popover,
        "Filters",
        Action::Dismiss,
        "Dismiss the popover",
    ),
    (
        Role::Notification,
        "Index ready (5)",
        Action::Activate,
        "Mark Index ready as read",
    ),
    (
        Role::Toast,
        "Build ready (0)",
        Action::Dismiss,
        "Dismiss the toast",
    ),
    (
        Role::Notification,
        "Retry queued (4)",
        Action::Dismiss,
        "Remove Retry queued from history",
    ),
    (
        Role::List,
        "Notifications",
        Action::Scroll(6),
        "Scroll to older notifications",
    ),
];

fn main() -> Result<(), Box<dyn Error>> {
    let cast = std::env::args().any(|arg| arg == "--cast");
    let mut out = io::stdout().lock();
    if cast {
        writeln!(
            out,
            "{}",
            json!({"version": 2, "width": SCREEN.width, "height": SCREEN.height, "timestamp": 0, "env": {"TERM": "xterm-256color"}})
        )?;
    } else {
        out.write_all(b"\x1b[?1049h\x1b[?25l")?;
    }
    let mut screen = Screen::new();
    let mut grid = Grid::new(SCREEN.width, SCREEN.height);
    let mut clusters = ClusterTable::new();
    let mut hits = screen.render("Named controls ready", &mut grid, &mut clusters);

    let mut encoder = Encoder::new();
    let blank = Grid::new(SCREEN.width, SCREEN.height);
    for (index, action) in std::iter::once(None)
        .chain(STEPS.into_iter().map(Some))
        .enumerate()
    {
        if let Some((role, name, action, line)) = action {
            let layer = if role == Role::Popover {
                screen.filters.layer()
            } else {
                None
            };
            screen.act(&hits, Selector::new(role, name).layer(layer), action)?;
            hits = screen.render(line, &mut grid, &mut clusters);
        }
        let screen = encoder.encode_diff(&blank, &grid, &clusters, ColorMode::TrueColor);
        if cast {
            writeln!(
                out,
                "{}",
                json!([
                    index,
                    "o",
                    format!("\x1b[0m\x1b[2J\x1b[H{}", std::str::from_utf8(screen)?)
                ])
            )?;
        } else {
            out.write_all(b"\x1b[0m\x1b[2J\x1b[H")?;
            out.write_all(screen)?;
            out.flush()?;
            thread::sleep(Duration::from_secs(1));
        }
    }
    if !cast {
        out.write_all(b"\x1b[0m\x1b[?25h\x1b[?1049l")?;
    }
    Ok(())
}
