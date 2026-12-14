# Changelog

## 0.1.0 — 2026-12-14

- `waitup tcp host:port` and `waitup http URL` with `--timeout`, `--interval`,
  `--expect-status`, `--follow-redirects` and `-q`.
- Messages and `--help` in English, Portuguese (pt-BR) and Spanish, via
  `--lang` or `LANG`. Strings live in `locales/*.txt`.
- Stable exit codes: 0 ready, 2 timeout, 1 usage error.
- CI (fmt, clippy, test) and a release workflow that attaches Linux, macOS
  and Windows binaries to a `v*` tag.
