<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0009: A pure domain at the center; a layer is a file until it grows into a folder

- **Status:** Accepted (2026-12-13)

## Decision
1. **`domain`** holds entities, value objects, rejections and the module error. It uses only itself and `shared` (not `shared::http`); no other layer, no `platform`, no `dbase`, no axum, SeaORM or I/O crates. Every layer may use it.
2. **`services`** holds rules as pure functions. It uses only `domain`, itself and `shared` (not `shared::http`), with the same crate limits as `domain`. It never calls repositories or sources: the use case does, and passes values in.
3. **File or folder, same name.** Small: `apiv1.rs`, `usecase.rs`, `services.rs`, `repositories.rs`, `sources.rs`, `domain.rs`. Grown: folders of those names. A layer grows on its own; `mod.rs`'s `pub use` lines do not change, so wiring does not either.
4. **`usecase/` as a folder** has one file per use case (`create_note.rs`), each adding one method to the module's single use-case struct, declared in `usecase/mod.rs`.
5. `tests/boundaries.rs` enforces 1 to 3 and ranks a file and a folder of the same name identically.

## Consequences
- Examples of every size: `health` (apiv1 + sources), `pricing` (no database), `tags`, `counters`, `notes` (grown).
