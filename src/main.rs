//! waitup: wait until a TCP port or an HTTP URL is ready, then exit.

mod app;
mod cli;
mod duration;
mod i18n;
mod probe;
mod report;
mod runner;
mod status;
mod target;

use std::process::ExitCode;

fn main() -> ExitCode {
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
        .iter()
        .find_map(|name| std::env::var(name).ok().filter(|v| !v.is_empty()));
    match cli::parse(std::env::args_os().collect(), locale.as_deref()) {
        Ok(config) => app::run(&config),
        Err(code) => code,
    }
}
