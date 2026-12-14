//! waitup — wait for a TCP port or an HTTP endpoint to become ready.
//!
//! The exit code is the contract: `0` ready, `2` timeout, `1` usage error.
//! There is deliberately no "run this command afterwards" mode: a wrapper
//! that runs the command anyway after a timeout hides the failure. Chain
//! with `&&` in the shell instead — `waitup tcp db:5432 && ./app`.

pub mod cli;
pub mod i18n;
pub mod probe;

use std::time::{Duration, Instant};

pub const EXIT_READY: i32 = 0;
pub const EXIT_USAGE: i32 = 1;
pub const EXIT_TIMEOUT: i32 = 2;

/// Parse `500ms`, `5s`, `2m`, `1.5s` or a bare number of seconds.
pub fn parse_duration(value: &str) -> Option<Duration> {
    let v = value.trim();
    if v.is_empty() {
        return None;
    }
    let (number, factor_ms) = if let Some(n) = v.strip_suffix("ms") {
        (n, 1.0)
    } else if let Some(n) = v.strip_suffix('s') {
        (n, 1_000.0)
    } else if let Some(n) = v.strip_suffix('m') {
        (n, 60_000.0)
    } else {
        (v, 1_000.0)
    };
    let amount: f64 = number.trim().parse().ok()?;
    if !amount.is_finite() || amount < 0.0 {
        return None;
    }
    Some(Duration::from_millis((amount * factor_ms).round() as u64))
}

/// Human form used in messages: `300ms`, `1.2s`, `2m`.
pub fn format_duration(d: Duration) -> String {
    let ms = d.as_millis();
    if ms < 1_000 {
        format!("{ms}ms")
    } else if ms < 60_000 {
        let secs = ms as f64 / 1_000.0;
        if (secs.fract()).abs() < 0.05 {
            format!("{}s", secs.round() as u64)
        } else {
            format!("{secs:.1}s")
        }
    } else {
        format!("{}m", (ms as f64 / 60_000.0).round() as u64)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum WaitOutcome {
    Ready { elapsed: Duration, attempts: u32 },
    TimedOut { attempts: u32 },
}

/// Probe until ready or the deadline passes. The first attempt happens
/// immediately; `interval` is the pause *between* attempts. An attempt that
/// would start after the deadline never starts, so the total wait stays
/// within `timeout` plus one in-flight attempt.
pub fn wait_until<F: FnMut(Duration) -> probe::Probe>(
    timeout: Duration,
    interval: Duration,
    mut probe_fn: F,
    mut on_attempt_failed: impl FnMut(u32, &str),
) -> WaitOutcome {
    let started = Instant::now();
    let deadline = started + timeout;
    let mut attempts = 0u32;
    loop {
        attempts += 1;
        let remaining = deadline.saturating_duration_since(Instant::now());
        // One attempt may use at most the remaining time (and at least a
        // small slice, so a zero timeout still probes exactly once).
        let attempt_budget = remaining.max(Duration::from_millis(50));
        match probe_fn(attempt_budget) {
            probe::Probe::Ready => {
                return WaitOutcome::Ready {
                    elapsed: started.elapsed(),
                    attempts,
                };
            }
            probe::Probe::NotReady(reason) => on_attempt_failed(attempts, &reason),
        }
        let now = Instant::now();
        if now >= deadline {
            return WaitOutcome::TimedOut { attempts };
        }
        std::thread::sleep(interval.min(deadline - now));
        if Instant::now() >= deadline {
            return WaitOutcome::TimedOut { attempts };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_durations() {
        assert_eq!(parse_duration("500ms"), Some(Duration::from_millis(500)));
        assert_eq!(parse_duration("5s"), Some(Duration::from_secs(5)));
        assert_eq!(parse_duration("2m"), Some(Duration::from_secs(120)));
        assert_eq!(parse_duration("1.5s"), Some(Duration::from_millis(1500)));
        assert_eq!(parse_duration("30"), Some(Duration::from_secs(30)));
        assert_eq!(parse_duration("0"), Some(Duration::ZERO));
        assert_eq!(parse_duration("soon"), None);
        assert_eq!(parse_duration("-5s"), None);
        assert_eq!(parse_duration(""), None);
    }

    #[test]
    fn formats_durations() {
        assert_eq!(format_duration(Duration::from_millis(300)), "300ms");
        assert_eq!(format_duration(Duration::from_millis(1200)), "1.2s");
        assert_eq!(format_duration(Duration::from_secs(30)), "30s");
        assert_eq!(format_duration(Duration::from_secs(120)), "2m");
    }

    #[test]
    fn ready_on_third_attempt() {
        let mut calls = 0;
        let outcome = wait_until(
            Duration::from_secs(5),
            Duration::from_millis(1),
            |_| {
                calls += 1;
                if calls >= 3 {
                    probe::Probe::Ready
                } else {
                    probe::Probe::NotReady("refused".into())
                }
            },
            |_, _| {},
        );
        assert!(matches!(outcome, WaitOutcome::Ready { attempts: 3, .. }));
    }

    #[test]
    fn times_out() {
        let outcome = wait_until(
            Duration::from_millis(60),
            Duration::from_millis(10),
            |_| probe::Probe::NotReady("refused".into()),
            |_, _| {},
        );
        assert!(matches!(outcome, WaitOutcome::TimedOut { .. }));
    }
}
