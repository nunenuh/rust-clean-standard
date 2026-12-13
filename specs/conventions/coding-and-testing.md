<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# Coding and testing conventions

Structure is in the ADRs. These are the everyday rules.

## Data
- Values with rules are newtypes, valid by construction (ADR-0015). Ids are newtypes.
- Money is `shared::money::Money`; a decimal **string** in JSON; `numeric` in Postgres. Never a float.
- Closed enums: Rust enum + Postgres `CHECK`.
- Migrations dated, forward-only, add-only once deployed (ADR-0007).
- Store and log ids, not personal content, unless the feature needs it.

## Errors and logs
- `<X>Rejection` (caller's fault, stable `code()`) and `<X>Error` with `Infra(InfraError)` (ADR-0014). Never `String` errors.
- Callers get `{code, message}` in the envelope; logs get the full cause chain. 4xx at `warn`, 5xx at `error`.
- JSON logs (`tracing`); context as fields. Every request has a span with `request_id`.
- Never log secrets; structs holding one get a redacting `Debug`.
- No `unwrap`/`expect` outside tests (clippy denies it). Boot failures go through `main.rs::exit`.

## HTTP
- Handlers use `shared::http::extract::{Json, Path, Query}` and return `Result<Response, <X>Error>`.
- Every response is the envelope (ADR-0013). Routes under `/v1`. Only `/health` and `/ready` are unauthenticated.
- The caller is `Principal`; pass `subject` inward as plain data. Authorisation rules live in the use case.
- Lists: `limit` with default and cap; stable order with a unique tiebreaker; keyset cursor (`?after=`) for growing lists.
- Unknown JSON fields are ignored; unknown enum values are rejected.

## Rust
- Edition 2024; toolchain pinned; `[lints]` in `Cargo.toml` (ADR-0017).
- Time and ids are injected (ADR-0016); `Utc::now` and `Uuid::new_v4` are disallowed elsewhere.
- Ports are `#[async_trait]` traits behind `Arc<dyn …>` (ADR-0012). No other traits without a second implementation.
- Prefer enums and `match` over booleans and strings.

## Dependencies
- A dependency arrives with the change that uses it. `cargo deny check advisories bans` passes. No OpenSSL.

## Tests
- Test-first: failing test, see it fail, implement, see it pass.
- Unit tests in `<module>/tests/` (ADR-0008): domain values, services, anything pure.
- Integration tests in `tests/<module>_api.rs` through the real router and a real Postgres; assert the status **and the error code** of every refusal path.
- Infrastructure failure paths are tested with a failing fake port or a corrupted row, not left untested.
- `tests/common/mod.rs` gives each test its own database and drops it even on failure; only local hosts (and CI's `postgres`).
- Before a commit: `make check` (fmt, clippy, tests) and `make deny`.

## Commits
- Conventional Commits: `feat(notes): keyset paging`. Work on a branch; merge by PR with CI green.
