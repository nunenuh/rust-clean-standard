<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0008: Unit tests in a tests/ folder inside each module

- **Status:** Accepted (2026-12-13)

## Context
The Rust Book puts `#[cfg(test)] mod tests {}` at the bottom of each file. This standard keeps production files production-only, like tokio (`tokio/src/runtime/tests/`).

## Decision
1. A module with unit tests declares `#[cfg(test)] mod tests;` in its `mod.rs` (or `lib.rs`) and keeps them in `<module>/tests/`, one file per source file tested, plus `fixtures.rs` for shared test data.
2. No `#[cfg(test)]` code inside production files.
3. The `tests` module is a child of the module: it sees module-private items. If a test truly needs a private fn, make it `pub(in crate::modules::<module>)`, never `pub`.
4. The crate's top-level `tests/` holds integration tests (real server, real Postgres) and `boundaries.rs`.
5. Unit-test files are **not scanned** by `tests/boundaries.rs`: it skips every file under a `tests/` folder whose parent declares `#[cfg(test)] mod tests;` (so test code may use fakes, fixtures and any layer). An undeclared `tests/` folder is scanned and fails as an unknown layer; `#[cfg(test)]` anywhere else fails.
6. The test rig (`tests/common/mod.rs`) gives each integration test its own database and drops it even when the test fails.
