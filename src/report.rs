//! What the user sees. Progress goes to stderr; `--quiet` keeps only the errors.

use crate::i18n::{Lang, Msg, text};
use crate::target::Target;
use std::time::Duration;

pub struct Reporter {
    lang: Lang,
    quiet: bool,
}

impl Reporter {
    pub fn new(lang: Lang, quiet: bool) -> Self {
        Self { lang, quiet }
    }

    pub fn waiting(&self, target: &Target, attempt: u32, elapsed: Duration) {
        let target = target.to_string();
        self.progress(&Msg::Waiting {
            target: &target,
            attempt,
            seconds: elapsed.as_secs_f32(),
        });
    }

    pub fn ready(&self, target: &Target, elapsed: Duration) {
        let target = target.to_string();
        self.progress(&Msg::Ready {
            target: &target,
            seconds: elapsed.as_secs_f32(),
        });
    }

    pub fn all_ready(&self, elapsed: Duration) {
        self.progress(&Msg::AllReady {
            seconds: elapsed.as_secs_f32(),
        });
    }

    pub fn timed_out(&self, target: &Target, timeout: Duration) {
        let target = target.to_string();
        self.error(&Msg::TimedOut {
            target: &target,
            seconds: timeout.as_secs_f32(),
        });
    }

    pub fn error(&self, msg: &Msg) {
        eprintln!("waitup: {}", text(self.lang, msg));
    }

    fn progress(&self, msg: &Msg) {
        if !self.quiet {
            eprintln!("waitup: {}", text(self.lang, msg));
        }
    }
}
