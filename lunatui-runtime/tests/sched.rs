// Copyright (c) 2026 Moonbase 2090 LLC
// SPDX-License-Identifier: MIT

#![doc = include_str!("../README.md")]

use std::time::Duration;

use lunatui_runtime::{SchedulePoll, Scheduler, State};

const FRAME: Duration = Duration::from_millis(16);

#[test]
fn idle_poll_waits_without_timer_wakeups() {
    let mut sched = Scheduler::idle();
    assert_eq!(sched.poll(Duration::ZERO, false), SchedulePoll::WaitInput);
    assert_eq!(sched.timer_wakeups(), 0);
    assert_eq!(sched.state(), State::Idle);
}

#[test]
fn idle_poll_renders_when_input_arrives() {
    let mut sched = Scheduler::idle();
    assert_eq!(sched.poll(Duration::ZERO, true), SchedulePoll::Render);
    assert_eq!(sched.state(), State::Dirty);
}

#[test]
fn animating_poll_sleeps_until_the_frame_deadline() {
    let mut sched = Scheduler::animating(FRAME);
    assert_eq!(sched.poll(Duration::ZERO, false), SchedulePoll::Render);
    assert_eq!(
        sched.poll(Duration::from_millis(5), false),
        SchedulePoll::SleepUntil(FRAME)
    );
    assert_eq!(sched.timer_wakeups(), 1);
}

#[test]
fn dirty_poll_always_renders() {
    let mut sched = Scheduler::idle();
    sched.on_input();
    assert_eq!(sched.poll(Duration::ZERO, false), SchedulePoll::Render);
}

#[test]
fn dirty_settles_to_idle_after_present() {
    let mut sched = Scheduler::idle();
    assert_eq!(sched.poll(Duration::ZERO, true), SchedulePoll::Render);
    sched.after_present(Duration::ZERO, Duration::ZERO);
    assert_eq!(sched.state(), State::Idle);
    assert_eq!(sched.poll(Duration::ZERO, false), SchedulePoll::WaitInput);
    assert_eq!(sched.poll(Duration::ZERO, false), SchedulePoll::WaitInput);
}

#[test]
fn dirty_during_animation_resumes_animating() {
    let mut sched = Scheduler::animating(FRAME);
    assert_eq!(sched.poll(Duration::ZERO, false), SchedulePoll::Render);
    sched.after_present(Duration::ZERO, Duration::ZERO);
    assert_eq!(
        sched.poll(Duration::from_millis(5), true),
        SchedulePoll::Render
    );
    sched.after_present(Duration::from_millis(5), Duration::ZERO);
    assert_eq!(sched.state(), State::Animating);
    assert_eq!(
        sched.poll(Duration::from_millis(5), false),
        SchedulePoll::SleepUntil(FRAME)
    );
}

#[test]
fn slow_dirty_present_during_animation_applies_backpressure() {
    let mut sched = Scheduler::animating(FRAME);
    assert_eq!(sched.poll(Duration::ZERO, false), SchedulePoll::Render);
    sched.after_present(Duration::ZERO, Duration::ZERO);
    assert_eq!(
        sched.poll(Duration::from_millis(5), true),
        SchedulePoll::Render
    );
    sched.after_present(Duration::from_millis(5), FRAME.saturating_mul(2));
    assert!(sched.dropped_frames() >= 1);
    assert_eq!(sched.state(), State::Animating);
    assert_ne!(
        sched.poll(Duration::from_millis(5), false),
        SchedulePoll::Render
    );
}

#[test]
fn slow_present_drops_intermediate_animation_frames() {
    let mut sched = Scheduler::animating(FRAME);
    assert_eq!(sched.poll(Duration::ZERO, false), SchedulePoll::Render);
    sched.after_present(Duration::ZERO, FRAME.saturating_mul(3));
    assert!(sched.dropped_frames() >= 2);
}

#[test]
fn run_loop_frames_stay_on_the_60_fps_grid() {
    // The run loop's scheduler starts idle; once animating, every deadline is a 60 fps grid
    // slot, so frames rendered a little late do not push later frames back.
    let mut sched = Scheduler::idle();
    sched.resume_animation(Duration::ZERO);
    let mut now = Duration::ZERO;
    let mut renders = 0_u64;
    while now < Duration::from_secs(10) {
        match sched.poll(now, false) {
            SchedulePoll::Render => {
                renders += 1;
                // Each frame wakes 2 ms late and takes 3 ms to present.
                sched.after_present(now, Duration::from_millis(3));
                now += Duration::from_millis(2);
            }
            SchedulePoll::SleepUntil(deadline) => {
                let grid = lunatui_runtime::motion::FrameClock::fps60();
                let on_grid = grid.slot_time(grid.slot_at(deadline));
                assert_eq!(on_grid, deadline, "deadline {deadline:?} is off the grid");
                now = deadline + Duration::from_millis(2);
            }
            SchedulePoll::WaitInput => unreachable!("animating"),
        }
    }
    assert!(
        (595..=601).contains(&renders),
        "ten seconds at 60 fps is 600 frames, got {renders}"
    );
}
