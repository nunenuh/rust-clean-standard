<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# Coding and testing conventions

Structure is in the ADRs. These are the everyday rules.

## Data
- Migrations dated, forward-only, add-only (ADR-0007).
- Money is `rust_decimal::Decimal` in Rust, `numeric` in Postgres, a decimal **string** in JSON. Never a float.
- Ids are newtypes or `Uuid`; never pass a bare `String` id between layers when a type can say what it is.
- Store and log ids, not personal content (names, emails, free text) unless the feature needs it.

## Errors and logs
- One `thiserror` enum per module in `domain/error.rs` (or `domain.rs`); services and stores return it; the handler maps every variant.
- Messages to callers are generic (`invalid request`, `not found`, `internal error`); detail goes to the log.
- 4xx → `warn`, 5xx → `error`.
- JSON logs (`tracing`). Context as fields (`note_id = %id`), not inside the message.
- Never log secrets. A struct holding one gets a manual `Debug` that redacts it (see `platform::config::Settings`).
- No `unwrap()`/`expect()` in production paths except at boot in `main.rs` via the `exit` helper, or on invariants the code just established.

## HTTP
- Every response uses `shared::envelope::Envelope` (`success`, `data`, `error`).
- Bad input returns the envelope, not axum's plain-text rejection: take `Result<Extractor, Rejection>` or parse the body yourself.
- Unknown JSON fields are ignored. Unknown enum values are rejected.
- Routes are versioned: `/v1/...` from `apiv1/`. A breaking change is `apiv2/` beside it.

## Rust style
- Edition 2024, toolchain pinned in `rust-toolchain.toml`.
- `cargo fmt`, `cargo clippy --all-targets -- -D warnings`: zero warnings.
- Prefer owned domain types across layers; borrow inside a layer.
- Prefer enums and `match` over booleans and strings.
- Traits only for ports with a second implementation (ADR-0003).

## Dependencies
- A dependency arrives with the change that uses it.
- No OpenSSL: `cargo tree -i openssl-sys` finds nothing.
- `Cargo.lock` is committed; CI builds with `--locked`.

## Tests
- Test-first: write the failing test, see it fail, implement, see it pass.
- Unit tests in `<module>/tests/` (ADR-0008). Services are pure, so they are unit-tested without fakes.
- Stores and repositories are tested against a real Postgres through the router (`tests/<module>_api.rs`), never mocked.
- `tests/common/mod.rs` makes a fresh database per test and drops it; it refuses any non-local host.
- Time comes from `shared::clock::Clock`; tests use `FixedClock`.
- Before a commit: `make check` (fmt, clippy, tests). `make image` when the Dockerfile or dependencies change.

## Commits and branches
- Conventional Commits: `feat(notes): list notes newest first`.
- `main` is protected; work on a branch, merge by PR with CI green.
