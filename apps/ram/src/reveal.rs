// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

use lunatui_core::{Grid, Rect};
use lunatui_look::{fade_rect, wipe};
use lunatui_runtime::Ease;

use crate::model::Model;
use crate::view::{self, BACKGROUND};

const LENGTH_MS: u64 = 520;
const ROW_START_MS: u64 = 560;
const ROW_STEP_MS: u64 = 55;
const ROW_LENGTH_MS: u64 = 320;
const DONE_MS: u64 = 2200;

fn progress(now: u64, delay: u64, length: u64) -> f32 {
    let elapsed = now.saturating_sub(delay);
    let t = u16::try_from(elapsed.min(length) * 1000 / length).unwrap_or(1000);
    Ease::OutCubic.apply(f32::from(t) / 1000.0)
}

fn bring_in(grid: &mut Grid, area: Rect, now: u64, delay: u64) {
    let p = progress(now, delay, LENGTH_MS);
    if p >= 1.0 {
        return;
    }
    fade_rect(grid, area, BACKGROUND, 1.0 - p);
    wipe(grid, area, BACKGROUND, (p * 1.35).min(1.0));
}

pub(crate) fn finish(grid: &mut Grid, area: Rect, model: &Model) {
    let now = u64::try_from(model.now.as_millis()).unwrap_or(u64::MAX);
    if model.reduced || now >= DONE_MS {
        return;
    }
    let Some(plan) = view::plan(view::content(area), model) else {
        return;
    };
    let rows = plan.apps.height.saturating_sub(3);
    for place in 0..rows {
        let delay = ROW_START_MS + ROW_STEP_MS * u64::from(place);
        let p = progress(now, delay, ROW_LENGTH_MS);
        if p < 1.0 {
            let row = Rect::new(
                plan.apps.x + 1,
                plan.apps.y + 2 + place,
                plan.apps.width.saturating_sub(2),
                1,
            );
            fade_rect(grid, row, BACKGROUND, 1.0 - p);
        }
    }
    let mut sections = vec![
        (plan.top, 0),
        (plan.strip, 90),
        (plan.bar, 180),
        (plan.apps, 270),
        (plan.footer, 560),
    ];
    sections.extend(plan.chart.map(|chart| (chart, 380)));
    sections.extend(plan.events.map(|log| (log, 480)));
    for (rect, delay) in sections {
        bring_in(grid, rect, now, delay);
    }
}
