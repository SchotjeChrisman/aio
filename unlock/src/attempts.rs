//! The wait after wrong passphrases (SPEC 2): 1 s after the first, doubling up to 15 min,
//! kept in attempts.json so a restart does not reset it.

use std::time::{Duration, SystemTime};

use serde::{Deserialize, Serialize};

use crate::utc;

const FIRST_WAIT: Duration = Duration::from_secs(1);
const LONGEST_WAIT: Duration = Duration::from_secs(15 * 60);

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Attempts {
    pub failures: u32,
    /// Milliseconds since the Unix epoch; 0 before any failure.
    pub last_failure_ms: u64,
}

impl Attempts {
    pub fn record_failure(&mut self, now: SystemTime) {
        self.failures = self.failures.saturating_add(1);
        self.last_failure_ms = utc::millis_since_epoch(now);
    }

    /// How long until the next attempt is accepted; `None` when one is accepted now.
    pub fn retry_after(&self, now: SystemTime) -> Option<Duration> {
        let next_allowed = utc::from_millis(self.last_failure_ms) + self.wait();
        next_allowed
            .duration_since(now)
            .ok()
            .filter(|remaining| !remaining.is_zero())
    }

    fn wait(&self) -> Duration {
        if self.failures == 0 {
            return Duration::ZERO;
        }
        let doublings = (self.failures - 1).min(31);
        FIRST_WAIT.saturating_mul(1 << doublings).min(LONGEST_WAIT)
    }
}

/// `Retry-After` is whole seconds; rounding up never invites a try that would be refused.
pub fn whole_seconds_up(duration: Duration) -> u64 {
    duration.as_secs() + u64::from(duration.subsec_nanos() > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after_failures(failures: u32, now: SystemTime) -> Attempts {
        let mut attempts = Attempts::default();
        for _ in 0..failures {
            attempts.record_failure(now);
        }
        attempts
    }

    #[test]
    fn the_wait_doubles_from_one_second_to_fifteen_minutes() {
        let now = utc::from_millis(1_797_811_200_000);
        let waits: Vec<_> = [1, 2, 3, 10, 11, 40]
            .iter()
            .map(|n| after_failures(*n, now).retry_after(now))
            .collect();
        let seconds = |s| Some(Duration::from_secs(s));
        assert_eq!(
            waits,
            vec![
                seconds(1),
                seconds(2),
                seconds(4),
                seconds(512),
                seconds(900),
                seconds(900)
            ]
        );
    }

    #[test]
    fn no_wait_before_a_failure_or_once_it_has_passed() {
        let now = utc::from_millis(1_797_811_200_000);
        assert_eq!(Attempts::default().retry_after(now), None);
        assert_eq!(
            after_failures(2, now).retry_after(now + Duration::from_secs(2)),
            None
        );
        assert_eq!(
            after_failures(2, now).retry_after(now + Duration::from_millis(1500)),
            Some(Duration::from_millis(500))
        );
    }

    #[test]
    fn retry_after_rounds_up() {
        assert_eq!(whole_seconds_up(Duration::from_millis(500)), 1);
        assert_eq!(whole_seconds_up(Duration::from_secs(4)), 4);
    }
}
