mod common;

use common::{free_addr, tcp_listener, tcp_listener_later, waitup};

#[test]
fn ready_at_once_when_the_port_is_open() {
    let addr = tcp_listener().to_string();
    let run = waitup(&["tcp", &addr, "--timeout", "5s"]);
    assert_eq!(run.code, 0);
    assert!(run.stderr.contains("is ready"), "{}", run.stderr);
}

#[test]
fn keeps_trying_until_the_port_opens() {
    let addr = free_addr();
    tcp_listener_later(addr, 700);
    let run = waitup(&[
        "tcp",
        &addr.to_string(),
        "--timeout",
        "10s",
        "--interval",
        "100ms",
    ]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stderr.contains("attempt"),
        "it should have reported at least one failed attempt"
    );
}

#[test]
fn exits_1_when_it_times_out() {
    let addr = free_addr().to_string();
    let run = waitup(&["tcp", &addr, "--timeout", "600ms", "--interval", "100ms"]);
    assert_eq!(run.code, 1);
    assert!(run.stderr.contains("timed out"), "{}", run.stderr);
}

#[test]
fn quiet_prints_nothing_on_success() {
    let addr = tcp_listener().to_string();
    let run = waitup(&["tcp", &addr, "-q"]);
    assert_eq!(run.code, 0);
    assert_eq!(run.stderr, "");
}

#[test]
fn quiet_still_prints_the_timeout_error() {
    let addr = free_addr().to_string();
    let run = waitup(&[
        "tcp",
        &addr,
        "-q",
        "--timeout",
        "300ms",
        "--interval",
        "100ms",
    ]);
    assert_eq!(run.code, 1);
    assert!(run.stderr.contains("timed out"));
}

#[test]
fn all_targets_must_be_ready() {
    let (open, closed) = (tcp_listener().to_string(), free_addr().to_string());
    let both_open = waitup(&["tcp", &open, &open, "--timeout", "3s"]);
    assert_eq!(both_open.code, 0);
    assert!(both_open.stderr.contains("all targets ready"));
    let one_closed = waitup(&[
        "tcp",
        &open,
        &closed,
        "--timeout",
        "400ms",
        "--interval",
        "100ms",
    ]);
    assert_eq!(one_closed.code, 1);
}
