// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use std::fs;
use std::io;
use std::path::Path;
use std::time::{Duration, Instant};

use lunatui::render_once;
use lunatui_motion::MotionPolicy;
use lunatui_term::{Event, KeyCode, KeyEvent};

use super::{App, Browser, DiskApp, Motion, Scanning, State, scan, view};

fn write_fixture(root: &Path) -> io::Result<()> {
    fs::create_dir_all(root.join("archive/old"))?;
    fs::create_dir(root.join("notes"))?;
    fs::write(root.join("archive/old/large.bin"), vec![0x49; 64 * 1024])?;
    fs::write(root.join("notes/readme.txt"), b"notes")?;
    fs::write(root.join("top.txt"), b"small file")
}

#[test]
fn ranks_allocated_space_and_regular_files_across_subfolders() -> io::Result<()> {
    let fixture = tempfile::tempdir()?;
    write_fixture(fixture.path())?;
    #[cfg(unix)]
    {
        fs::hard_link(
            fixture.path().join("archive/old/large.bin"),
            fixture.path().join("archive/old/large-alias.bin"),
        )?;
        std::os::unix::fs::symlink(fixture.path(), fixture.path().join("self"))?;
    }

    let inventory = scan::scan(fixture.path(), |_| true)?;
    let root = &inventory.folders[0];
    assert_eq!(root.counts.files, 3);
    assert_eq!(root.counts.folders, 3);
    assert_eq!(root.children.len(), 2);
    assert_eq!(
        inventory.folders[root.children[0]].path,
        Path::new("archive")
    );
    assert_eq!(root.files.len(), 3);
    assert!(root.files[0].path.starts_with("archive/old"));
    assert!(root.files[0].bytes > root.files[1].bytes);
    assert_eq!(
        root.counts.bytes,
        root.files.iter().map(|file| file.bytes).sum::<u64>()
    );
    Ok(())
}

#[test]
fn enter_opens_the_selected_folder_and_backspace_returns_to_the_cached_parent() -> io::Result<()> {
    let fixture = tempfile::tempdir()?;
    write_fixture(fixture.path())?;
    let mut app = DiskApp {
        root_label: "~".to_owned(),
        motion: Motion::new(MotionPolicy::new(true)),
        theme: view::theme(),
        state: State::Ready(Browser::new(scan::scan(fixture.path(), |_| true)?)),
        measurements: None,
    };
    fs::remove_dir_all(fixture.path().join("archive"))?;
    app.update(&Event::Key(KeyEvent::press(KeyCode::Enter)));
    let (grid, clusters) = render_once(&mut app, 110, 28);
    assert!(grid.row_display(0, &clusters).contains("~/archive"));
    let top_file = grid.row_display(11, &clusters);
    assert!(top_file.contains("large.bin"));
    assert!(top_file.contains("old"));

    app.update(&Event::Key(KeyEvent::press(KeyCode::Backspace)));
    let (grid, clusters) = render_once(&mut app, 110, 28);
    assert_eq!(
        grid.row_display(0, &clusters)
            .split_whitespace()
            .collect::<Vec<_>>(),
        ["DISK", "~"]
    );
    let top_file = grid.row_display(11, &clusters);
    assert!(top_file.contains("large.bin"));
    assert!(top_file.contains(Path::new("archive").join("old").to_string_lossy().as_ref()));
    assert_eq!(view::safe_label("this\nfile"), "this�file");
    Ok(())
}

#[test]
fn an_unreadable_root_reports_an_error() -> io::Result<()> {
    let fixture = tempfile::tempdir()?;
    let missing = fixture.path().join("missing");
    assert_eq!(
        scan::scan(&missing, |_| true)
            .err()
            .map(|error| error.kind()),
        Some(io::ErrorKind::NotFound)
    );
    Ok(())
}

#[test]
fn the_first_frame_shows_the_scan_even_for_an_empty_folder() -> io::Result<()> {
    let fixture = tempfile::tempdir()?;
    let mut app = DiskApp {
        root_label: "~".to_owned(),
        motion: Motion::new(MotionPolicy::new(false)),
        theme: view::theme(),
        state: State::Scanning(Scanning::new(fixture.path().to_owned())),
        measurements: None,
    };
    let (grid, clusters) = render_once(&mut app, 130, 38);
    assert!(grid.row_display(5, &clusters).contains("Scanning ~"));
    assert!((0..38).any(|row| grid.row_display(row, &clusters).contains("Reading folders")));
    assert!(app.needs_animation_frames());
    Ok(())
}

#[test]
fn rank_previews_include_real_entries_and_activity_before_the_scan_finishes() -> io::Result<()> {
    let fixture = tempfile::tempdir()?;
    write_fixture(fixture.path())?;
    let mut previews = Vec::new();
    let inventory = scan::scan(fixture.path(), |preview| {
        previews.push(preview);
        true
    })?;
    assert!(previews.iter().any(|preview| {
        preview.current.as_os_str().is_empty()
            && preview.folders.len() == 2
            && preview.counts.files == 1
            && preview
                .files
                .first()
                .is_some_and(|file| file.path.as_ref() == Path::new("top.txt"))
    }));
    let root = &inventory.folders[0];
    assert_eq!(
        root.files[0].bytes,
        inventory.folders[root.children[0]].counts.bytes
    );
    let samples = inventory.folders[root.children[0]].activity.samples();
    assert!(samples.iter().any(|&value| value > 0.0));
    assert!(
        inventory
            .events
            .iter()
            .any(|event| event.folder == Path::new("archive") && event.counts.files == 1)
    );
    Ok(())
}

#[test]
fn counts_ease_from_the_current_value_and_reduced_motion_snaps() {
    let start = Instant::now();
    let first = scan::Counts {
        bytes: 1024,
        files: 50,
        folders: 10,
    };
    let next = scan::Counts {
        bytes: 2048,
        files: 75,
        folders: 15,
    };
    let mut motion = Motion::new(MotionPolicy::new(false));
    motion.frame(start, false);
    motion.retarget_counts(first);
    assert_eq!(motion.counts().files, 0);
    motion.frame(start + Duration::from_millis(80), false);
    let drawn = motion.counts().files;
    assert!((1..50).contains(&drawn));
    motion.retarget_counts(next);
    assert_eq!(motion.counts().files, drawn);
    motion.frame(start + Duration::from_millis(500), false);
    assert_eq!(motion.counts().files, next.files);
    assert!(!motion.active());

    let mut reduced = Motion::new(MotionPolicy::new(true));
    reduced.frame(start, false);
    reduced.retarget_counts(next);
    assert_eq!(reduced.counts().files, next.files);
    assert!(!reduced.active());
}

#[test]
fn folder_navigation_starts_on_the_first_render_after_idle() {
    let start = Instant::now();
    let mut motion = Motion::new(MotionPolicy::new(false));
    motion.frame(start, false);
    motion.frame(start + Duration::from_millis(600), false);
    assert!(!motion.active());

    motion.navigate();
    assert!(motion.active());
    let first = start + Duration::from_secs(5);
    motion.frame(first, false);
    assert!(motion.folder() <= f32::EPSILON);
    motion.frame(first + Duration::from_millis(80), false);
    assert!(motion.folder() > 0.0 && motion.folder() < 1.0);
    motion.frame(first + Duration::from_millis(180), false);
    assert!(motion.folder() >= 1.0);
    assert!(!motion.active());
}

#[test]
fn rank_and_share_follow_the_folder_when_rankings_change() {
    let start = Instant::now();
    let row = |id, bytes| scan::FolderRow {
        id,
        name: format!("folder-{id}").into(),
        counts: scan::Counts {
            bytes,
            ..scan::Counts::default()
        },
        activity: scan::Activity::default(),
    };
    let totals = |bytes| scan::Counts {
        bytes,
        ..scan::Counts::default()
    };
    let before = [row(1, 600), row(2, 400)];
    let after = [row(2, 900), row(1, 600)];

    let mut motion = Motion::new(MotionPolicy::new(false));
    motion.frame(start, false);
    motion.retarget_rows(before.iter(), totals(1000));
    let change = start + Duration::from_millis(600);
    motion.frame(change, false);
    motion.retarget_rows(after.iter(), totals(1500));
    assert_eq!(motion.row_rank(1), Some(0.0));
    assert_eq!(motion.row_share(1), Some(0.6));

    motion.frame(change + Duration::from_millis(80), false);
    assert!(
        motion
            .row_rank(1)
            .is_some_and(|rank| rank > 0.0 && rank < 1.0)
    );
    assert!(
        motion
            .row_share(1)
            .is_some_and(|share| share > 0.4 && share < 0.6)
    );
    motion.frame(change + Duration::from_millis(180), false);
    assert!(!motion.active());
}

#[test]
fn the_opening_reveals_bands_in_order_and_reduced_motion_snaps() {
    let start = Instant::now();
    let mut motion = Motion::new(MotionPolicy::new(false));
    motion.frame(start, false);
    motion.frame(start + Duration::from_millis(120), false);
    assert!(motion.band(0) > motion.band(1));
    assert!(motion.band(1) > motion.band(2));
    motion.frame(start + Duration::from_millis(500), false);
    assert!(motion.band(3) >= 1.0);
    assert!(!motion.active());

    let mut reduced = Motion::new(MotionPolicy::new(true));
    reduced.frame(start, false);
    assert!(reduced.band(3) >= 1.0);
    reduced.navigate();
    assert!(reduced.folder() >= 1.0);
    assert!(!reduced.active());
}

fn ready_screen(width: u16, height: u16) -> io::Result<Vec<Vec<char>>> {
    let fixture = tempfile::tempdir()?;
    write_fixture(fixture.path())?;
    let mut app = DiskApp {
        root_label: "~".to_owned(),
        motion: Motion::new(MotionPolicy::new(true)),
        theme: view::theme(),
        state: State::Ready(Browser::new(scan::scan(fixture.path(), |_| true)?)),
        measurements: None,
    };
    let (grid, clusters) = render_once(&mut app, width, height);
    Ok((0..height)
        .map(|row| {
            let mut line: Vec<char> = grid.row_display(row, &clusters).chars().collect();
            line.resize(usize::from(width), ' ');
            line
        })
        .collect())
}

fn find(line: &[char], text: &str) -> Option<usize> {
    let text: Vec<char> = text.chars().collect();
    line.windows(text.len()).position(|window| window == text)
}

#[test]
fn content_keeps_a_margin_and_a_gap_above_the_key_help() -> io::Result<()> {
    for (width, height) in [(80, 24), (130, 38), (160, 48)] {
        let rows = ready_screen(width, height)?;
        for row in &rows {
            assert!(row[..2].iter().all(|c| *c == ' '), "{row:?}");
            assert!(row[row.len() - 2..].iter().all(|c| *c == ' '), "{row:?}");
        }
        let help = rows.len() - 1;
        assert!(find(&rows[help], "q Quit").is_some(), "{:?}", rows[help]);
        let gap = rows[help - 1].iter().all(|c| *c == ' ');
        assert_eq!(gap, height >= 30, "{width}x{height}");
    }
    Ok(())
}

#[test]
fn the_scan_chart_label_starts_its_chart_and_log_text_lines_up() -> io::Result<()> {
    for (width, height) in [(80, 24), (130, 38), (160, 48)] {
        let rows = ready_screen(width, height)?;
        let header = rows
            .iter()
            .find(|row| find(row, "Scan I/O").is_some())
            .unwrap_or_else(|| unreachable!("the folder table at {width}x{height}"));
        let label = find(header, "Scan I/O").unwrap_or_default();
        let charts: Vec<usize> = rows
            .iter()
            .filter_map(|row| {
                row.iter()
                    .position(|c| ('\u{2800}'..='\u{28ff}').contains(c))
            })
            .collect();
        assert!(!charts.is_empty(), "{width}x{height}");
        assert!(
            charts.iter().all(|&chart| chart == label),
            "{charts:?} {label}"
        );
        assert!(
            header[label - 2..label].iter().all(|c| *c == ' '),
            "{header:?}"
        );
        if width >= 94 {
            let complete = rows
                .iter()
                .find_map(|row| find(row, "Scan complete"))
                .unwrap_or_else(|| unreachable!("the scan log at {width}x{height}"));
            let started = rows
                .iter()
                .find_map(|row| find(row, "Scan started"))
                .unwrap_or_else(|| unreachable!("the scan log at {width}x{height}"));
            assert_eq!(complete, started, "{width}x{height}");
        }
    }
    Ok(())
}
