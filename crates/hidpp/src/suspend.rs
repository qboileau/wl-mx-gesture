//! Detects system suspends, which silently drop the gesture button diversion on the receiver side.

use std::time::{Duration, Instant, SystemTime};

/// Wall and monotonic clocks drift apart by far less than this when the system stays awake.
const MIN_SUSPEND: Duration = Duration::from_secs(5);

/// `Instant` follows CLOCK_MONOTONIC on Linux, which stops during suspend while the wall clock keeps going.
pub(crate) struct SuspendDetector {
    monotonic: Instant,
    wall: SystemTime,
}

impl SuspendDetector {
    pub fn new() -> Self {
        Self { monotonic: Instant::now(), wall: SystemTime::now() }
    }

    /// Whether the system was suspended since the previous call.
    pub fn resumed(&mut self) -> bool {
        let previous = std::mem::replace(self, Self::new());
        let wall = self.wall.duration_since(previous.wall).unwrap_or_default();
        suspended(self.monotonic - previous.monotonic, wall)
    }
}

fn suspended(monotonic_elapsed: Duration, wall_elapsed: Duration) -> bool {
    wall_elapsed.saturating_sub(monotonic_elapsed) >= MIN_SUSPEND
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wall_clock_running_ahead_means_a_suspend() {
        let awake = Duration::from_secs(2);
        assert!(!suspended(awake, awake + Duration::from_millis(10)));
        assert!(suspended(awake, awake + Duration::from_secs(3600)));
        assert!(!suspended(awake, Duration::ZERO));
    }
}
