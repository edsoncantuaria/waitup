use std::process::ExitCode;
use std::time::Duration;
use waitup::cli::{self, ParseError, Target};
use waitup::i18n::{Lang, Messages};
use waitup::{format_duration, probe, wait_until, WaitOutcome};
use waitup::{EXIT_READY, EXIT_TIMEOUT, EXIT_USAGE};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let lang = match cli::prescan_lang(&args) {
        Some(Ok(lang)) => lang,
        Some(Err(value)) => {
            let msg = Messages::new(Lang::from_env());
            eprintln!("waitup: {}", msg.fill("invalid_lang", &[("value", &value)]));
            return ExitCode::from(EXIT_USAGE as u8);
        }
        None => Lang::from_env(),
    };
    let options = match cli::parse(args, lang) {
        Ok(options) => options,
        Err(ParseError::Usage(message)) => {
            eprintln!("waitup: {message}");
            return ExitCode::from(EXIT_USAGE as u8);
        }
        Err(ParseError::Clap(error)) => {
            // Help/version go to stdout with exit 0; usage errors to stderr
            // with exit 1 (clap's own default is 2, which waitup reserves
            // for timeout).
            let rendered = error.render();
            if error.use_stderr() {
                eprint!("{rendered}");
                return ExitCode::from(EXIT_USAGE as u8);
            }
            print!("{rendered}");
            return ExitCode::from(EXIT_READY as u8);
        }
    };

    let msg = Messages::new(options.lang);
    let label = options.target_label().to_string();
    if !options.quiet {
        eprintln!(
            "waitup: {}",
            msg.fill(
                "waiting",
                &[
                    ("timeout", &format_duration(options.timeout)),
                    ("target", &label),
                ],
            )
        );
    }

    let target = options.target.clone();
    let outcome = wait_until(
        options.timeout,
        options.interval,
        |budget: Duration| {
            // A single attempt never needs more than a few seconds; the
            // budget already caps it at the remaining wait.
            let attempt = budget.min(Duration::from_secs(5));
            match &target {
                Target::Tcp(host_port) => probe::tcp(host_port, attempt),
                Target::Http {
                    url,
                    expect,
                    follow_redirects,
                } => probe::http(url, expect.as_deref(), *follow_redirects, attempt),
            }
        },
        |_attempt, _reason| {},
    );

    match outcome {
        WaitOutcome::Ready { elapsed, .. } => {
            if !options.quiet {
                eprintln!(
                    "waitup: {}",
                    msg.fill(
                        "ready",
                        &[("target", &label), ("elapsed", &format_duration(elapsed)),],
                    )
                );
            }
            ExitCode::from(EXIT_READY as u8)
        }
        WaitOutcome::TimedOut { .. } => {
            if !options.quiet {
                eprintln!(
                    "waitup: {}",
                    msg.fill(
                        "timeout_msg",
                        &[
                            ("timeout", &format_duration(options.timeout)),
                            ("target", &label),
                        ],
                    )
                );
            }
            ExitCode::from(EXIT_TIMEOUT as u8)
        }
    }
}
