//! One check of one target. Returns true when the target is ready.

use crate::status::StatusSpec;
use crate::target::Target;
use std::net::{TcpStream, ToSocketAddrs};
use std::time::Duration;

pub struct Probe<'a> {
    pub attempt_timeout: Duration,
    pub expect: &'a StatusSpec,
}

impl Probe<'_> {
    pub fn is_ready(&self, target: &Target) -> bool {
        match target {
            Target::Tcp { host, port } => self.tcp(host, *port),
            Target::Http { url } => self.http(url),
        }
    }

    fn tcp(&self, host: &str, port: u16) -> bool {
        let Ok(addresses) = (host, port).to_socket_addrs() else {
            return false;
        };
        addresses
            .into_iter()
            .any(|address| TcpStream::connect_timeout(&address, self.attempt_timeout).is_ok())
    }

    fn http(&self, url: &str) -> bool {
        let agent = ureq::AgentBuilder::new()
            .timeout(self.attempt_timeout)
            .redirects(0)
            .build();
        match agent.get(url).call() {
            Ok(response) => self.expect.accepts(response.status()),
            Err(ureq::Error::Status(code, _)) => self.expect.accepts(code),
            Err(_) => false,
        }
    }
}
