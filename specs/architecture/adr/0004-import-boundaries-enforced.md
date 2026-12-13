<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0004: Imports only point down, enforced by a test

- **Status:** Accepted (2026-12-13)

## Context
Rust's visibility keeps private items private, but inside one crate it cannot stop an upward `use crate::...`. Boundaries written only in docs erode.

## Decision
1. Rules: `modules` → `shared` → `platform`, `dbase` beside them; wiring (`main.rs`, `lib.rs`, `router.rs`) may use anything. A module never imports another module. Inside a module, `apiv1`/`consumer` → `usecase` → `services` → `repositories`/`sources`; every layer may use `domain`, and `domain` uses only itself and `shared` (no axum, no SeaORM; ADR-0009). A layer may be a file or a folder of the same name; both rank the same. Only `dbase/` and a module's `repositories/` use SeaORM or `crate::dbase`.
2. `tests/boundaries.rs` scans every file under `src/`, resolves each `crate::` / `super::` path (grouped imports item by item) and fails on a breach. Comments, `#[cfg(test)]` code and `tests/` folders are skipped. Its own tests prove each rule fires.
3. **No allow-list.** A breach is fixed in the same change.
4. Keep internal imports as plain `use crate::...` / `super::...`; the scanner reads text and cannot follow macros or aliases.

## Consequences
- An upward import fails `cargo test` locally and in CI.
- Moving to a Cargo workspace (domain crate without axum/SeaORM) would make direction a compile error. Do it when a domain crate has real logic, with the Dockerfile and CI change, in a new ADR.
