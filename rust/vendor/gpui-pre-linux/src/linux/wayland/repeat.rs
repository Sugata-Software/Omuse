//! Wayland key repeat is paced by the client. Missing a deadline must not
//! accumulate input debt while the window is rendering or processing a command.
use std::time::{Duration, Instant};

pub(crate) fn next_deadline(scheduled: Instant, finished: Instant, interval: Duration) -> Instant {
    let interval = interval.max(Duration::from_millis(1));
    let next = scheduled + interval;
    if next > finished {
        next
    } else {
        finished + interval
    }
}
