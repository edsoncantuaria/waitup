//! What to wait for: a TCP endpoint or an HTTP(S) URL.

use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetError {
    ExpectedHostPort,
    EmptyHost,
    InvalidPort,
    ExpectedHttpUrl,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Target {
    Tcp { host: String, port: u16 },
    Http { url: String },
}

impl Target {
    pub fn parse_tcp(input: &str) -> Result<Self, TargetError> {
        let (host, port) = input
            .rsplit_once(':')
            .ok_or(TargetError::ExpectedHostPort)?;
        let host = host.trim_start_matches('[').trim_end_matches(']');
        if host.is_empty() {
            return Err(TargetError::EmptyHost);
        }
        let port = port.parse::<u16>().map_err(|_| TargetError::InvalidPort)?;
        Ok(Self::Tcp {
            host: host.to_string(),
            port,
        })
    }

    pub fn parse_http(input: &str) -> Result<Self, TargetError> {
        if input.starts_with("http://") || input.starts_with("https://") {
            Ok(Self::Http {
                url: input.to_string(),
            })
        } else {
            Err(TargetError::ExpectedHttpUrl)
        }
    }
}

impl fmt::Display for Target {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Tcp { host, port } => write!(f, "tcp {host}:{port}"),
            Self::Http { url } => write!(f, "http {url}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Target;

    #[test]
    fn tcp_forms() {
        assert_eq!(
            Target::parse_tcp("db:5432").unwrap(),
            Target::Tcp {
                host: "db".into(),
                port: 5432
            }
        );
        assert_eq!(
            Target::parse_tcp("[::1]:80").unwrap(),
            Target::Tcp {
                host: "::1".into(),
                port: 80
            }
        );
        for bad in ["db", ":80", "db:abc", "db:70000"] {
            assert!(Target::parse_tcp(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn http_forms() {
        assert!(Target::parse_http("https://example.test/health").is_ok());
        assert!(Target::parse_http("ftp://x").is_err());
        assert!(Target::parse_http("example.test").is_err());
    }

    #[test]
    fn display_names_the_kind() {
        assert_eq!(
            Target::parse_tcp("db:5432").unwrap().to_string(),
            "tcp db:5432"
        );
    }
}
