# CLAUDE.md

A Rust service template that is also the definition of my clean architecture / DDD standard.

- **Read first:** `specs/README.md`, `specs/architecture/overview.md`, `specs/architecture/directory-layout.md`.
- **Layout:** wiring (`main.rs`, `lib.rs`, `router.rs`) → `modules/` → `shared/` → `platform/`; `dbase/` → `platform/`.
- **Inside a module:** `apiv1` → `usecase` → `services` (pure) / `repositories` (store owns the transaction) / `sources` (ports), all using `domain` (pure). A layer is a file while small, a folder of the same name once grown. Examples: `health`, `pricing`, `tags`, `counters` (small), `notes` (grown).
- **Modules never import each other:** port in the consumer's `sources`, adapter in `router.rs`. `shared::http` (incl. `Principal`) only in `apiv1`; pass plain values inward. Tables live in `dbase/entity/<owner>/`.
- **Errors:** `<Module>Rejection` with `code()`, `<Module>Error` with `Infra(InfraError)`, named after the module, plural like its folder (`NotesRejection`, `TagsError`); `impl ApiError` in `apiv1`. **Values:** newtypes with `parse`. **Time/ids:** injected; `Utc::now`/`Uuid::new_v4` are disallowed.
- **HTTP:** use `shared::http::extract`, return `Result<Response, <X>Error>`, envelope everywhere, routes behind the bearer token except `/health` and `/ready`.
- **Enforced:** `tests/boundaries.rs` parses `src/` with `syn`. Fix the code, never weaken the test.
- **Tests:** unit tests in `<module>/tests/`, integration tests in `tests/<module>_api.rs` against a real Postgres; assert error codes.
- **Before every commit:** `make check` (or `make DOCKER=1 check`) and `make deny`. Changing a rule needs an ADR plus the code and the boundaries test in the same change.
