# Decisions

## Reference projects

| Reference | What I mirrored | Where | Divergence |
| --- | --- | --- | --- |
| `cargo-dist` / `ripgrep` style CLIs | Thin `main`, logic in a library-like module tree, exit codes as the contract | `src/main.rs`, `src/app.rs` | One crate, no workspace: the tool is too small to split |
| `clap` own examples | Builder API so `--help` can be localized at runtime | `src/cli.rs` | `--lang` is read by hand first because help text must exist before clap parses |
| `wait-for-it` / `dockerize` | TCP and HTTP readiness with timeout | `src/probe.rs` | No shell, no redirect following, all targets must be ready |

## Choices

- **Exit codes**: `0` ready, `1` timed out, `2` invalid usage. Scripts can tell "service never came up" from "bad command".
- **Time is injected**: `runner::wait_until` takes a clock, so retry and deadline logic is tested without sleeping.
- **Redirects are answers**: following a redirect to a login page would report a service as ready or down for the wrong reason. Default accepted range is `200-399`.
- **Per-attempt timeout**: a black-holed host cannot hang past `--attempt-timeout`.
- **Messages are exhaustive matches**: adding a message without all three languages does not compile.
- **Dependencies**: `clap` with minimal features and `ureq` only. No async runtime; the work is sequential polling.
- **Known limit**: the built-in `help` subcommand and `--help`/`--version` option descriptions that clap generates itself stay in English.

## Code size

Largest file: `src/i18n.rs` (299 lines, three flat message tables). No `unsafe`, and no `unwrap` or `expect` outside tests; every function is under 40 lines.
