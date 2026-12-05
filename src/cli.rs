//! Command line: localized `--help`, parsing and validation into a `Config`.

use crate::duration;
use crate::i18n::{Help, Lang, Msg, help};
use crate::report::Reporter;
use crate::status::StatusSpec;
use crate::target::{Target, TargetError};
use clap::{Arg, ArgAction, ArgMatches, Command};
use std::ffi::OsString;
use std::process::ExitCode;
use std::time::Duration;

const USAGE_ERROR: u8 = 2;

pub struct Config {
    pub lang: Lang,
    pub quiet: bool,
    pub timeout: Duration,
    pub interval: Duration,
    pub attempt_timeout: Duration,
    pub expect: StatusSpec,
    pub targets: Vec<Target>,
}

/// Parses the arguments. On `--help`, `--version` or a usage error it prints and returns the exit code.
pub fn parse(args: Vec<OsString>, env_locale: Option<&str>) -> Result<Config, ExitCode> {
    let lang = choose_lang(&args, env_locale)?;
    let matches = match build(lang).try_get_matches_from(args) {
        Ok(matches) => matches,
        Err(error) => {
            let _ = error.print();
            return Err(ExitCode::from(if error.use_stderr() {
                USAGE_ERROR
            } else {
                0
            }));
        }
    };
    config_from(lang, &matches).map_err(|error| {
        Reporter::new(lang, false).error(&error.message());
        ExitCode::from(USAGE_ERROR)
    })
}

fn choose_lang(args: &[OsString], env_locale: Option<&str>) -> Result<Lang, ExitCode> {
    match requested_lang(args) {
        Some(input) => Lang::from_locale(&input).ok_or_else(|| {
            Reporter::new(Lang::En, false).error(&Msg::InvalidLang { input: &input });
            ExitCode::from(USAGE_ERROR)
        }),
        None => Ok(env_locale.and_then(Lang::from_locale).unwrap_or(Lang::En)),
    }
}

/// `--lang` must be known before clap builds the localized help, so it is read by hand first.
fn requested_lang(args: &[OsString]) -> Option<String> {
    let mut args = args
        .iter()
        .skip(1)
        .map(|arg| arg.to_string_lossy().into_owned());
    while let Some(arg) = args.next() {
        if let Some(value) = arg.strip_prefix("--lang=") {
            return Some(value.to_string());
        }
        if arg == "--lang" {
            return args.next();
        }
    }
    None
}

fn build(lang: Lang) -> Command {
    let text = |key| help(lang, key);
    let targets = |name: &'static str, key| {
        Arg::new("targets")
            .value_name(name)
            .num_args(1..)
            .required(true)
            .help(text(key))
    };
    Command::new("waitup")
        .version(env!("CARGO_PKG_VERSION"))
        .about(text(Help::About))
        .after_help(text(Help::ExitCodes))
        .subcommand_required(true)
        .arg_required_else_help(true)
        .args(common_args(lang))
        .subcommand(
            Command::new("tcp")
                .about(text(Help::TcpAbout))
                .arg(targets("HOST:PORT", Help::TcpTargets)),
        )
        .subcommand(
            Command::new("http")
                .about(text(Help::HttpAbout))
                .arg(targets("URL", Help::HttpTargets)),
        )
}

fn common_args(lang: Lang) -> Vec<Arg> {
    let text = |key| help(lang, key);
    let value = |name: &'static str, long: &'static str, default: &'static str, key| {
        Arg::new(name)
            .long(long)
            .value_name("VALUE")
            .default_value(default)
            .global(true)
            .help(text(key))
    };
    vec![
        Arg::new("lang")
            .long("lang")
            .value_name("LANG")
            .global(true)
            .help(text(Help::Lang)),
        Arg::new("quiet")
            .long("quiet")
            .short('q')
            .action(ArgAction::SetTrue)
            .global(true)
            .help(text(Help::Quiet)),
        value("timeout", "timeout", "30s", Help::Timeout).short('t'),
        value("interval", "interval", "1s", Help::Interval).short('i'),
        value(
            "attempt-timeout",
            "attempt-timeout",
            "5s",
            Help::AttemptTimeout,
        ),
        value("expect", "expect-status", "200-399", Help::Expect).short('e'),
    ]
}

/// A usage error that owns the offending text, so it can outlive the parsed arguments.
enum CliError {
    NoSubcommand,
    Target { input: String, reason: TargetError },
    Status(String),
    Duration { option: &'static str, input: String },
}

impl CliError {
    fn message(&self) -> Msg<'_> {
        match self {
            Self::NoSubcommand => Msg::InvalidTarget {
                input: "",
                reason: TargetError::ExpectedHostPort,
            },
            Self::Target { input, reason } => Msg::InvalidTarget {
                input,
                reason: *reason,
            },
            Self::Status(input) => Msg::InvalidStatus { input },
            Self::Duration { option, input } => Msg::InvalidDuration { option, input },
        }
    }
}

fn config_from(lang: Lang, matches: &ArgMatches) -> Result<Config, CliError> {
    let (kind, sub) = matches.subcommand().ok_or(CliError::NoSubcommand)?;
    let targets = parse_targets(kind, sub)?;
    Ok(Config {
        lang,
        quiet: matches.get_flag("quiet"),
        timeout: duration_option(matches, "timeout", "--timeout")?,
        interval: duration_option(matches, "interval", "--interval")?,
        attempt_timeout: duration_option(matches, "attempt-timeout", "--attempt-timeout")?,
        expect: expect_option(matches)?,
        targets,
    })
}

fn parse_targets(kind: &str, sub: &ArgMatches) -> Result<Vec<Target>, CliError> {
    let inputs = sub.get_many::<String>("targets").into_iter().flatten();
    inputs
        .map(|input| {
            let parsed = if kind == "tcp" {
                Target::parse_tcp(input)
            } else {
                Target::parse_http(input)
            };
            parsed.map_err(|reason| CliError::Target {
                input: input.clone(),
                reason,
            })
        })
        .collect()
}

fn text_option<'a>(matches: &'a ArgMatches, name: &str) -> &'a str {
    matches
        .get_one::<String>(name)
        .map(String::as_str)
        .unwrap_or_default()
}

fn duration_option(
    matches: &ArgMatches,
    name: &str,
    option: &'static str,
) -> Result<Duration, CliError> {
    let input = text_option(matches, name);
    duration::parse(input).ok_or_else(|| CliError::Duration {
        option,
        input: input.to_string(),
    })
}

fn expect_option(matches: &ArgMatches) -> Result<StatusSpec, CliError> {
    let input = text_option(matches, "expect");
    StatusSpec::parse(input).map_err(|_| CliError::Status(input.to_string()))
}
