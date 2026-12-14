//! Command-line shape. Help strings come from the locale catalogues, so
//! `--help` speaks the same language as the runtime messages. The language
//! is resolved before clap parses (a pre-scan for `--lang`), because clap
//! needs the strings while building the command.

use crate::i18n::{Lang, Messages};
use clap::{Arg, ArgAction, Command};
use std::time::Duration;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Tcp(String),
    Http {
        url: String,
        expect: Option<Vec<u16>>,
        follow_redirects: bool,
    },
}

#[derive(Debug, Clone)]
pub struct Options {
    pub target: Target,
    pub timeout: Duration,
    pub interval: Duration,
    pub quiet: bool,
    pub lang: Lang,
}

impl Options {
    pub fn target_label(&self) -> &str {
        match &self.target {
            Target::Tcp(t) => t,
            Target::Http { url, .. } => url,
        }
    }
}

/// Find `--lang <value>` / `--lang=<value>` anywhere in argv, before clap.
pub fn prescan_lang(args: &[String]) -> Option<Result<Lang, String>> {
    let mut iter = args.iter();
    while let Some(arg) = iter.next() {
        if arg == "--lang" {
            if let Some(value) = iter.next() {
                return Some(Lang::parse(value).ok_or_else(|| value.clone()));
            }
        } else if let Some(value) = arg.strip_prefix("--lang=") {
            return Some(Lang::parse(value).ok_or_else(|| value.to_string()));
        }
    }
    None
}

fn shared_args(msg: &Messages) -> Vec<Arg> {
    vec![
        Arg::new("timeout")
            .short('t')
            .long("timeout")
            .value_name("DURATION")
            .default_value("30s")
            .help(msg.get("timeout").to_string()),
        Arg::new("interval")
            .short('i')
            .long("interval")
            .value_name("DURATION")
            .default_value("500ms")
            .help(msg.get("interval").to_string()),
        Arg::new("quiet")
            .short('q')
            .long("quiet")
            .action(ArgAction::SetTrue)
            .help(msg.get("quiet").to_string()),
    ]
}

pub fn command(msg: &Messages) -> Command {
    let tcp = Command::new("tcp")
        .about(msg.get("tcp_about").to_string())
        .arg(
            Arg::new("target")
                .value_name("HOST:PORT")
                .required(true)
                .help(msg.get("target_tcp").to_string()),
        )
        .args(shared_args(msg));
    let http = Command::new("http")
        .about(msg.get("http_about").to_string())
        .arg(
            Arg::new("url")
                .value_name("URL")
                .required(true)
                .help(msg.get("target_http").to_string()),
        )
        .arg(
            Arg::new("expect-status")
                .long("expect-status")
                .value_name("CODES")
                .help(msg.get("expect_status").to_string()),
        )
        .arg(
            Arg::new("follow-redirects")
                .long("follow-redirects")
                .action(ArgAction::SetTrue)
                .help(msg.get("follow_redirects").to_string()),
        )
        .args(shared_args(msg));
    Command::new("waitup")
        .version(env!("CARGO_PKG_VERSION"))
        .about(msg.get("about").to_string())
        .arg(
            Arg::new("lang")
                .long("lang")
                .value_name("LANG")
                .global(true)
                .help(msg.get("lang").to_string()),
        )
        .arg_required_else_help(true)
        .subcommand_required(true)
        .subcommand(tcp)
        .subcommand(http)
}

pub enum ParseError {
    /// Help, version or a clap usage error, already rendered.
    Clap(clap::Error),
    /// A value waitup itself rejects, in the chosen language.
    Usage(String),
}

/// Parse argv into `Options`, validating durations, status lists and the
/// target shape so typos fail fast instead of burning the timeout.
pub fn parse(args: Vec<String>, lang: Lang) -> Result<Options, ParseError> {
    let msg = Messages::new(lang);
    let matches = command(&msg)
        .try_get_matches_from(args)
        .map_err(ParseError::Clap)?;
    let (name, sub) = matches.subcommand().expect("subcommand required");
    let timeout_raw: &String = sub.get_one("timeout").expect("default");
    let interval_raw: &String = sub.get_one("interval").expect("default");
    let timeout = crate::parse_duration(timeout_raw).ok_or_else(|| {
        ParseError::Usage(msg.fill("invalid_duration", &[("value", timeout_raw)]))
    })?;
    let interval = crate::parse_duration(interval_raw).ok_or_else(|| {
        ParseError::Usage(msg.fill("invalid_duration", &[("value", interval_raw)]))
    })?;
    let target = match name {
        "tcp" => {
            let raw: &String = sub.get_one("target").expect("required");
            if !crate::probe::valid_tcp_target(raw) {
                return Err(ParseError::Usage(
                    msg.fill("invalid_target", &[("target", raw)]),
                ));
            }
            Target::Tcp(raw.clone())
        }
        _ => {
            let url: &String = sub.get_one("url").expect("required");
            if !crate::probe::valid_http_url(url) {
                return Err(ParseError::Usage(
                    msg.fill("invalid_target", &[("target", url)]),
                ));
            }
            let expect = match sub.get_one::<String>("expect-status") {
                Some(raw) => Some(parse_status_list(raw).ok_or_else(|| {
                    ParseError::Usage(msg.fill("invalid_status", &[("value", raw)]))
                })?),
                None => None,
            };
            Target::Http {
                url: url.clone(),
                expect,
                follow_redirects: sub.get_flag("follow-redirects"),
            }
        }
    };
    Ok(Options {
        target,
        timeout,
        interval,
        quiet: sub.get_flag("quiet"),
        lang,
    })
}

pub fn parse_status_list(raw: &str) -> Option<Vec<u16>> {
    let mut codes = Vec::new();
    for part in raw.split(',') {
        let code: u16 = part.trim().parse().ok()?;
        if !(100..=599).contains(&code) {
            return None;
        }
        codes.push(code);
    }
    if codes.is_empty() {
        None
    } else {
        Some(codes)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prescans_lang() {
        let args: Vec<String> = ["waitup", "tcp", "db:5432", "--lang", "pt-BR"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(prescan_lang(&args), Some(Ok(Lang::PtBr)));
        let args: Vec<String> = ["waitup", "--lang=es", "tcp", "db:5432"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(prescan_lang(&args), Some(Ok(Lang::Es)));
    }

    #[test]
    fn parses_status_lists() {
        assert_eq!(parse_status_list("200,204"), Some(vec![200, 204]));
        assert_eq!(parse_status_list("200, ok"), None);
        assert_eq!(parse_status_list("99"), None);
    }
}
