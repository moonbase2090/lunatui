//! Reviewer checks for motion scheduling and numerical stability.
use std::time::Duration;
use lunatui_runtime::{DampedSpring, Ease, STANDARD, Transition};
#[test]
fn stationary_transition_does_not_request_frames() {
    let mut t = Transition::at_rest(3.0);
    t.retarget(Duration::ZERO, 3.0, STANDARD, Ease::OutCubic);
    assert_eq!(t.value(Duration::from_millis(50)), 3.0);
    assert!(!t.is_running(Duration::from_millis(50)));
}
#[test]
fn strongly_overdamped_spring_still_moves() {
    let mut spring = DampedSpring::new(0.0, 1.0, 10_000.0, 1.0);
    spring.set_target(1.0);
    spring.advance(Duration::from_secs(10_000));
    assert!((spring.value() - 0.632_120_55).abs() < 0.000_1, "value={}",spring.value());
}
