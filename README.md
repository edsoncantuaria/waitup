# waitup

Wait for a TCP port or an HTTP URL to be ready, then exit. One small binary for Docker Compose, CI and deploy scripts, with no shell tricks and no `sleep 10`.

English · [Português](README.pt-BR.md) · [Español](README.es.md)

```console
$ waitup tcp 127.0.0.1:5432 127.0.0.1:6379 --timeout 10s
waitup: waiting for tcp 127.0.0.1:6379 (attempt 1, 0.0s)
waitup: tcp 127.0.0.1:5432 is ready after 0.0s
waitup: waiting for tcp 127.0.0.1:6379 (attempt 2, 1.0s)
waitup: waiting for tcp 127.0.0.1:6379 (attempt 3, 2.0s)
waitup: tcp 127.0.0.1:6379 is ready after 3.0s
waitup: all targets ready after 3.0s
```

## Install

```sh
cargo install --path .
```

Release binaries for Linux, macOS and Windows are built by the release workflow when a `v*` tag is pushed.

## Usage

```text
waitup [OPTIONS] tcp  <HOST:PORT>...
waitup [OPTIONS] http <URL>...
```

| Option | Default | Meaning |
| --- | --- | --- |
| `-t, --timeout` | `30s` | Give up after this long (`30`, `30s`, `500ms`, `2m`) |
| `-i, --interval` | `1s` | Pause between attempts |
| `--attempt-timeout` | `5s` | Limit for one connection or request |
| `-e, --expect-status` | `200-399` | Status that means ready: `200`, `2xx`, `200-299` or a comma list |
| `-q, --quiet` | off | Print errors only |
| `--lang` | from `LC_ALL`/`LANG` | `en`, `pt-BR` or `es` |

All targets must be ready. Redirects are not followed: a `301` is an answer, and `200-399` accepts it.

Exit codes: `0` ready, `1` timed out, `2` invalid usage.

## Docker Compose

```yaml
services:
  app:
    command: sh -c "waitup tcp db:5432 --timeout 60s && exec ./server"
```

## What it validates

- Targets, durations and status expressions are checked before the first attempt; bad input exits `2` with a message in the chosen language.
- A target that is down never hangs: each attempt has its own timeout.
- The deadline is honored, and a zero timeout still tries once.
- Everything is covered by unit tests plus integration tests against real local TCP and HTTP servers.

## How to test

```sh
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

Landing page: [docs/site](docs/site). Design decisions and the reference projects are in [docs/decisions.md](docs/decisions.md).

## License

MIT
