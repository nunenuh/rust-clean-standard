<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0009: A named domain layer, and a layer is a file until it grows into a folder

- **Status:** Accepted (2026-12-13)
- **Amends:** ADR-0003 (loose `catalogue.rs` / `error.rs` / `<domain>.rs` become `domain`; `usecase` may be a folder)

## Context
ADR-0003 kept domain types as loose files at the module root, so the domain had no name in the tree. Use cases lived in one `usecase.rs` that grows with every action.

## Decision
1. **Layers of a module:** `apiv1` → `usecase` → `services` → `repositories` / `sources`, and `domain` under all of them.
2. **`domain`** holds entities, value objects (closed allow-lists as enums) and the module error. It is pure: it imports only its own `domain` and `shared`; no other layer, no `platform`, no `dbase`, no axum, no SeaORM. Every layer of the module may use it.
3. **`services`** holds domain rules as pure functions (time and ids passed in). Kept apart from `domain` so types stay data and rules stay testable functions.
4. **File or folder, same name.** A small module has one file per layer: `apiv1.rs`, `usecase.rs`, `services.rs`, `repositories.rs`, `domain.rs`. When a layer outgrows its file it becomes a folder of the same name; the rules do not change.
5. **`usecase/` as a folder** has one file per use case (`create_note.rs`, `get_note.rs`), each adding one method to the module's single use case struct with an `impl` block. The struct is declared in `usecase/mod.rs` and built once at startup, so wiring does not change as use cases are added.
6. `tests/boundaries.rs` enforces 2 and ranks a file and a folder of the same name identically.

## Consequences
- The tree names the domain and lists the module's actions (`usecase/`).
- One use case struct means every action can reach every dependency the struct holds; split into separate structs only when their dependencies really differ (new ADR).
