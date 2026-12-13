<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0001: One binary, a mode per process, settings per mode

- **Status:** Accepted (2026-12-13)

## Decision
1. One Cargo package builds one binary. `APP_MODE` picks what it runs: `api` (default), `migrate`. New modes (`worker`, a job) are added the same way.
2. `main.rs` only: parse the mode, read **that mode's** settings, connect, build, run, close the pool. No rules.
3. Settings are split per need: `DbSettings` (both modes: `DATABASE_URL`, pool size, connect timeout), `ApiSettings` (api only: `PORT`, request timeout, body limit, `API_TOKENS`). A mode never fails on a setting it does not use. Parsing is pure (`from_lookup`) so tests never touch the environment.
4. Secrets are redacted in `Debug`.
5. Boot fails fast: bad configuration exits 2, an unreachable dependency 1, each with one JSON log line. After the api stops (SIGTERM), the pool is closed before exit.
