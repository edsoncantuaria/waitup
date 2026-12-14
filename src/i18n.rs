//! Message catalogues. The strings live in `locales/*.txt` (key=value, one
//! per line) and are embedded at compile time, so the binary stays a single
//! file with no runtime lookup.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    PtBr,
    Es,
}

impl Lang {
    /// Parse `--lang` / `LANG` values: `en`, `pt-BR`, `pt_BR.UTF-8`, `es`, …
    pub fn parse(value: &str) -> Option<Lang> {
        let v = value.trim().to_ascii_lowercase().replace('_', "-");
        let v = v.split('.').next().unwrap_or("");
        match v {
            "en" | "en-us" | "en-gb" | "c" | "posix" => Some(Lang::En),
            "pt" | "pt-br" | "pt-pt" => Some(Lang::PtBr),
            "es" | "es-es" | "es-mx" | "es-ar" => Some(Lang::Es),
            _ => None,
        }
    }

    pub fn from_env() -> Lang {
        for key in ["WAITUP_LANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
            if let Ok(value) = std::env::var(key) {
                if let Some(lang) = Lang::parse(&value) {
                    return lang;
                }
            }
        }
        Lang::En
    }

    fn source(self) -> &'static str {
        match self {
            Lang::En => include_str!("../locales/en.txt"),
            Lang::PtBr => include_str!("../locales/pt-BR.txt"),
            Lang::Es => include_str!("../locales/es.txt"),
        }
    }
}

pub struct Messages {
    map: HashMap<&'static str, &'static str>,
}

impl Messages {
    pub fn new(lang: Lang) -> Messages {
        let mut map = HashMap::new();
        for line in lang.source().lines() {
            if let Some((key, value)) = line.split_once('=') {
                map.insert(key.trim(), value.trim());
            }
        }
        Messages { map }
    }

    pub fn get(&self, key: &str) -> &'static str {
        self.map.get(key).copied().unwrap_or("")
    }

    /// `fill("ready", &[("target", "db:5432"), ("elapsed", "1.2s")])`
    pub fn fill(&self, key: &str, vars: &[(&str, &str)]) -> String {
        let mut out = self.get(key).to_string();
        for (name, value) in vars {
            out = out.replace(&format!("{{{name}}}"), value);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_lang_variants() {
        assert_eq!(Lang::parse("pt_BR.UTF-8"), Some(Lang::PtBr));
        assert_eq!(Lang::parse("es"), Some(Lang::Es));
        assert_eq!(Lang::parse("en-US"), Some(Lang::En));
        assert_eq!(Lang::parse("fr"), None);
    }

    #[test]
    fn every_locale_has_every_key() {
        let en = Messages::new(Lang::En);
        for lang in [Lang::PtBr, Lang::Es] {
            let other = Messages::new(lang);
            for key in en.map.keys() {
                assert!(other.map.contains_key(key), "missing {key}");
            }
        }
    }
}
