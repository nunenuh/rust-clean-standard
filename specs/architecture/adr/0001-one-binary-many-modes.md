<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0001: One binary, a mode per process

- **Status:** Accepted (2026-12-13)

## Context
A service usually needs more than one kind of process: an HTTP api, a migration step, later a worker or a scheduled job. Separate binaries split the wiring and the image.

## Decision
1. One Cargo package builds one binary. `APP_MODE` picks what it runs: `api` (default), `migrate`. New modes (`worker`, `<job>`) are added the same way.
2. `main.rs` only parses the mode and settings, connects, builds the use cases and runs the mode. No rules.
3. Boot fails fast: bad configuration exits with code 2, an unreachable dependency with 1, each with one JSON log line.

## Consequences
- One image, one CI pipeline; the orchestrator sets `APP_MODE` per task.
- Each mode only reads the settings it needs as it grows; keep `Settings` split per mode when they diverge.
