<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0011: Modules talk through ports; every table has one owner

- **Status:** Accepted (2026-12-13)
- **Example:** `modules/notes/sources/tag_directory.rs` ← `router.rs::TagsForNotes` → `modules/tags`

## Context
"A module never imports another module" (ADR-0004) is only half a rule without saying how one module gets what another knows. Two shortcuts erode it: importing the other module, and reading the other module's tables.

## Decision
1. **The consumer declares a port** in its own `sources`: a trait stating what it needs, in plain data (`String`, ids, numbers), never the other module's types. Example: `TagDirectory::missing(&[String]) -> Result<Vec<String>, InfraError>`.
2. **The provider offers a use-case method** for it, plain data in and out (`TagsUseCase::missing`).
3. **Wiring adapts.** `router.rs` holds a small adapter struct implementing the port by calling the provider's use case, and maps the provider's error to `InfraError`. Wiring is the only place that sees both modules.
4. **Tables are owned.** Entities live in `dbase/entity/<owning module>/`. A module's repositories may use only `dbase::entity::<itself>`. Notes stores tag *names* in its own `note_tags` table; it never joins `tags`.
5. **No shared kernel of product types.** `shared/` stays mechanism (money, ids, clock, errors, HTTP). If two modules need the same product concept, one owns it and the other asks through a port.
6. Synchronous calls only for now. Events (outbox table + worker mode) when a module must react to another's change without the caller waiting: new ADR.

## Consequences
- `tests/boundaries.rs` enforces 3 (only wiring sees two modules) and 4 (entity folder by module name).
- A module can be moved to its own service later by replacing the adapter with an HTTP client; the port does not change.
