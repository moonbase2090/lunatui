// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use core::time::Duration;

use lunatui_motion::{
    BorderDraw, Ease, FrameClock, Grouped, Keyed, MotionPolicy, Ramp, Space, Stagger, Timing,
    Value, Wipe, WipeFrom, slide_offset,
};

fn ms(value: u64) -> Duration {
    Duration::from_millis(value)
}

#[test]
fn frame_clock_slots_follow_real_time_without_drift() {
    let mut clock = FrameClock::fps60();
    let mut last = clock.tick(Duration::ZERO);
    for index in 1..=10_000_u64 {
        let real = Duration::from_nanos(index * 1_000_000_000 / 60 + 1_000);
        last = clock.tick(real);
        assert_eq!(last.index, index);
        assert_eq!(last.skipped, 0);
    }
    assert_eq!(last.time, Duration::from_nanos(166_666_666_667));
}

#[test]
fn slot_start_times_map_back_to_their_slot() {
    for fps in [24, 30, 50, 60, 120, 144] {
        let clock = FrameClock::new(fps);
        for index in 0..10_000 {
            assert_eq!(
                clock.slot_at(clock.slot_time(index)),
                index,
                "{fps} fps slot {index}"
            );
        }
    }
}

#[test]
fn late_frames_skip_slots_instead_of_slowing_time() {
    let mut clock = FrameClock::fps60();
    clock.tick(Duration::ZERO);
    let late = clock.tick(ms(50));
    assert_eq!(late.index, 3);
    assert_eq!(late.skipped, 2);
    assert_eq!(late.time, ms(50));
    assert_eq!(late.dt, ms(50));
    let after = clock.tick(ms(1_234));
    assert!(ms(1_234).saturating_sub(after.time) < Duration::from_nanos(16_666_667));
    assert!(after.time <= ms(1_234));
    let back = clock.tick(ms(1_000));
    assert_eq!(back.index, after.index);
    assert_eq!(back.dt, Duration::ZERO);
    assert_eq!(clock.next_deadline(), clock.slot_time(after.index + 1));
}

#[test]
fn value_glides_and_lands_on_target() {
    let mut value = Value::new(10.0);
    assert_eq!(value.get(ms(0)), 10.0);
    assert!(!value.is_moving(ms(0)));
    value.retarget(110.0, ms(100), Timing::new(ms(400), Ease::OutCubic));
    assert_eq!(value.get(ms(100)), 10.0);
    let mid = value.get(ms(300));
    assert!(
        mid > 60.0 && mid < 110.0,
        "out-cubic is past halfway at half time: {mid}"
    );
    assert!(value.is_moving(ms(300)));
    assert_eq!(value.get(ms(500)), 110.0);
    assert!(!value.is_moving(ms(500)));
    assert_eq!(value.settles_at(), ms(500));
}

#[test]
fn retarget_mid_flight_keeps_position_and_speed() {
    let timing = Timing::new(ms(500), Ease::InOutCubic);
    let mut value = Value::new(0.0);
    value.retarget(100.0, ms(0), timing);
    let at = ms(200);
    let before = value.get(at);
    let speed_before = value.velocity(at);
    value.retarget(-50.0, at, timing);
    assert!((value.get(at) - before).abs() < 1e-9, "no jump in position");
    let speed_after = value.velocity(at);
    assert!(
        (speed_after - speed_before).abs() < speed_before.abs() * 0.01 + 1e-6,
        "no kink in speed: {speed_before} then {speed_after}"
    );
    assert_eq!(value.get(ms(700)), -50.0);
}

#[test]
fn rapid_retargets_stay_continuous_and_settle() {
    let timing = Timing::new(ms(450), Ease::OutCubic);
    let mut value = Value::new(0.0);
    let mut previous = value.get(Duration::ZERO);
    for step in 0..=2_000_u64 {
        let now = ms(step);
        if step % 100 == 0 {
            let target = if (step / 100) % 2 == 0 { 1_000.0 } else { 0.0 };
            let before = value.get(now);
            value.retarget(
                target + f64::from(u32::try_from(step).unwrap_or(0)),
                now,
                timing,
            );
            assert!((value.get(now) - before).abs() < 1e-6, "jump at {step} ms");
        }
        let current = value.get(now);
        assert!(
            (current - previous).abs() < 40.0,
            "step too large at {step} ms"
        );
        previous = current;
    }
    assert_eq!(value.get(ms(2_450)), value.target());
    assert!(!value.is_moving(ms(2_450)));
}

#[test]
fn set_with_the_same_target_does_not_restart() {
    let timing = Timing::new(ms(400), Ease::Linear);
    let mut value = Value::new(0.0);
    value.set(100.0, ms(0), timing);
    value.set(100.0, ms(200), timing);
    assert_eq!(value.get(ms(200)), 50.0);
    assert_eq!(value.get(ms(400)), 100.0);
}

#[test]
fn reduced_motion_snaps_values_and_staggers() {
    let reduced = MotionPolicy::new(true);
    let timing = Timing::new(ms(600), Ease::OutCubic).with_policy(reduced);
    let mut value = Value::new(0.0);
    value.retarget(42.0, ms(10), timing);
    assert_eq!(value.get(ms(10)), 42.0);
    assert!(!value.is_moving(ms(10)));
    let stagger = Stagger::new(ms(100), Timing::new(ms(400), Ease::OutCubic)).with_policy(reduced);
    for index in 0..8 {
        assert_eq!(stagger.progress(index, Duration::ZERO), 1.0);
    }
    assert_eq!(stagger.total(8), Duration::ZERO);
    let played = Timing::new(ms(600), Ease::OutCubic).with_policy(MotionPolicy::new(false));
    assert_eq!(
        played.duration,
        ms(600),
        "content motion is not capped at 300 ms"
    );
}

#[test]
fn keyed_values_enter_and_reorder() {
    let mut rows = Keyed::new(Timing::new(ms(300), Ease::Linear));
    rows.set("a", 0.0, ms(0));
    rows.set("b", 1.0, ms(0));
    assert_eq!(
        rows.get(&"a", ms(0)),
        Some(0.0),
        "first sight shows the target"
    );
    rows.set("a", 1.0, ms(100));
    rows.set("b", 0.0, ms(100));
    assert_eq!(rows.get(&"a", ms(250)), Some(0.5));
    assert_eq!(rows.get(&"b", ms(250)), Some(0.5));
    assert!(rows.is_moving(ms(250)));
    assert!(!rows.is_moving(ms(400)));
    let mut counts = Keyed::new(Timing::new(ms(200), Ease::Linear)).enter_from(0.0);
    counts.set(7_u32, 1_000.0, ms(0));
    assert_eq!(counts.get(&7, ms(100)), Some(500.0), "enter_from counts up");
    counts.retain(|key| *key != 7);
    assert!(counts.is_empty());
}

#[test]
fn stagger_schedule_is_exact() {
    let stagger = Stagger::new(ms(80), Timing::new(ms(320), Ease::Linear).delayed(ms(40)));
    assert_eq!(stagger.start(0), ms(40));
    assert_eq!(stagger.start(3), ms(280));
    assert_eq!(stagger.progress(3, ms(280)), 0.0);
    assert_eq!(stagger.progress(3, ms(440)), 0.5);
    assert_eq!(stagger.progress(3, ms(600)), 1.0);
    assert_eq!(stagger.total(4), ms(600));
    assert!(
        stagger.total(12) > ms(300),
        "a long list may run past 300 ms"
    );
    assert!(!stagger.is_done(4, ms(599)));
    assert!(stagger.is_done(4, ms(600)));
    assert_eq!(slide_offset(0.0, 3), 3);
    assert_eq!(slide_offset(0.5, 4), 2);
    assert_eq!(slide_offset(1.0, 3), 0);
}

#[test]
fn border_draw_orders_the_perimeter() {
    let (w, h) = (10, 4);
    let clockwise = BorderDraw::Clockwise;
    assert_eq!(clockwise.position(w, h, 0, 0), Some(0.0));
    assert_eq!(clockwise.position(w, h, 0, 1), Some(1.0));
    assert_eq!(
        clockwise.position(w, h, 4, 1),
        None,
        "inside cells are not border"
    );
    let top_right = clockwise.position(w, h, 9, 0).unwrap_or_default();
    let bottom_right = clockwise.position(w, h, 9, 3).unwrap_or_default();
    assert!(top_right < bottom_right);
    let from_top = BorderDraw::FromTop;
    assert_eq!(from_top.position(w, h, 4, 0), from_top.position(w, h, 5, 0));
    assert!(
        from_top.position(w, h, 4, 0).unwrap_or(1.0) < 0.1,
        "drawing starts mid-top"
    );
    assert_eq!(
        from_top.position(w, h, 0, 1),
        from_top.position(w, h, 9, 1),
        "both strokes reach the sides together"
    );
    assert_eq!(from_top.position(w, h, 4, 3).map(|p| p > 0.9), Some(true));
}

#[test]
fn ramp_endpoints_and_perceptual_midpoint() {
    let red = [255, 0, 0];
    let blue = [0, 0, 255];
    let lab = Ramp::new(&[red, blue]);
    assert_eq!(lab.at(0.0), red);
    assert_eq!(lab.at(1.0), blue);
    assert_eq!(lab.at(-3.0), red);
    assert_eq!(lab.at(f32::NAN), red);
    let mid = lab.at(0.5);
    let naive = [128, 0, 128];
    assert_ne!(mid, naive, "OKLab midpoint is not the sRGB average");
    let lch = lab.space(Space::Oklch);
    assert_eq!(lch.at(0.0), red);
    assert_eq!(lch.at(1.0), blue);
    assert_ne!(
        lch.at(0.5),
        mid,
        "OKLCH turns the hue instead of cutting across"
    );
    assert_eq!(lab.cycle(0.25, 0.0), lab.at(0.25));
    assert_eq!(lab.cycle(0.0, 1.5), lab.at(0.5));
    assert_eq!(lab.cycle(0.5, 4.0), lab.at(0.5));
    let positioned = Ramp::with_positions(&[(0.0, red), (0.8, red), (1.0, blue)]);
    assert_eq!(positioned.at(0.7), red);
    assert_eq!(Ramp::new(&[]).at(0.5), [0, 0, 0]);
}

#[test]
fn wipe_uncovers_from_its_edge() {
    let wipe = Wipe::new(WipeFrom::Left, 3.0);
    for x in 0..20 {
        assert_eq!(wipe.coverage(0.0, 20, 4, x, 0), 0.0);
        assert_eq!(wipe.coverage(1.0, 20, 4, x, 0), 1.0);
    }
    let mut last = 1.0;
    for x in 0..20 {
        let c = wipe.coverage(0.5, 20, 4, x, 1);
        assert!(c <= last, "coverage falls away from the left edge");
        last = c;
    }
    let soft = (0..20)
        .map(|x| wipe.coverage(0.5, 20, 4, x, 0))
        .filter(|c| *c > 0.0 && *c < 1.0)
        .count();
    assert!(
        (2..=4).contains(&soft),
        "the soft edge spans about three cells: {soft}"
    );
    let centre = Wipe::new(WipeFrom::Centre, 2.0);
    assert!(centre.coverage(0.3, 40, 10, 20, 5) > centre.coverage(0.3, 40, 10, 0, 0));
}

#[test]
fn grouped_prints_fixed_width_counts() {
    assert_eq!(Grouped::new(0.0, 0).to_string(), "0");
    assert_eq!(Grouped::new(999.4, 0).to_string(), "999");
    assert_eq!(Grouped::new(1_000.0, 0).to_string(), "1,000");
    assert_eq!(Grouped::new(12_345_678.0, 2).to_string(), "12,345,678.00");
    assert_eq!(Grouped::new(-0.004, 2).to_string(), "0.00");
    assert_eq!(
        Grouped::new(1_000_000.0, 0).separator(' ').to_string(),
        "1 000 000"
    );
}

#[test]
fn every_curve_starts_at_zero_and_ends_at_one() {
    for ease in Ease::ALL {
        assert!(ease.apply(0.0).abs() < 1e-6, "{ease:?} at 0");
        assert!((ease.apply(1.0) - 1.0).abs() < 1e-6, "{ease:?} at 1");
    }
    assert!(Ease::OutBack.apply(0.7) > 1.0, "back overshoots");
    assert!(Ease::OutExpo.apply(0.3) > 0.85, "expo arrives early");
    assert!(Ease::OutQuart.apply(0.5) > Ease::OutQuad.apply(0.5));
}

#[test]
fn series_scrolls_smoothly_through_fast_samples() {
    use lunatui_motion::{Series, Smooth};
    let mut series = Series::new(8, Timing::new(ms(500), Ease::OutCubic)).smooth(Smooth::Linear);
    series.extend((0..8).map(f64::from));
    let mut points = Vec::new();
    series.resample(ms(0), 8, &mut points);
    assert_eq!(points, (0..8).map(f64::from).collect::<Vec<_>>());
    let mut previous_first = points[0];
    let mut next = 8_u32;
    for step in 1..=3_000_u64 {
        let now = ms(step);
        if step % 120 == 0 {
            series.push(f64::from(next), now);
            next += 1;
        }
        series.resample(now, 15, &mut points);
        let first = points[0];
        assert!(
            first >= previous_first - 1e-9,
            "scrolled backwards at {step} ms"
        );
        assert!(
            first - previous_first < 0.05,
            "jumped at {step} ms: {previous_first} to {first}"
        );
        previous_first = first;
    }
    assert!(!series.is_moving(ms(4_000)));
    series.resample(ms(4_000), 8, &mut points);
    let newest = f64::from(next - 1);
    assert_eq!(points.last().copied(), Some(newest));
    assert_eq!(points[0], newest - 7.0);
    assert!(series.samples().count() <= 16, "old samples are dropped");
}

#[test]
fn monotone_smoothing_never_overshoots() {
    use lunatui_motion::Series;
    let mut series = Series::new(5, Timing::INSTANT);
    series.extend([0.0, 10.0, 10.0, 0.0, 5.0]);
    let mut points = Vec::new();
    series.resample(Duration::ZERO, 200, &mut points);
    assert!(points.iter().all(|value| (0.0..=10.0).contains(value)));
    assert_eq!(points[0], 0.0);
    assert_eq!(points.last().copied(), Some(5.0));
}

#[test]
fn blend_series_stretches_and_mixes() {
    use lunatui_motion::blend_series;
    let mut out = Vec::new();
    blend_series(&[0.0, 10.0], &[10.0, 20.0, 30.0], 0.5, &mut out);
    assert_eq!(out, [5.0, 12.5, 20.0]);
    blend_series(&[1.0, 2.0], &[3.0, 4.0], 1.0, &mut out);
    assert_eq!(out, [3.0, 4.0]);
}

#[test]
fn set_latest_updates_the_newest_point_without_scrolling() {
    use lunatui_motion::{Series, Smooth};
    let mut series = Series::new(3, Timing::new(ms(300), Ease::Linear)).smooth(Smooth::Linear);
    series.extend([1.0, 2.0, 3.0]);
    series.set_latest(7.0);
    assert!(!series.is_moving(ms(0)));
    let mut points = Vec::new();
    series.resample(ms(0), 3, &mut points);
    assert_eq!(points, [1.0, 2.0, 7.0]);
    assert_eq!(series.latest(), Some(7.0));
    series.push(4.0, ms(0));
    series.resample(ms(300), 3, &mut points);
    assert_eq!(points, [2.0, 7.0, 4.0]);
    let mut empty = Series::new(3, Timing::INSTANT);
    empty.set_latest(5.0);
    assert_eq!(empty.latest(), Some(5.0));
}

#[test]
fn ramp_exports_stops_for_vector_renderers() {
    let ramp = Ramp::with_positions(&[(0.0, [255, 0, 0]), (0.25, [0, 255, 0]), (1.0, [0, 0, 255])]);
    let stops: Vec<_> = ramp.stops().collect();
    assert_eq!(
        stops,
        [(0.0, [255, 0, 0]), (0.25, [0, 255, 0]), (1.0, [0, 0, 255])]
    );
    let dense: Vec<_> = ramp.dense_stops(9).collect();
    assert_eq!(dense.len(), 9);
    assert_eq!(dense[0], (0.0, [255, 0, 0]));
    assert_eq!(dense[8], (1.0, [0, 0, 255]));
    assert_eq!(dense[4].1, ramp.at(0.5));
    let flowing: Vec<_> = ramp.dense_cycle(3, 1.0).collect();
    assert_eq!(flowing[0].1, ramp.at(1.0), "phase 1 starts at the far end");
}

#[test]
fn grouped_handles_huge_and_rounding_values() {
    assert_eq!(Grouped::new(999.96, 1).to_string(), "1,000.0");
    assert_eq!(
        Grouped::new(1e18, 0).to_string(),
        "1,000,000,000,000,000,000"
    );
    assert_eq!(Grouped::new(f64::INFINITY, 0).to_string(), "inf");
    assert_eq!(Grouped::new(-1_234.5, 1).to_string(), "-1,234.5");
}

#[test]
fn adjacent_nan_samples_do_not_panic() {
    for smooth in [
        lunatui_motion::Smooth::Monotone,
        lunatui_motion::Smooth::Linear,
    ] {
        let mut series =
            lunatui_motion::Series::new(4, Timing::new(ms(500), Ease::Linear)).smooth(smooth);
        series.extend([1.0, f64::NAN, f64::NAN, 4.0]);
        let mut out = Vec::new();
        series.resample(ms(0), 7, &mut out);
        assert_eq!(out.len(), 7);
        assert!((out[0] - 1.0).abs() < 1e-9, "{smooth:?}: {out:?}");
        assert!((out[6] - 4.0).abs() < 1e-9, "{smooth:?}: {out:?}");
        assert!(out[2].is_nan() && out[3].is_nan(), "{smooth:?}: {out:?}");
    }
}

#[test]
fn a_nan_sample_leaves_the_far_segments_finite() {
    let mut series = lunatui_motion::Series::new(6, Timing::new(ms(500), Ease::Linear));
    series.extend([0.0, 1.0, 2.0, f64::NAN, 4.0, 5.0]);
    let mut out = Vec::new();
    series.resample(ms(0), 11, &mut out);
    assert!(out[..5].iter().all(|point| point.is_finite()), "{out:?}");
    assert!(out[8..].iter().all(|point| point.is_finite()), "{out:?}");
    assert_eq!(out[4], 2.0);
    assert!((out[1] - 0.5).abs() < 0.05, "{out:?}");
}

#[test]
fn monotone_smoothing_is_flat_at_a_peak() {
    let mut series = lunatui_motion::Series::new(3, Timing::new(ms(500), Ease::Linear));
    series.extend([0.0, 1.0, 0.5]);
    let mut out = Vec::new();
    series.resample(ms(0), 41, &mut out);
    let peak = out[20];
    assert!((peak - 1.0).abs() < 1e-9, "{out:?}");
    let at_top = out.iter().filter(|point| **point > 1.0 - 1e-6).count();
    assert_eq!(
        at_top, 1,
        "the curve rounds over the peak instead of flattening against it: {out:?}"
    );
    for side in [19, 21] {
        let dip = peak - out[side];
        assert!(
            dip > 1e-4 && dip < 0.02,
            "slope at the peak is not zero: {out:?}"
        );
    }
}

#[test]
fn retargets_beyond_max_layers_fold_and_stay_continuous() {
    let timing = Timing::new(ms(450), Ease::OutCubic);
    let mut value = Value::new(0.0);
    let mut target = 0.0;
    for step in 0..30_u32 {
        let now = ms(40) * step;
        let before = value.get(now);
        target = if step % 2 == 0 { 1_000.0 } else { -1_000.0 } + f64::from(step);
        value.retarget(target, now, timing);
        let after = value.get(now);
        assert!(
            (after - before).abs() < 1e-6,
            "jump at retarget {step}: {before} -> {after}"
        );
        let later = value.get(now + ms(20));
        assert!(
            (later - after).abs() < 200.0,
            "fold lost a motion at retarget {step}: {after} -> {later}"
        );
    }
    let last = ms(40) * 29;
    assert!(value.is_moving(last));
    assert!((value.get(last + ms(450)) - target).abs() < 1e-9);
    assert!(!value.is_moving(last + ms(450)));
}

#[test]
fn zero_duration_timing_waits_for_its_delay() {
    let step = Timing::new(Duration::ZERO, Ease::Linear).delayed(ms(200));
    assert_eq!(step.progress(ms(199)), 0.0);
    assert_eq!(step.progress(ms(200)), 1.0);
    let mut value = Value::new(0.0);
    value.retarget(10.0, ms(0), step);
    assert_eq!(value.get(ms(100)), 0.0);
    assert!(value.is_moving(ms(100)));
    assert_eq!(value.get(ms(200)), 10.0);
}
