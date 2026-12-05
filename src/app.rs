//! Runs the wait for every target in parallel and turns the result into an exit code.

use crate::cli::Config;
use crate::probe::Probe;
use crate::report::Reporter;
use crate::runner::{Clock, SystemClock, wait_until};
use crate::target::Target;
use std::process::ExitCode;
use std::thread;

const TIMED_OUT: u8 = 1;

pub fn run(config: &Config) -> ExitCode {
    let reporter = Reporter::new(config.lang, config.quiet);
    let clock = SystemClock::start();
    let all_ready = thread::scope(|scope| {
        let handles: Vec<_> = config
            .targets
            .iter()
            .map(|target| scope.spawn(|| wait_for_target(target, config, &reporter, &clock)))
            .collect();
        handles
            .into_iter()
            .all(|handle| handle.join().unwrap_or(false))
    });
    if all_ready {
        if config.targets.len() > 1 {
            reporter.all_ready(clock.elapsed());
        }
        ExitCode::SUCCESS
    } else {
        ExitCode::from(TIMED_OUT)
    }
}

fn wait_for_target(
    target: &Target,
    config: &Config,
    reporter: &Reporter,
    clock: &SystemClock,
) -> bool {
    let probe = Probe {
        attempt_timeout: config.attempt_timeout,
        expect: &config.expect,
    };
    let outcome = wait_until(
        clock,
        config.timeout,
        config.interval,
        |attempt, elapsed| {
            let ready = probe.is_ready(target);
            if !ready {
                reporter.waiting(target, attempt, elapsed);
            }
            ready
        },
    );
    match outcome {
        Ok(elapsed) => {
            reporter.ready(target, elapsed);
            true
        }
        Err(timeout) => {
            reporter.timed_out(target, timeout);
            false
        }
    }
}
