<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# Adding or growing a module

Follows ADR-0003 (shape), 0004 (rules), 0009 (file or folder), 0011 (other modules), 0013 (HTTP), 0014 (errors), 0015 (values).

## A new module
1. Copy the closest example: `pricing` (no tables), `tags` (CRUD), `counters` (read-modify-write), `notes` (grown).
2. Write `src/modules/<name>/mod.rs` and add `pub mod <name>;` to `src/modules/mod.rs`. The module's `mod.rs` holds exactly:
   - a `//!` comment saying what the context owns;
   - one private `mod <layer>;` per layer (`mod apiv1; mod domain; …`);
   - the public surface wiring needs, as `pub use` (`pub use apiv1::routes; pub use usecase::<Name>UseCase;`, plus the store and any port traits);
   - `#[cfg(test)] mod tests;` once it has unit tests. Without it, `tests/boundaries.rs` treats `tests/` as a layer and fails with "`tests` is not a layer".
3. Start small: one file per layer you need (see "Small or grown" below). `domain.rs` first (values, `<Name>Rejection` with codes, `<Name>Error`), then `services.rs`, `usecase.rs`, `repositories.rs` if it has tables, `sources.rs` if it needs something outside, `apiv1.rs` last.
4. Write each test before its code: unit tests in `src/modules/<name>/tests/<file>.rs` (one per source file tested, for `domain`/`services`), HTTP behaviour in the crate-level `tests/<name>_api.rs`.
5. Wire it in `src/router.rs`: build it in `modules()`, add it to `Modules`, merge its routes in `api()` (inside the auth layer).

### `modules()` vs `Edge` in `router.rs`
- `modules(db, clock, ids)` builds every module's use case from the shared ingredients (pool, clock, ids) and wires ports between modules. A new module goes here and into `Modules`.
- `Edge` is what the HTTP edge needs that belongs to no module: the build `version`, `HttpLimits` (body size, timeout), the bearer `ApiTokens`, and the readiness `probe`. Put something in `Edge` only if it is edge-level; never put a module use case there.

## Tables
1. Dated migration in `src/dbase/migration/`, listed in `Migrator::migrations`; `CHECK` for closed enums.
2. Entities in `src/dbase/entity/<name>/<table>.rs`, listed in that folder's `mod.rs` and `entity/mod.rs`.
3. Only `modules/<name>/repositories` uses them.

## Needing another module
1. Declare a port trait in your `sources` in plain data (ADR-0011).
2. Add a plain-data method to the other module's use case.
3. Add an adapter struct in `router.rs` and pass it in `modules()`.
4. Add a failing fake in `tests/common/mod.rs` and test the 500 path.

## Small or grown
- **Small:** each layer is one file (`domain.rs`, `usecase.rs`, …). Example: `tags` has one entity (`Tag`), one table and one store, so every layer is a file.
- **Grown:** a layer is a folder of the same name (`domain/`, `usecase/`, …). Example: `notes` has several things of each kind (entity `Note` plus values plus errors; three repositories plus a store; three use cases), so every layer is a folder.

Grow one layer at a time, when its file holds more than one thing of a kind or passes ~300 lines (`directory-layout.md` §5c). The module's `mod.rs` and `router.rs` do not change (`mod domain;` finds `domain.rs` or `domain/mod.rs` alike). Imports in other layers keep working only if the new folder's `mod.rs` re-exports what they used from the old file: `domain.rs` with `pub struct Tag` becomes `domain/tag.rs` plus `domain/mod.rs` with `mod tag; pub use tag::Tag;`. If you skip the re-export (as `notes` does, with `pub mod note;`), update those imports to the new paths (`domain::note::Note`) in the same change.

## Before the commit
`make check` and `make deny`. If `tests/boundaries.rs` fails, fix the code, never the test; changing a rule needs an ADR.
