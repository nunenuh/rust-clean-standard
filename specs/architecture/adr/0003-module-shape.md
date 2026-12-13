<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0003: Module shape: apiv1 → usecase → services → repositories / sources

- **Status:** Accepted (2026-12-13). Amended by ADR-0009 (named `domain` layer; file-or-folder layers; `usecase/` one file per use case).

## Context
Clean architecture and DDD carried into idiomatic Rust: composition, enums and `Result`, not inheritance, exceptions or a trait per class.

## Decision
A small module stays flat (`health/apiv1.rs`). A module that grows takes this shape:
```
modules/<module>/
  mod.rs              public surface only (pub use); everything else private
  apiv1/handler.rs    thin: extract, call the use case, map every error variant to a status
  apiv1/schemas.rs    serde request/response; unknown request fields ignored
  usecase.rs          struct built once at startup, cloned/borrowed by handlers; orchestrates
  services/           domain rules as pure functions; time and ids passed in
  repositories/       store.rs (the only way in, owns transactions) + free-fn repositories
  sources/            outside services only (HTTP APIs, queues, other services), behind a trait
  catalogue.rs        closed allow-lists as enums
  error.rs            one thiserror enum
  <domain>.rs         domain types (e.g. note.rs): plain data, no I/O
  tests/              unit tests (ADR-0008)
```
Rules:
1. **Use case built once** in `main.rs`, held by the router. Not per request.
2. **Services are pure.** Prefer free functions; a struct only when it carries real configuration. A clock is injected (`shared::clock::Clock`) into the use case, which passes `now` down.
3. **Errors are an enum per module.** The handler's `match` covers every variant, so a new variant that is not mapped does not compile. Callers get a generic message in the envelope; detail goes to the log.
4. **Closed catalogues are enums** deserialised by serde: an unknown value fails at parse time.
5. **Traits only for real ports** with a second implementation (a `sources/` client and its fake). Repositories and stores are concrete and tested against a real Postgres.
6. **Domain types are this module's.** Entities in `dbase/entity` never leave `repositories/`; repositories convert rows to domain types.
