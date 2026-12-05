# Changelog

## 0.1.0 - 2026-12-05

- `waitup tcp HOST:PORT...` waits until every port accepts a connection.
- `waitup http URL...` waits until every URL answers with an expected status (redirects are not followed).
- `--timeout`, `--interval`, `--attempt-timeout`, `--expect-status`, `--quiet`.
- Messages and `--help` in English, Brazilian Portuguese and Spanish (`--lang`, `LC_ALL`, `LANG`).
- Exit codes: 0 ready, 1 timed out, 2 invalid usage.
