# Contributing

1. `cargo fmt --all`
2. `cargo clippy --all-targets -- -D warnings`
3. `cargo test`

Rules: keep files under 300 lines and functions under 40; no `unwrap`/`expect` outside tests; every user-facing message needs English, Portuguese and Spanish (the compiler enforces it in `src/i18n.rs`); retry and deadline logic stays in `runner.rs` with an injected clock so tests never sleep.
