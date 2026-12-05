//! Messages in English, Brazilian Portuguese and Spanish.
//! Every language is an exhaustive `match`, so a missing translation does not compile.

use crate::target::TargetError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    PtBr,
    Es,
}

impl Lang {
    /// Accepts `en`, `pt`, `pt-BR`, `pt_BR.UTF-8`, `es`, `es_ES`, ... (case-insensitive).
    pub fn from_locale(text: &str) -> Option<Self> {
        let code = text
            .split(['.', '@'])
            .next()?
            .to_ascii_lowercase()
            .replace('_', "-");
        match code.split('-').next()? {
            "en" => Some(Self::En),
            "pt" => Some(Self::PtBr),
            "es" => Some(Self::Es),
            _ => None,
        }
    }
}

pub enum Msg<'a> {
    Waiting {
        target: &'a str,
        attempt: u32,
        seconds: f32,
    },
    Ready {
        target: &'a str,
        seconds: f32,
    },
    AllReady {
        seconds: f32,
    },
    TimedOut {
        target: &'a str,
        seconds: f32,
    },
    InvalidTarget {
        input: &'a str,
        reason: TargetError,
    },
    InvalidStatus {
        input: &'a str,
    },
    InvalidDuration {
        option: &'a str,
        input: &'a str,
    },
    InvalidLang {
        input: &'a str,
    },
}

pub fn text(lang: Lang, msg: &Msg) -> String {
    match lang {
        Lang::En => en(msg),
        Lang::PtBr => pt_br(msg),
        Lang::Es => es(msg),
    }
}

fn en(msg: &Msg) -> String {
    match msg {
        Msg::Waiting {
            target,
            attempt,
            seconds,
        } => format!("waiting for {target} (attempt {attempt}, {seconds:.1}s)"),
        Msg::Ready { target, seconds } => format!("{target} is ready after {seconds:.1}s"),
        Msg::AllReady { seconds } => format!("all targets ready after {seconds:.1}s"),
        Msg::TimedOut { target, seconds } => {
            format!("timed out after {seconds:.1}s waiting for {target}")
        }
        Msg::InvalidTarget { input, reason } => {
            format!("invalid target '{input}': {}", target_error_en(*reason))
        }
        Msg::InvalidStatus { input } => {
            format!("invalid status '{input}' (use 200, 2xx, 200-299 or a comma list)")
        }
        Msg::InvalidDuration { option, input } => {
            format!("invalid duration '{input}' for {option} (use 30, 30s, 500ms, 2m)")
        }
        Msg::InvalidLang { input } => format!("unknown language '{input}' (use en, pt-BR or es)"),
    }
}

fn pt_br(msg: &Msg) -> String {
    match msg {
        Msg::Waiting {
            target,
            attempt,
            seconds,
        } => format!("aguardando {target} (tentativa {attempt}, {seconds:.1}s)"),
        Msg::Ready { target, seconds } => format!("{target} respondeu após {seconds:.1}s"),
        Msg::AllReady { seconds } => format!("todos os destinos prontos após {seconds:.1}s"),
        Msg::TimedOut { target, seconds } => {
            format!("tempo esgotado após {seconds:.1}s aguardando {target}")
        }
        Msg::InvalidTarget { input, reason } => {
            format!("destino inválido '{input}': {}", target_error_pt(*reason))
        }
        Msg::InvalidStatus { input } => format!(
            "status inválido '{input}' (use 200, 2xx, 200-299 ou uma lista separada por vírgulas)"
        ),
        Msg::InvalidDuration { option, input } => {
            format!("duração inválida '{input}' em {option} (use 30, 30s, 500ms, 2m)")
        }
        Msg::InvalidLang { input } => {
            format!("idioma desconhecido '{input}' (use en, pt-BR ou es)")
        }
    }
}

fn es(msg: &Msg) -> String {
    match msg {
        Msg::Waiting {
            target,
            attempt,
            seconds,
        } => format!("esperando {target} (intento {attempt}, {seconds:.1}s)"),
        Msg::Ready { target, seconds } => format!("{target} respondió tras {seconds:.1}s"),
        Msg::AllReady { seconds } => format!("todos los destinos listos tras {seconds:.1}s"),
        Msg::TimedOut { target, seconds } => {
            format!("tiempo agotado tras {seconds:.1}s esperando {target}")
        }
        Msg::InvalidTarget { input, reason } => {
            format!("destino no válido '{input}': {}", target_error_es(*reason))
        }
        Msg::InvalidStatus { input } => format!(
            "estado no válido '{input}' (use 200, 2xx, 200-299 o una lista separada por comas)"
        ),
        Msg::InvalidDuration { option, input } => {
            format!("duración no válida '{input}' en {option} (use 30, 30s, 500ms, 2m)")
        }
        Msg::InvalidLang { input } => format!("idioma desconocido '{input}' (use en, pt-BR o es)"),
    }
}

fn target_error_en(reason: TargetError) -> &'static str {
    match reason {
        TargetError::ExpectedHostPort => "expected HOST:PORT",
        TargetError::EmptyHost => "the host is empty",
        TargetError::InvalidPort => "the port must be a number from 0 to 65535",
        TargetError::ExpectedHttpUrl => "expected an http:// or https:// URL",
    }
}

fn target_error_pt(reason: TargetError) -> &'static str {
    match reason {
        TargetError::ExpectedHostPort => "esperado HOST:PORTA",
        TargetError::EmptyHost => "o host está vazio",
        TargetError::InvalidPort => "a porta deve ser um número de 0 a 65535",
        TargetError::ExpectedHttpUrl => "esperada uma URL http:// ou https://",
    }
}

fn target_error_es(reason: TargetError) -> &'static str {
    match reason {
        TargetError::ExpectedHostPort => "se esperaba HOST:PUERTO",
        TargetError::EmptyHost => "el host está vacío",
        TargetError::InvalidPort => "el puerto debe ser un número de 0 a 65535",
        TargetError::ExpectedHttpUrl => "se esperaba una URL http:// o https://",
    }
}

pub enum Help {
    About,
    Lang,
    Quiet,
    Timeout,
    Interval,
    AttemptTimeout,
    Expect,
    TcpAbout,
    TcpTargets,
    HttpAbout,
    HttpTargets,
    ExitCodes,
}

pub fn help(lang: Lang, key: Help) -> &'static str {
    match lang {
        Lang::En => help_en(key),
        Lang::PtBr => help_pt_br(key),
        Lang::Es => help_es(key),
    }
}

fn help_en(key: Help) -> &'static str {
    match key {
        Help::About => {
            "Wait until a TCP port or an HTTP URL is ready, then exit. For Docker Compose, CI and deploy scripts."
        }
        Help::Lang => "Message language: en, pt-BR or es (default: from LC_ALL / LANG)",
        Help::Quiet => "Only print errors",
        Help::Timeout => "Give up after this long (30, 30s, 500ms, 2m)",
        Help::Interval => "Pause between attempts",
        Help::AttemptTimeout => "Timeout of each single attempt",
        Help::Expect => {
            "HTTP status that means ready: 200, 2xx, 200-299 or a comma list (default 200-399)"
        }
        Help::TcpAbout => "Wait until HOST:PORT accepts a TCP connection",
        Help::TcpTargets => "One or more HOST:PORT",
        Help::HttpAbout => {
            "Wait until an HTTP(S) URL answers with an expected status (redirects are not followed)"
        }
        Help::HttpTargets => "One or more http:// or https:// URLs",
        Help::ExitCodes => "Exit codes: 0 ready, 1 timed out, 2 invalid usage",
    }
}

fn help_pt_br(key: Help) -> &'static str {
    match key {
        Help::About => {
            "Espera uma porta TCP ou uma URL HTTP ficar pronta e sai. Para Docker Compose, CI e scripts de deploy."
        }
        Help::Lang => "Idioma das mensagens: en, pt-BR ou es (padrão: LC_ALL / LANG)",
        Help::Quiet => "Imprime só erros",
        Help::Timeout => "Desiste depois deste tempo (30, 30s, 500ms, 2m)",
        Help::Interval => "Pausa entre tentativas",
        Help::AttemptTimeout => "Tempo limite de cada tentativa",
        Help::Expect => {
            "Status HTTP que significa pronto: 200, 2xx, 200-299 ou lista com vírgulas (padrão 200-399)"
        }
        Help::TcpAbout => "Espera HOST:PORTA aceitar uma conexão TCP",
        Help::TcpTargets => "Um ou mais HOST:PORTA",
        Help::HttpAbout => {
            "Espera uma URL HTTP(S) responder com um status esperado (redirecionamentos não são seguidos)"
        }
        Help::HttpTargets => "Uma ou mais URLs http:// ou https://",
        Help::ExitCodes => "Códigos de saída: 0 pronto, 1 tempo esgotado, 2 uso inválido",
    }
}

fn help_es(key: Help) -> &'static str {
    match key {
        Help::About => {
            "Espera a que un puerto TCP o una URL HTTP esté listo y termina. Para Docker Compose, CI y scripts de despliegue."
        }
        Help::Lang => "Idioma de los mensajes: en, pt-BR o es (por defecto: LC_ALL / LANG)",
        Help::Quiet => "Solo muestra errores",
        Help::Timeout => "Se rinde tras este tiempo (30, 30s, 500ms, 2m)",
        Help::Interval => "Pausa entre intentos",
        Help::AttemptTimeout => "Tiempo límite de cada intento",
        Help::Expect => {
            "Estado HTTP que significa listo: 200, 2xx, 200-299 o lista con comas (por defecto 200-399)"
        }
        Help::TcpAbout => "Espera a que HOST:PUERTO acepte una conexión TCP",
        Help::TcpTargets => "Uno o más HOST:PUERTO",
        Help::HttpAbout => {
            "Espera a que una URL HTTP(S) responda con un estado esperado (no sigue redirecciones)"
        }
        Help::HttpTargets => "Una o más URLs http:// o https://",
        Help::ExitCodes => "Códigos de salida: 0 listo, 1 tiempo agotado, 2 uso no válido",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn locale_detection() {
        assert_eq!(Lang::from_locale("pt_BR.UTF-8"), Some(Lang::PtBr));
        assert_eq!(Lang::from_locale("pt-br"), Some(Lang::PtBr));
        assert_eq!(Lang::from_locale("es_ES@euro"), Some(Lang::Es));
        assert_eq!(Lang::from_locale("EN"), Some(Lang::En));
        assert_eq!(Lang::from_locale("C"), None);
        assert_eq!(Lang::from_locale("fr_FR"), None);
    }

    #[test]
    fn messages_differ_per_language_and_carry_the_values() {
        let msg = Msg::TimedOut {
            target: "tcp db:5432",
            seconds: 3.0,
        };
        let all = [
            text(Lang::En, &msg),
            text(Lang::PtBr, &msg),
            text(Lang::Es, &msg),
        ];
        assert!(
            all.iter()
                .all(|m| m.contains("tcp db:5432") && m.contains("3.0"))
        );
        assert_ne!(all[0], all[1]);
        assert_ne!(all[1], all[2]);
    }
}
