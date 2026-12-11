// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::time::Duration;

use crate::model::{EventKind, GLIDE, Load, Model, Row};
use crate::sample::{AppUse, Pages, Reading, app_name, parse_meminfo, parse_ps, parse_vm_stat};

const VM_STAT: &str = "Mach Virtual Memory Statistics: (page size of 16384 bytes)
Pages free:                                    53224.
Pages active:                                 559072.
Pages wired down:                             273118.
Pages purgeable:                                5917.
Anonymous pages:                              778378.
Pages occupied by compressor:                 847655.
";

const GIB: u64 = 1 << 30;
const MIB: u64 = 1 << 20;

fn app(name: &str, bytes: u64) -> AppUse {
    AppUse {
        name: name.to_owned(),
        bytes,
        processes: 1,
        largest: bytes,
    }
}

fn reading(used: u64, apps: Vec<AppUse>) -> Reading {
    Reading {
        total: 18 * GIB,
        used,
        apps,
    }
}

#[test]
fn vm_stat_counts_app_wired_and_compressed_pages_as_used() {
    let pages = parse_vm_stat(VM_STAT);
    assert_eq!(pages.map(|p| p.size), Some(16384));
    assert_eq!(
        pages.map(Pages::used_bytes),
        Some((778_378 - 5_917 + 273_118 + 847_655) * 16384)
    );
    assert!(parse_vm_stat("not vm_stat output").is_none());
    assert!(
        parse_vm_stat("Mach Virtual Memory Statistics: (page size of 16384 bytes)\n").is_none()
    );
}

#[test]
fn meminfo_reports_total_and_used_from_available() {
    let text = "MemTotal:       16384000 kB\nMemFree: 100 kB\nMemAvailable:    4096000 kB\n";
    assert_eq!(
        parse_meminfo(text),
        Some((16_384_000 * 1024, 12_288_000 * 1024))
    );
    assert_eq!(parse_meminfo("MemTotal: 1 kB\n"), None);
}

#[test]
fn processes_group_under_their_application_bundle() {
    assert_eq!(
        app_name(
            "/Applications/Google Chrome.app/Contents/Frameworks/Google Chrome Helper (GPU).app/Contents/MacOS/Google Chrome Helper (GPU)"
        ),
        "Google Chrome"
    );
    assert_eq!(
        app_name("/Applications/Docker.app/Contents/MacOS/com.docker.backend"),
        "Docker"
    );
    assert_eq!(app_name("/usr/libexec/logd"), "logd");
    assert_eq!(app_name("-zsh"), "zsh");
}

#[test]
fn ps_output_sums_resident_size_per_app_including_helpers_and_skips_bad_lines() {
    let text = " 1000 /Applications/Slack.app/Contents/MacOS/Slack\n 3000 /Applications/Slack.app/Contents/Frameworks/Slack Helper.app/Contents/MacOS/Slack Helper\n   0 /sbin/zero\ngarbage\n 500 /bin/sh\n";
    let apps = parse_ps(text);
    let slack = apps.iter().find(|a| a.name == "Slack");
    assert_eq!(
        slack.map(|a| (a.bytes, a.processes, a.largest)),
        Some((4000 * 1024, 2, 3000 * 1024))
    );
    assert_eq!(apps[0].name, "Slack");
    assert_eq!(apps.len(), 2);
    assert!(apps.iter().all(|a| a.name != "zero" && a.name != "garbage"));
}

#[test]
fn load_levels_follow_the_thresholds() {
    assert_eq!(Load::of(0.84), Load::Nominal);
    assert_eq!(Load::of(0.85), Load::High);
    assert_eq!(Load::of(0.949), Load::High);
    assert_eq!(Load::of(0.95), Load::Crit);
}

#[test]
fn rows_list_the_top_apps_then_other_and_the_unaccounted_system_share() {
    let mut model = Model::new("mac".to_owned());
    let apps: Vec<AppUse> = (0..13)
        .map(|n| app(&format!("app{n:02}"), (13 - n) * GIB / 4))
        .collect();
    let sum: u64 = apps.iter().map(|a| a.bytes).sum();
    model.push(reading(sum + 2 * GIB, apps), "10:00:00");
    assert_eq!(model.rows.len(), 12);
    assert_eq!(model.rows[0].name(), "app00");
    assert!(matches!(model.rows[10], Row::Other(_)));
    assert_eq!(model.rows[11], Row::System(2 * GIB));
    let other: u64 = (10..13).map(|n| (13 - n) * GIB / 4).sum();
    assert_eq!(model.rows[10].bytes(), other);
}

#[test]
fn memory_shared_beyond_the_used_total_never_makes_system_negative() {
    let mut model = Model::new("mac".to_owned());
    model.push(reading(GIB, vec![app("a", 2 * GIB)]), "10:00:00");
    assert_eq!(model.rows.len(), 1);
    assert_eq!(model.denominator, 2 * GIB);
}

#[test]
fn a_jump_in_an_app_and_a_change_of_load_become_events() {
    let mut model = Model::new("mac".to_owned());
    model.push(reading(10 * GIB, vec![app("Chrome", 2 * GIB)]), "10:00:00");
    assert!(model.events.is_empty());
    model.push(
        reading(16 * GIB, vec![app("Chrome", 4 * GIB + GIB / 4)]),
        "10:00:01",
    );
    let kinds: Vec<_> = model
        .events
        .iter()
        .map(|e| (e.kind, e.text.as_str()))
        .collect();
    assert_eq!(
        kinds,
        [
            (EventKind::Level, "load nominal → high"),
            (EventKind::Growth, "Chrome +2.2 GB"),
        ]
    );
    assert_eq!(model.events[0].at, "10:00:01");
    model.push(
        reading(16 * GIB, vec![app("Chrome", 4 * GIB + GIB / 4)]),
        "10:00:02",
    );
    assert_eq!(model.events.len(), 2);
}

#[test]
fn history_keeps_four_seconds_per_app_and_twenty_for_the_total() {
    let mut model = Model::new("mac".to_owned());
    for n in 0..60_u64 {
        model.push(
            reading(GIB + n * 1024, vec![app("a", GIB + n * 1024 * 1024)]),
            "10:00:00",
        );
    }
    assert_eq!(model.series("a").len(), 8);
    assert_eq!(model.total.len(), 40);
    assert_eq!(model.delta("a"), Some(7 * 1024 * 1024));
    assert!((model.seconds_covered("a") - 3.5).abs() < 1e-9);
    assert_eq!(model.total.back().map(|p| p.0), Some(30.0));
}

#[test]
fn an_app_that_disappears_loses_its_history_and_selection_stays_in_range() {
    let mut model = Model::new("mac".to_owned());
    model.push(
        reading(2 * GIB, vec![app("a", GIB), app("b", GIB / 2)]),
        "10:00:00",
    );
    model.select(5);
    assert_eq!(model.selected, model.rows.len() - 1);
    model.push(reading(GIB, vec![app("a", GIB)]), "10:00:01");
    assert_eq!(model.series("b"), Vec::<f64>::new());
    assert!(model.selected < model.rows.len());
    model.select(-9);
    assert_eq!(model.selected, 0);
}

#[test]
fn a_new_sample_glides_the_bars_from_the_old_value_to_the_new_one() {
    let mut model = Model::new("mac".to_owned());
    model.reduced = true;
    model.push(
        reading(4 * GIB, vec![app("Safari", 1000 * MIB)]),
        "00:00:00",
    );
    assert_eq!(model.shown(&model.rows[0]), 1000 * MIB);
    model.reduced = false;
    model.set_time(Duration::from_secs(1));
    model.push(
        reading(4 * GIB, vec![app("Safari", 2000 * MIB)]),
        "00:00:01",
    );
    assert_eq!(model.shown(&model.rows[0]), 1000 * MIB);
    model.set_time(Duration::from_millis(1000) + GLIDE / 2);
    let middle = model.shown(&model.rows[0]);
    assert!(
        middle > 1500 * MIB && middle < 2000 * MIB,
        "eases out: {middle}"
    );
    model.set_time(Duration::from_millis(1000) + GLIDE);
    assert_eq!(model.shown(&model.rows[0]), 2000 * MIB);
}

#[test]
fn rows_reorder_where_their_glides_cross_and_selection_follows_the_screen_order() {
    let mut model = Model::new("mac".to_owned());
    model.reduced = true;
    model.push(
        reading(4 * GIB, vec![app("A", 2000 * MIB), app("B", 1000 * MIB)]),
        "00:00:00",
    );
    let name = |model: &Model, at: usize| model.rows[model.order()[at]].name().to_owned();
    assert_eq!((name(&model, 0), name(&model, 1)), ("A".into(), "B".into()));
    model.reduced = false;
    model.set_time(Duration::from_secs(1));
    model.push(
        reading(4 * GIB, vec![app("A", 1000 * MIB), app("B", 3000 * MIB)]),
        "00:00:01",
    );
    assert_eq!(name(&model, 0), "A", "still ahead until the values cross");
    model.set_time(Duration::from_secs(1) + GLIDE);
    assert_eq!((name(&model, 0), name(&model, 1)), ("B".into(), "A".into()));
    assert_eq!(
        model.rows[model.selected].name(),
        "A",
        "selection stays on A"
    );
    model.select(-1);
    assert_eq!(model.rows[model.selected].name(), "B");
}

#[test]
fn reverse_dns_helpers_use_their_product_name() {
    assert_eq!(
        app_name("/usr/libexec/com.apple.Virtualization.VirtualMachine"),
        "Virtualization"
    );
    assert_eq!(app_name("/usr/local/bin/node"), "node");
}

#[test]
fn shrinking_starting_and_quitting_apps_become_events_once_per_cooldown() {
    let mut model = Model::new("mac".to_owned());
    model.push(reading(10 * GIB, vec![app("Slack", GIB)]), "10:00:00");
    model.push(
        reading(10 * GIB, vec![app("Slack", GIB / 2), app("Figma", GIB / 2)]),
        "10:00:01",
    );
    let seen: Vec<_> = model
        .events
        .iter()
        .map(|e| (e.kind, e.text.as_str()))
        .collect();
    assert_eq!(
        seen,
        [
            (EventKind::Start, "Figma started · 0.5 GB"),
            (EventKind::Shrink, "Slack -0.5 GB"),
        ]
    );
    model.push(
        reading(10 * GIB, vec![app("Slack", GIB / 4), app("Figma", GIB / 2)]),
        "10:00:02",
    );
    assert_eq!(model.events.len(), 2);
    model.push(reading(10 * GIB, vec![app("Slack", GIB / 4)]), "10:00:03");
    assert_eq!(model.events[0].kind, EventKind::Quit);
    assert_eq!(model.events[0].text, "Figma quit · freed 0.5 GB");
}

fn crowded() -> Model {
    let mut model = Model::new("mac".to_owned());
    model.reduced = true;
    let apps = (0..12_u64)
        .map(|n| app(&format!("app{n:02}"), (13 - n) * GIB / 4))
        .collect();
    model.push(reading(12 * GIB, apps), "10:00:00");
    model
}

fn selected_cells(model: &Model, width: u16, height: u16) -> usize {
    let theme = lunatui_theme::Theme::builtin(lunatui_theme::Variant::Dark);
    let mut grid = lunatui_core::Grid::new(width, height);
    let mut clusters = lunatui_core::ClusterTable::new();
    {
        let mut cx = lunatui_widgets::RenderCx::new(&mut grid, &mut clusters, &theme);
        crate::view::draw(
            &mut cx,
            lunatui_core::Rect::new(0, 0, width, height),
            model,
            "10:00:00",
        );
    }
    (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .filter(|(x, y)| {
            grid.get(*x, *y)
                .is_some_and(|cell| cell.style().bg == crate::view::SELECTED)
        })
        .count()
}

#[test]
fn a_selected_row_below_a_short_table_paints_no_highlight_band() {
    let mut model = crowded();
    assert!(
        selected_cells(&model, 120, 36) > 0,
        "the top row is shown selected"
    );
    model.select(11);
    assert_eq!(selected_cells(&model, 120, 24), 0);
    assert!(
        selected_cells(&model, 120, 36) > 0,
        "a tall screen shows the last row"
    );
}

#[test]
fn selection_stays_on_the_same_app_when_ranks_change() {
    let mut model = crowded();
    model.select(2);
    let name = model.rows[model.selected].name().to_owned();
    let apps = (0..12_u64)
        .map(|n| app(&format!("app{n:02}"), (n + 1) * GIB / 4))
        .collect();
    model.push(reading(12 * GIB, apps), "10:00:01");
    assert_eq!(model.rows[model.selected].name(), name);
}

#[test]
fn only_the_largest_app_takes_the_load_colour_not_the_selected_row() {
    let mut model = Model::new("mac".to_owned());
    model.reduced = true;
    let apps = vec![app("big", 17 * GIB), app("small", GIB / 2)];
    model.push(reading(18 * GIB - GIB / 4, apps), "10:00:00");
    model.select(1);
    let reds = |model: &Model| {
        let theme = lunatui_theme::Theme::builtin(lunatui_theme::Variant::Dark);
        let mut grid = lunatui_core::Grid::new(120, 36);
        let mut clusters = lunatui_core::ClusterTable::new();
        {
            let mut cx = lunatui_widgets::RenderCx::new(&mut grid, &mut clusters, &theme);
            crate::view::draw(
                &mut cx,
                lunatui_core::Rect::new(0, 0, 120, 36),
                model,
                "10:00:00",
            );
        }
        let find = |name: &str| (0..36).find(|y| grid.row_display(*y, &clusters).contains(name));
        let (big, small) = (find("big").unwrap_or(0), find("small").unwrap_or(0));
        let warm = |y: u16| {
            (0..120).any(|x| {
                grid.get(x, y)
                    .is_some_and(|cell| cell.style().fg == lunatui_core::Color::Rgb(226, 98, 96))
            })
        };
        (warm(big), warm(small))
    };
    assert_eq!(reds(&model), (true, false));
}

fn screen(model: &Model, width: u16, height: u16) -> Vec<String> {
    let theme = lunatui_theme::Theme::builtin(lunatui_theme::Variant::Dark);
    let mut grid = lunatui_core::Grid::new(width, height);
    let mut clusters = lunatui_core::ClusterTable::new();
    {
        let mut cx = lunatui_widgets::RenderCx::new(&mut grid, &mut clusters, &theme);
        crate::view::draw(
            &mut cx,
            lunatui_core::Rect::new(0, 0, width, height),
            model,
            "10:00:00",
        );
    }
    (0..height)
        .map(|row| grid.row_display(row, &clusters))
        .collect()
}

#[test]
fn a_rule_sits_under_the_table_header_and_dividers_split_the_stats() {
    let lines = screen(&crowded(), 120, 36);
    let header = lines
        .iter()
        .position(|line| line.contains("SHARE") && line.contains("USED"));
    assert!(header.is_some(), "the table header is drawn");
    let header = header.unwrap_or_default();
    assert!(
        lines[header + 1].contains(&"─".repeat(40)),
        "the row under the header is a rule: {:?}",
        lines[header + 1]
    );
    assert!(lines[header + 2].contains("app00"), "rows start below it");
    let label = lines
        .iter()
        .position(|line| line.contains("USED") && line.contains("FREE"));
    assert!(label.is_some(), "the stat labels are drawn");
    let label = label.unwrap_or_default();
    assert_eq!(lines[label].matches('│').count(), 3);
    assert_eq!(lines[label + 1].matches('│').count(), 3);
}

#[test]
fn a_tiny_change_in_the_trend_text_has_no_sign() {
    let mut model = Model::new("mac".to_owned());
    model.reduced = true;
    let before = vec![app("app00", 3 * GIB)];
    let after = vec![app("app00", 3 * GIB - 10 * MIB)];
    model.push(reading(3 * GIB, before), "10:00:00");
    model.push(reading(3 * GIB, after), "10:00:01");
    let text = screen(&model, 120, 36).join("\n");
    assert!(text.contains("steady · 0.0 GB"), "{text}");
    assert!(!text.contains("-0.0"));
}

/// A model with three samples, so every app row has a trend and a change.
fn sampled() -> Model {
    let mut model = Model::new("mac".to_owned());
    model.reduced = true;
    for (step, clock) in [(0_u64, "10:00:00"), (1, "10:00:01"), (2, "10:00:02")] {
        let apps = (0..6_u64)
            .map(|n| app(&format!("app{n:02}"), (7 - n) * GIB / 4 + step * 64 * MIB))
            .collect();
        model.push(reading(10 * GIB, apps), clock);
    }
    model
}

#[test]
fn wide_layouts_keep_a_gap_between_panels_and_above_the_key_help() {
    for (width, height) in [(120, 36), (160, 48)] {
        let lines = screen(&sampled(), width, height);
        let titles = lines
            .iter()
            .find(|line| line.contains("APPS BY MEMORY"))
            .cloned()
            .unwrap_or_default();
        assert!(titles.contains("╮ ╭"), "{titles:?}");
        assert!(!titles.contains("╮╭"), "{titles:?}");
        let help = lines.len() - 1;
        assert!(lines[help].contains("q quit"), "{:?}", lines[help]);
        assert!(lines[help - 1].trim().is_empty(), "{:?}", lines[help - 1]);
    }
}

#[test]
fn trends_keep_a_gutter_from_the_change_and_bars_grow_when_wide() {
    let bar = |line: &str| line.chars().filter(|c| matches!(c, '━' | '─')).count();
    for (width, height, least) in [(80, 24, 7), (120, 36, 7), (160, 48, 12)] {
        let lines = screen(&sampled(), width, height);
        let rows: Vec<Vec<char>> = lines
            .iter()
            .filter(|line| line.contains("■ app0"))
            .map(|line| line.chars().collect())
            .collect();
        assert!(rows.len() >= 4, "{width}x{height}");
        for row in &rows {
            let last = row
                .iter()
                .rposition(|c| ('\u{2800}'..='\u{28ff}').contains(c))
                .unwrap_or_else(|| unreachable!("a trend at {width}x{height}"));
            let change = row[last + 1..]
                .iter()
                .position(|c| *c != ' ')
                .unwrap_or_else(|| unreachable!("a change at {width}x{height}"));
            assert!(change >= 2, "{width}x{height}: {row:?}");
            let line: String = row.iter().collect();
            assert!(bar(&line) >= least, "{width}x{height}: {line:?}");
        }
    }
}
