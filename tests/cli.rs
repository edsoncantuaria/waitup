//! Integration tests: run the real binary against local listeners only.
//! No external network — CI stays hermetic.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::{Command, Output};
use std::thread;
use std::time::Duration;

fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_waitup"))
        .args(args)
        .env("LANG", "en_US.UTF-8")
        .output()
        .expect("run waitup")
}

fn stderr(out: &Output) -> String {
    String::from_utf8_lossy(&out.stderr).to_string()
}

/// Tiny HTTP/1.1 server answering `status` (and a Location for 3xx).
fn http_server(status: u16) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().unwrap();
    thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let mut buf = [0u8; 1024];
            let _ = stream.read(&mut buf);
            let location = if (300..400).contains(&status) {
                "Location: /health\r\n"
            } else {
                ""
            };
            let response = format!(
                "HTTP/1.1 {status} X\r\n{location}Content-Length: 2\r\nConnection: close\r\n\r\nok"
            );
            let _ = stream.write_all(response.as_bytes());
        }
    });
    format!("http://{addr}/health")
}

#[test]
fn tcp_ready_exits_zero() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let target = listener.local_addr().unwrap().to_string();
    let out = run(&["tcp", &target, "--timeout", "2s"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert!(stderr(&out).contains("is ready"));
}

#[test]
fn tcp_timeout_exits_two() {
    // Bind then drop: the port is closed again.
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let target = listener.local_addr().unwrap().to_string();
    drop(listener);
    let out = run(&["tcp", &target, "--timeout", "400ms", "--interval", "50ms"]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));
    assert!(stderr(&out).contains("timeout"));
}

#[test]
fn tcp_waits_for_late_listener() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let target = listener.local_addr().unwrap().to_string();
    drop(listener);
    let late = target.clone();
    thread::spawn(move || {
        thread::sleep(Duration::from_millis(350));
        let _held = TcpListener::bind(&late).expect("rebind");
        thread::sleep(Duration::from_secs(2));
    });
    let out = run(&["tcp", &target, "--timeout", "3s", "--interval", "50ms"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}

#[test]
fn http_ready_and_expect_status() {
    let url = http_server(200);
    let out = run(&["http", &url, "--timeout", "2s"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));

    let url = http_server(503);
    let out = run(&[
        "http",
        &url,
        "--timeout",
        "400ms",
        "--interval",
        "50ms",
        "--expect-status",
        "200",
    ]);
    assert_eq!(out.status.code(), Some(2), "{}", stderr(&out));

    let url = http_server(503);
    let out = run(&["http", &url, "--timeout", "2s", "--expect-status", "503"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}

#[test]
fn http_redirect_counts_as_ready_by_default() {
    let url = http_server(302);
    let out = run(&["http", &url, "--timeout", "2s"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
}

#[test]
fn quiet_prints_nothing() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let target = listener.local_addr().unwrap().to_string();
    let out = run(&["tcp", &target, "-q"]);
    assert_eq!(out.status.code(), Some(0));
    assert!(out.stderr.is_empty() && out.stdout.is_empty());
}

#[test]
fn usage_errors_exit_one() {
    assert_eq!(run(&["tcp", "no-port"]).status.code(), Some(1));
    assert_eq!(
        run(&["tcp", "db:5432", "--timeout", "soon"]).status.code(),
        Some(1)
    );
    assert_eq!(run(&["http", "ftp://x"]).status.code(), Some(1));
    assert_eq!(
        run(&["tcp", "db:5432", "--lang", "fr"]).status.code(),
        Some(1)
    );
}

#[test]
fn help_in_three_languages() {
    for (lang, needle) in [
        ("en", "Wait for a TCP port"),
        ("pt-BR", "Espera uma porta TCP"),
        ("es", "Espera a que un puerto TCP"),
    ] {
        let out = run(&["--lang", lang, "--help"]);
        assert_eq!(out.status.code(), Some(0), "{lang}");
        assert!(
            String::from_utf8_lossy(&out.stdout).contains(needle),
            "{lang}"
        );
        let out = run(&["tcp", "db:5432", "--lang", lang, "--help"]);
        assert_eq!(out.status.code(), Some(0), "{lang}");
        assert!(String::from_utf8_lossy(&out.stdout).contains("HOST:PORT"));
    }
    let out = Command::new(env!("CARGO_BIN_EXE_waitup"))
        .args(["--help"])
        .env("LANG", "pt_BR.UTF-8")
        .output()
        .expect("run waitup");
    assert_eq!(out.status.code(), Some(0));
    assert!(String::from_utf8_lossy(&out.stdout).contains("Espera uma porta TCP"));
}

#[test]
fn timeout_message_in_portuguese() {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let target = listener.local_addr().unwrap().to_string();
    drop(listener);
    let out = run(&[
        "tcp",
        &target,
        "--timeout",
        "300ms",
        "--interval",
        "50ms",
        "--lang",
        "pt-BR",
    ]);
    assert_eq!(out.status.code(), Some(2));
    assert!(stderr(&out).contains("tempo esgotado"), "{}", stderr(&out));
}
