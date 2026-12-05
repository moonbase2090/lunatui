// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../lunatui-runtime/README.md")]

use std::io;

use lunatui_core::Rect;
use lunatui_runtime::{
    AccessibilityRole, ControlMetadata, ControlRange, FocusManager, HitId, HitMap, ScrollPosition,
};

fn main() -> io::Result<()> {
    let mut hits = HitMap::new();
    let mut focus = FocusManager::new();
    let button = Rect::new(1, 1, 8, 1);
    let input = Rect::new(1, 3, 20, 1);
    hits.push_control(
        HitId(1),
        button,
        0,
        ControlMetadata::new("Save", AccessibilityRole::Button),
    );
    hits.push_control(
        HitId(2),
        input,
        0,
        ControlMetadata::new("Email", AccessibilityRole::TextInput),
    );
    hits.push_control(
        HitId(3),
        Rect::new(1, 6, 12, 3),
        0,
        ControlMetadata::new("Uptime", AccessibilityRole::Text).value("12:04"),
    );
    hits.push_control(
        HitId(4),
        Rect::new(1, 10, 20, 1),
        0,
        ControlMetadata::new("Disk", AccessibilityRole::Meter).range(ControlRange::new(0, 100, 70)),
    );
    hits.push_control(
        HitId(5),
        Rect::new(1, 12, 40, 5),
        0,
        ControlMetadata::new("Build log", AccessibilityRole::Log)
            .scroll(ScrollPosition::new(12, 5, 40)),
    );
    hits.push_control(
        HitId(6),
        Rect::new(1, 18, 40, 5),
        0,
        ControlMetadata::new("Results", AccessibilityRole::Table)
            .scroll(ScrollPosition::new(0, 5, 9)),
    );
    hits.push(HitId(99), Rect::new(0, 5, 24, 1), 0);
    focus.register(HitId(1), button);
    focus.register(HitId(2), input);
    focus.focus(HitId(1));
    let mut output = io::stdout().lock();
    hits.write_accessibility_json(&mut output, focus.focused())?;
    focus.tab(false);
    hits.write_accessibility_json(&mut output, focus.focused())
}
