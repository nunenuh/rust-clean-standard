<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0007: Migrations run by their own mode, never by the api

- **Status:** Accepted (2026-12-13)

## Decision
1. `APP_MODE=migrate` applies pending migrations and exits 0. Deploys run it once before the api starts (compose: `migrate` → `api` with `service_completed_successfully`). It reads only `DbSettings`.
2. The api never migrates: replicas must not race on schema changes.
3. Migrations are dated (`mYYYYMMDD_NNNNNN_<what>.rs`), forward-only (no `down`) and add-only. **From the first deploy**, a released migration is never edited; fix forward. (Before any deploy, as in this template, they may be edited.)
4. Schema changes that break running code use expand → migrate data → contract across releases.
5. Every test database runs every migration (`tests/common/mod.rs`).
