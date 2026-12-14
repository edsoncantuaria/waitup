# waitup

```
                    _ _
__      ____ _ _   _| |_ _   _ _ __
\ \ /\ / / _` | | | | __| | | | '_ \
 \ V  V / (_| | | | | |_| |_| | |_) |
  \_/\_/ \__,_|_| |_|\__|\__,_| .__/
                              |_|
```

Wait for a TCP port or an HTTP endpoint to become ready, then exit `0`.
Built for Docker Compose, CI scripts and VPS deploys, where "the container
started" is not the same as "the service answers".

![waitup in an amber terminal: a real wait that resolves, then --help](capturas/terminal-1440.png)

## Usage

```sh
# Block until Postgres accepts connections, then start the app.
waitup tcp db:5432 --timeout 30s && ./app

# Block until the health endpoint answers 200.
waitup http http://localhost:8080/health --timeout 60s --interval 1s

# Only 200/204 count as ready; follow redirects first.
waitup http https://example.com/health --expect-status 200,204 --follow-redirects

# Silent: the exit code is the whole answer.
waitup tcp redis:6379 -q || echo "redis never came up"
```

In Docker Compose:

```yaml
services:
  app:
    command: ["sh", "-c", "waitup tcp db:5432 --timeout 60s && ./app"]
```

## Exit codes

| Code | Meaning |
|---|---|
| `0` | Ready (TCP accepts, or HTTP answered an expected status) |
| `2` | Timeout — the target never became ready |
| `1` | Usage error (bad target, bad duration, unknown flag) |

There is deliberately no "run this command afterwards" mode. A wrapper that
runs the command anyway after a timeout hides the failure and the exit code
you check becomes the command's, not the wait's. Chain with `&&` instead:
the gate stays a gate.

## Flags

| Flag | Default | What it does |
|---|---|---|
| `-t, --timeout` | `30s` | Give up after this long (`500ms`, `5s`, `2m`, or bare seconds) |
| `-i, --interval` | `500ms` | Pause between attempts |
| `--expect-status` | any 2xx/3xx | HTTP only: comma-separated statuses that count as ready |
| `--follow-redirects` | off | HTTP only: follow redirects instead of accepting the 3xx |
| `-q, --quiet` | off | Print nothing |
| `--lang` | from `LANG` | `en`, `pt-BR` or `es` |

Status messages go to stderr, so stdout stays clean for scripts.

## Languages

`--help` and every message speak English, Portuguese (pt-BR) and Spanish.
Pick with `--lang` or let `LANG` decide (`LANG=pt_BR.UTF-8 waitup --help`).
Strings live in [`locales/`](locales/) and are embedded at compile time.

![waitup help and timeout message in Portuguese, narrow terminal](capturas/terminal-390.png)

![waitup help in Spanish](capturas/help-es-1440.png)

## Install

Download a binary from the [Releases](https://github.com/edsoncantuaria/waitup/releases)
page (Linux, macOS, Windows), or build from source:

```sh
cargo build --release
./target/release/waitup --help
```

## What it does not do

- It does not run your command for you (see Exit codes).
- A TCP port accepting connections is not proof the application is healthy —
  prefer `waitup http .../health` when the service has a health endpoint.
- No UDP, no template rendering, no config files. One job, done exactly.

## Development

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Tests spin up local listeners only — no external network. The HTTP client is
[`ureq`](https://crates.io/crates/ureq) with rustls; the CLI is
[`clap`](https://crates.io/crates/clap). A man page lives in
[`docs/waitup.1`](docs/waitup.1). Screenshots are rendered from real binary
output by [`scripts/capturas.py`](scripts/capturas.py).

## License

MIT — see [LICENSE](LICENSE).
