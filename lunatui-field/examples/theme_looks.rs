// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

//! A mail client drawn with Block, List, Form, Field and Button under one theme file.
//!
//! ```sh
//! cargo run -p lunatui-field --example theme_looks -- --theme classic
//! cargo run -p lunatui-field --example theme_looks -- --theme lunatui-field/examples/themes/soft.toml
//! ```
//!
//! `--theme` takes a bundled theme id or a path to a TOML theme file. `--profile` is
//! `truecolor`, `256` or `16`. Focus moves from the folder list to the form fields and
//! the buttons, one step a second. `--frames` and `--fps` set the length; `--snapshot
//! --tick N` prints one frame as text.

use std::env;
use std::io::{self, Write};
use std::thread;
use std::time::{Duration, Instant};

use lunatui_button::{Button, Variant, WidgetState};
use lunatui_core::{ClusterTable, Grid, Rect};
use lunatui_field::{Field, Form};
use lunatui_term::{ColorMode, Encoder};
use lunatui_test::prepared_theme;
use lunatui_theme::{Profile, Theme, load_bundled, theme_from_toml};
use lunatui_widgets::{Block, List, Paragraph, RenderCx, VecSource, Widget};

const FOLDERS: [&str; 5] = ["Inbox", "Drafts", "Sent", "Archive", "Spam"];
const STEPS: u32 = 6;

fn load(spec: &str) -> Result<Theme, String> {
    let is_file = std::path::Path::new(spec)
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("toml"));
    let theme = if is_file {
        let text = std::fs::read_to_string(spec).map_err(|error| format!("{spec}: {error}"))?;
        theme_from_toml(&text).map_err(|error| format!("{spec}: {error}"))?
    } else {
        load_bundled(spec).map_err(|error| error.to_string())?
    };
    Ok(theme.for_background(Some(true)))
}

/// Which control has focus at `step`: 0 the folder list, 1 to 3 the fields, 4 and 5 the buttons.
fn draw(grid: &mut Grid, clusters: &mut ClusterTable, theme: &Theme, area: Rect, step: u32) {
    *grid = Grid::new(area.width, area.height);
    let mut cx = RenderCx::new(grid, clusters, theme);
    let folders_area = Rect::new(area.x, area.y, 18, area.height);
    let folders = Block::bordered().title("Folders").focused(step == 0);
    folders.render(folders_area, &mut cx);
    let rows = FOLDERS.iter().map(|row| vec![(*row).to_owned()]).collect();
    List::new(VecSource::from_rows(rows))
        .selected(Some(2))
        .render(folders.inner_for(folders_area, theme), &mut cx);

    let right = Rect::new(
        area.x + 19,
        area.y,
        area.width.saturating_sub(19),
        area.height,
    );
    let compose = Block::bordered()
        .title("New message")
        .focused((1..=3).contains(&step));
    compose.render(right, &mut cx);
    let inner = compose.inner_for(right, theme);
    let to = Paragraph::new("ada@example.com");
    let subject = Paragraph::new("Release notes");
    let body = Paragraph::new("Draft attached.");
    let form_area = Rect::new(
        inner.x,
        inner.y,
        inner.width,
        inner.height.saturating_sub(2),
    );
    Form::new([
        Field::new("To").body(&to).focused(step == 1),
        Field::new("Subject").body(&subject).focused(step == 2),
        Field::new("Body")
            .body(&body)
            .help("Plain text")
            .focused(step == 3),
    ])
    .focus(
        step.checked_sub(1)
            .map(|index| index as usize)
            .filter(|index| *index < 3),
    )
    .render(form_area, &mut cx);

    let y = inner.y + inner.height.saturating_sub(1);
    let state = |focused: bool| {
        if focused {
            WidgetState::Focused
        } else {
            WidgetState::Normal
        }
    };
    Button::new("Send")
        .state(state(step == 4))
        .render(Rect::new(inner.x, y, 10, 1), &mut cx);
    Button::new("Discard")
        .variant(Variant::Outline)
        .state(state(step == 5))
        .render(Rect::new(inner.x + 11, y, 13, 1), &mut cx);
}

fn main() -> io::Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let value = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let number =
        |name: &str, default: u32| value(name).and_then(|v| v.parse().ok()).unwrap_or(default);
    let spec = value("--theme").unwrap_or_else(|| "classic".to_owned());
    let theme = load(&spec).map_err(io::Error::other)?;
    let profile = match value("--profile").as_deref() {
        Some("256") => Profile::Ansi256,
        Some("16") => Profile::Ansi16,
        _ => Profile::TrueColor,
    };
    let theme = prepared_theme(&theme, profile);
    let width = u16::try_from(number("--width", 64)).unwrap_or(64);
    let height = u16::try_from(number("--height", 14)).unwrap_or(14);
    let area = Rect::new(0, 0, width, height);
    let mut clusters = ClusterTable::new();
    let mut next = Grid::new(width, height);
    if args.iter().any(|a| a == "--snapshot") {
        draw(
            &mut next,
            &mut clusters,
            &theme,
            area,
            number("--tick", 0) % STEPS,
        );
        print!("{}", next.display_text(&clusters));
        return Ok(());
    }
    let fps = number("--fps", 10).max(1);
    let frames = number("--frames", STEPS * fps);
    let period = Duration::from_secs(1) / fps;
    let mut previous = Grid::new(width, height);
    let mut encoder = Encoder::new();
    let mut out = io::stdout().lock();
    out.write_all(b"\x1b[?1049h\x1b[?25l")?;
    let started = Instant::now();
    for tick in 0..frames {
        draw(&mut next, &mut clusters, &theme, area, (tick / fps) % STEPS);
        let mut frame = b"\x1b[?2026h".to_vec();
        frame.extend_from_slice(encoder.encode_diff(
            &previous,
            &next,
            &clusters,
            ColorMode::TrueColor,
        ));
        frame.extend_from_slice(b"\x1b[?2026l");
        out.write_all(&frame)?;
        out.flush()?;
        std::mem::swap(&mut previous, &mut next);
        let due = started + period * (tick + 1);
        thread::sleep(due.saturating_duration_since(Instant::now()));
    }
    out.write_all(b"\x1b[0m\x1b[?25h\x1b[?1049l")?;
    out.flush()
}
