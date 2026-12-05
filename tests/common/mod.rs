//! Helpers for the integration tests: run the binary and fake servers on localhost.
#![allow(dead_code)] // each test binary uses a different subset of these helpers

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::process::{Command, Output};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread;

pub struct Run {
    pub code: i32,
    pub stderr: String,
}

/// Runs `waitup` with a clean locale so the tests do not depend on the machine.
pub fn waitup(args: &[&str]) -> Run {
    waitup_with_locale(args, None)
}

pub fn waitup_with_locale(args: &[&str], locale: Option<&str>) -> Run {
    let mut command = Command::new(env!("CARGO_BIN_EXE_waitup"));
    command
        .args(args)
        .env_remove("LC_ALL")
        .env_remove("LC_MESSAGES")
        .env_remove("LANG");
    if let Some(locale) = locale {
        command.env("LANG", locale);
    }
    let Output { status, stderr, .. } = command.output().expect("waitup binary runs");
    Run {
        code: status.code().unwrap_or(-1),
        stderr: String::from_utf8_lossy(&stderr).into_owned(),
    }
}

/// A port nobody is listening on.
pub fn free_addr() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    listener.local_addr().expect("addr")
}

/// Accepts TCP connections and ignores them.
pub fn tcp_listener() -> SocketAddr {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    thread::spawn(move || listener.incoming().for_each(drop));
    addr
}

/// Starts listening after `delay_ms`, to prove waitup keeps trying.
pub fn tcp_listener_later(addr: SocketAddr, delay_ms: u64) {
    thread::spawn(move || {
        thread::sleep(std::time::Duration::from_millis(delay_ms));
        if let Ok(listener) = TcpListener::bind(addr) {
            listener.incoming().for_each(drop);
        }
    });
}

/// A tiny HTTP server. `status_for(n)` gives the status line for the n-th request (1-based).
pub fn http_server(status_for: impl Fn(usize) -> &'static str + Send + 'static) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let url = format!("http://{}/health", listener.local_addr().expect("addr"));
    let count = Arc::new(AtomicUsize::new(0));
    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let n = count.fetch_add(1, Ordering::SeqCst) + 1;
            respond(stream, status_for(n));
        }
    });
    url
}

fn respond(mut stream: std::net::TcpStream, status: &str) {
    let mut buffer = [0u8; 1024];
    let _ = stream.read(&mut buffer);
    let reply = format!(
        "HTTP/1.1 {status}\r\nContent-Length: 0\r\nLocation: /elsewhere\r\nConnection: close\r\n\r\n"
    );
    let _ = stream.write_all(reply.as_bytes());
}
