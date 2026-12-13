<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0007: Migrations run by their own mode, never by the api

- **Status:** Accepted (2026-12-13)

## Decision
1. `APP_MODE=migrate` applies pending migrations and exits 0. Deploys run it once before the api tasks start (compose: `migrate` → `api` with `service_completed_successfully`).
2. The api never migrates: many api replicas must not race on schema changes.
3. Migrations are dated (`mYYYYMMDD_NNNNNN_<what>.rs`), forward-only (no `down`) and add-only. A released migration is never edited; fix forward.
4. Integration tests migrate a fresh database per test (`tests/common/mod.rs`), so every migration runs on every `cargo test`.
