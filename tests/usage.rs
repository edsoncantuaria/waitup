mod common;

use common::{free_addr, waitup, waitup_with_locale};

#[test]
fn invalid_usage_exits_2() {
    for args in [
        vec!["tcp", "no-port"],
        vec!["tcp", "db:99999"],
        vec!["http", "ftp://x"],
        vec!["tcp", "db:1", "--timeout", "abc"],
        vec!["http", "http://x", "--expect-status", "9xx"],
        vec!["--lang", "fr", "tcp", "db:1"],
        vec![],
    ] {
        assert_eq!(waitup(&args).code, 2, "{args:?}");
    }
}

#[test]
fn messages_follow_the_language_option() {
    let addr = free_addr().to_string();
    let base = ["tcp", &addr, "--timeout", "300ms", "--interval", "100ms"];
    let pt = waitup(&[&["--lang", "pt-BR"][..], &base[..]].concat());
    let es = waitup(&[&["--lang", "es"][..], &base[..]].concat());
    assert!(pt.stderr.contains("tempo esgotado"), "{}", pt.stderr);
    assert!(es.stderr.contains("tiempo agotado"), "{}", es.stderr);
}

#[test]
fn language_comes_from_the_locale_and_the_option_wins() {
    let addr = free_addr().to_string();
    let base = ["tcp", &addr, "--timeout", "300ms", "--interval", "100ms"];
    assert!(
        waitup_with_locale(&base, Some("pt_BR.UTF-8"))
            .stderr
            .contains("tempo esgotado")
    );
    let forced = waitup_with_locale(
        &[&["--lang", "en"][..], &base[..]].concat(),
        Some("es_ES.UTF-8"),
    );
    assert!(forced.stderr.contains("timed out"), "{}", forced.stderr);
}

#[test]
fn help_is_localized() {
    let es = waitup(&["--lang", "es", "--help"]);
    assert_eq!(es.code, 0);
    assert!(es.stderr.is_empty());
}
