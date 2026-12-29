#[path = "../vendor/gpui-pre-linux/src/linux/wayland/repeat.rs"]
mod repeat;

use repeat::next_deadline;
use std::time::{Duration, Instant};

#[test]
fn normal_input_retains_compositor_cadence() {
    let start = Instant::now();
    let tick = Duration::from_millis(40);
    assert_eq!(next_deadline(start, start + tick / 4, tick), start + tick);
}

#[test]
fn delayed_input_never_replays_a_backlog() {
    let start = Instant::now();
    let tick = Duration::from_millis(25);
    for lag in [tick, tick * 3, Duration::from_secs(87)] {
        let finished = start + lag;
        assert_eq!(next_deadline(start, finished, tick), finished + tick);
    }
    assert!(next_deadline(start, start, Duration::ZERO) > start);
}
