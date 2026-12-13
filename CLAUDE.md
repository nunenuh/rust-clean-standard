# CLAUDE.md

A Rust service template that is also the definition of my clean architecture / DDD standard.

- **Read first:** `specs/README.md`, then `specs/architecture/overview.md` and `specs/architecture/directory-layout.md`.
- **Layout:** `platform/` → `shared/` → `modules/`, with `dbase/` beside them; wiring is `main.rs`, `lib.rs` and `router.rs`.
- **Inside a module:** `apiv1` → `usecase` → `services` (pure) → `repositories` (store owns the transaction) / `sources`, all using `domain` (pure center). Small module = one file per layer (`usecase.rs`, `services.rs`, `repositories.rs`, `domain.rs`); a growing layer becomes a folder of the same name. References: `modules/tags` (small), `modules/notes` (grown).
- **Enforced:** `tests/boundaries.rs` fails on upward imports, on one module importing another, and on SeaORM outside `repositories/`. Fix the import; never weaken the test.
- **Unit tests** live in `<module>/tests/`, never inline (ADR-0008).
- **Checks:** run `make check` (or `make DOCKER=1 check`) before every commit.
- **Changing a rule** takes a new ADR in `specs/architecture/adr/`, plus the code and the boundaries test in the same change.
