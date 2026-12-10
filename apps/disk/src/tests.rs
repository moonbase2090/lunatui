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
