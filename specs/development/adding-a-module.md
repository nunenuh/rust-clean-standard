<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# Adding or growing a module

Follows ADR-0003 (shape), 0004 (rules), 0009 (file or folder), 0011 (other modules), 0013 (HTTP), 0014 (errors), 0015 (values).

## A new module
1. Copy the closest example: `pricing` (no tables), `tags` (CRUD), `counters` (read-modify-write), `notes` (grown).
2. `src/modules/<name>/mod.rs` with a `//!` comment saying what the context owns; `pub mod <name>;` in `src/modules/mod.rs`.
3. Start with one file per layer you need: `domain.rs` first (values, rejection with codes, error), then `services.rs`, `usecase.rs`, `repositories.rs` if it has tables, `sources.rs` if it needs something outside, `apiv1.rs` last.
4. Write each test before its code: `tests/<file>.rs` for `domain`/`services`, `tests/<name>_api.rs` for the HTTP behaviour.
5. Wire it in `router.rs`: build it in `modules()`, add it to `Modules`, merge its routes in `api()` (inside the auth layer).

## Tables
1. Dated migration in `src/dbase/migration/`, listed in `Migrator::migrations`; `CHECK` for closed enums.
2. Entities in `src/dbase/entity/<name>/<table>.rs`, listed in that folder's `mod.rs` and `entity/mod.rs`.
3. Only `modules/<name>/repositories` uses them.

## Needing another module
1. Declare a port trait in your `sources` in plain data (ADR-0011).
2. Add a plain-data method to the other module's use case.
3. Add an adapter struct in `router.rs` and pass it in `modules()`.
4. Add a failing fake in `tests/common/mod.rs` and test the 500 path.

## Growing
When a layer file holds more than one thing of a kind or passes ~300 lines, turn it into a folder of the same name (`directory-layout.md` §5c). `mod.rs` and wiring do not change.

## Before the commit
`make check` and `make deny`. If `tests/boundaries.rs` fails, fix the code, never the test; changing a rule needs an ADR.
