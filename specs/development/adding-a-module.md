<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# Adding or growing a module

Follows ADR-0002 (where), ADR-0003 (shape), ADR-0004 (imports), ADR-0005 (store).

## A new module
1. `src/modules/<name>/mod.rs` with a `//!` comment saying what the context owns.
2. `pub mod <name>;` in `src/modules/mod.rs`.
3. Start flat (copy `modules/tags`), one file per layer you need: `apiv1.rs`, `usecase.rs`, `services.rs`, `repositories.rs`, `domain.rs` (ADR-0009).
4. Routes: export `routes(usecase) -> Router` from `mod.rs`; add the use case to `router::Modules` and merge it in `router::api`; build it in `main.rs`.
5. Write the first test before the first line of code.

## Growing into the full shape
When a layer outgrows its file, turn it into a folder of the same name. `modules/notes/` is the reference:
1. `apiv1/{mod, handler, schemas}.rs`
2. `usecase/mod.rs` (the struct, built once) + one file per use case: `create_note.rs`, `get_note.rs`, …
3. `services/<x>_service.rs` (pure functions)
4. `repositories/{store, <table>_repository}.rs`
5. `domain/{note, values, error}.rs` (pure: no other layer, no axum, no SeaORM)
6. `tests/{mod, fixtures, <file>}.rs`
7. `sources/<service>.rs` only when it calls an outside service, with a trait and a fake.

`mod.rs` re-exports only what `router.rs` and `main.rs` need.

## Tables
1. Dated migration in `src/dbase/migration/`, listed in `Migrator::migrations`.
2. Entity in `src/dbase/entity/`, listed in `entity/mod.rs`.
3. Only the module's `repositories/` uses it.

## Before the commit
- `make check`. `tests/boundaries.rs` fails on an upward import, a module importing another module, or SeaORM outside `repositories/`. Fix the import, don't work around the test.
- Changing the shape itself needs a new ADR.
