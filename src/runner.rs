//! The wait loop. Time is injected so it can be tested without sleeping.

use std::time::{Duration, Instant};

pub trait Clock {
    fn elapsed(&self) -> Duration;
    fn sleep(&self, duration: Duration);
}

pub struct SystemClock {
    start: Instant,
}

impl SystemClock {
    pub fn start() -> Self {
        Self {
            start: Instant::now(),
        }
    }
}

impl Clock for SystemClock {
    fn elapsed(&self) -> Duration {
        self.start.elapsed()
    }

    fn sleep(&self, duration: Duration) {
        std::thread::sleep(duration);
    }
}

/// Calls `attempt(number, elapsed)` until it returns true or `timeout` passes.
/// Returns the elapsed time when ready, or `Err(timeout)` when it ran out.
/// There is always a last attempt at the deadline.
pub fn wait_until(
    clock: &impl Clock,
    timeout: Duration,
    interval: Duration,
    mut attempt: impl FnMut(u32, Duration) -> bool,
) -> Result<Duration, Duration> {
    let mut number = 1;
    loop {
        let elapsed = clock.elapsed();
        if attempt(number, elapsed) {
            return Ok(clock.elapsed());
        }
        let left = timeout.saturating_sub(clock.elapsed());
        if left.is_zero() {
            return Err(timeout);
        }
        clock.sleep(interval.min(left));
        number += 1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    struct FakeClock {
        now: Cell<Duration>,
    }

    impl Clock for FakeClock {
        fn elapsed(&self) -> Duration {
            self.now.get()
        }
        fn sleep(&self, duration: Duration) {
            self.now.set(self.now.get() + duration);
        }
    }

    fn fake() -> FakeClock {
        FakeClock {
            now: Cell::new(Duration::ZERO),
        }
    }

    #[test]
    fn ready_on_first_attempt_does_not_sleep() {
        let clock = fake();
        let result = wait_until(
            &clock,
            Duration::from_secs(10),
            Duration::from_secs(1),
            |_, _| true,
        );
        assert_eq!(result, Ok(Duration::ZERO));
    }

    #[test]
    fn retries_every_interval_until_ready() {
        let clock = fake();
        let result = wait_until(
            &clock,
            Duration::from_secs(10),
            Duration::from_secs(2),
            |n, _| n == 4,
        );
        assert_eq!(result, Ok(Duration::from_secs(6)));
    }

    #[test]
    fn gives_up_at_the_deadline_after_a_final_attempt() {
        let clock = fake();
        let mut attempts = 0;
        let result = wait_until(
            &clock,
            Duration::from_secs(5),
            Duration::from_secs(2),
            |_, _| {
                attempts += 1;
                false
            },
        );
        assert_eq!(result, Err(Duration::from_secs(5)));
        assert_eq!(attempts, 4, "t=0, 2, 4 and a last one at t=5");
    }

    #[test]
    fn zero_timeout_still_tries_once() {
        let clock = fake();
        let mut attempts = 0;
        let _ = wait_until(&clock, Duration::ZERO, Duration::from_secs(1), |_, _| {
            attempts += 1;
            false
        });
        assert_eq!(attempts, 1);
    }
}
