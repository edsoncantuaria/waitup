//! One probe attempt: a TCP connect, or one HTTP(S) GET.

use std::io;
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

/// Outcome of a single attempt. `NotReady` carries a short reason for the
/// verbose log; it is never fatal by itself — the wait loop decides.
#[derive(Debug)]
pub enum Probe {
    Ready,
    NotReady(String),
}

pub fn tcp(target: &str, attempt_timeout: Duration) -> Probe {
    let addrs: Vec<_> = match target.to_socket_addrs() {
        Ok(iter) => iter.collect(),
        Err(e) => return Probe::NotReady(e.to_string()),
    };
    if addrs.is_empty() {
        return Probe::NotReady("no address resolved".to_string());
    }
    let mut last: Option<io::Error> = None;
    for addr in addrs {
        match TcpStream::connect_timeout(&addr, attempt_timeout) {
            Ok(_stream) => return Probe::Ready,
            Err(e) => last = Some(e),
        }
    }
    Probe::NotReady(
        last.map(|e| e.to_string())
            .unwrap_or_else(|| "connect failed".to_string()),
    )
}

pub fn http(
    url: &str,
    expect: Option<&[u16]>,
    follow_redirects: bool,
    attempt_timeout: Duration,
) -> Probe {
    let config = ureq::Agent::config_builder()
        .timeout_global(Some(attempt_timeout))
        .max_redirects(if follow_redirects { 10 } else { 0 })
        .http_status_as_error(false)
        .user_agent(concat!("waitup/", env!("CARGO_PKG_VERSION")))
        .build();
    let agent: ureq::Agent = config.into();
    match agent.get(url).call() {
        Ok(response) => {
            let status = response.status().as_u16();
            let ready = match expect {
                Some(codes) => codes.contains(&status),
                None => (200..400).contains(&status),
            };
            if ready {
                Probe::Ready
            } else {
                Probe::NotReady(format!("HTTP {status}"))
            }
        }
        Err(e) => Probe::NotReady(e.to_string()),
    }
}

/// Validate a `host:port` target before waiting, so a typo fails fast with
/// exit code 1 instead of burning the whole timeout.
pub fn valid_tcp_target(target: &str) -> bool {
    match target.rsplit_once(':') {
        Some((host, port)) => {
            !host.is_empty() && port.parse::<u16>().map(|p| p > 0).unwrap_or(false)
        }
        None => false,
    }
}

pub fn valid_http_url(url: &str) -> bool {
    let rest = match url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))
    {
        Some(rest) => rest,
        None => return false,
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or("");
    !host.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_targets() {
        assert!(valid_tcp_target("db:5432"));
        assert!(valid_tcp_target("127.0.0.1:8080"));
        assert!(!valid_tcp_target("db"));
        assert!(!valid_tcp_target(":5432"));
        assert!(!valid_tcp_target("db:0"));
        assert!(!valid_tcp_target("db:http"));
        assert!(valid_http_url("http://localhost:8080/health"));
        assert!(valid_http_url("https://example.com"));
        assert!(!valid_http_url("ftp://example.com"));
        assert!(!valid_http_url("http://"));
    }
}
