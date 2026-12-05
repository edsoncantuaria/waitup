mod common;

use common::{http_server, waitup};

#[test]
fn ok_when_the_url_answers_200() {
    let url = http_server(|_| "200 OK");
    assert_eq!(waitup(&["http", &url, "--timeout", "5s"]).code, 0);
}

#[test]
fn retries_through_503_until_200() {
    let url = http_server(|n| {
        if n <= 2 {
            "503 Service Unavailable"
        } else {
            "200 OK"
        }
    });
    let run = waitup(&["http", &url, "--timeout", "10s", "--interval", "100ms"]);
    assert_eq!(run.code, 0, "{}", run.stderr);
    assert!(
        run.stderr.contains("attempt 3") || run.stderr.contains("attempt 2"),
        "{}",
        run.stderr
    );
}

#[test]
fn redirects_count_as_ready_and_are_not_followed() {
    let url = http_server(|_| "301 Moved Permanently");
    assert_eq!(waitup(&["http", &url, "--timeout", "3s"]).code, 0);
}

#[test]
fn expect_status_picks_the_ready_code() {
    let url = http_server(|_| "404 Not Found");
    assert_eq!(
        waitup(&["http", &url, "--timeout", "3s", "--expect-status", "404"]).code,
        0
    );
    assert_eq!(
        waitup(&["http", &url, "--timeout", "400ms", "--interval", "100ms"]).code,
        1
    );
}

#[test]
fn expect_status_accepts_a_class() {
    let url = http_server(|_| "204 No Content");
    assert_eq!(waitup(&["http", &url, "-e", "2xx", "-t", "3s"]).code, 0);
}
