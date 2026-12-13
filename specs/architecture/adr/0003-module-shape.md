<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0003: Module shape: layers with one job each

- **Status:** Accepted (2026-12-13)

## Decision
A module has up to six layers. Each is a **file while small and a folder of the same name once it grows** (ADR-0009). Only the layers it needs exist.
```
modules/<module>/
  mod.rs          public surface only (pub use): routes, store, use case, ports
  apiv1           handlers, wire types, ApiError impl; /v1 routes
  usecase         one struct built once at startup; one method per action
  services        domain rules as pure functions (time and ids passed in)
  repositories    the store (owns transactions) + free-fn repositories
  sources         ports: traits for outside services and other modules
  domain          entities, value objects, rejections and errors (pure center)
  tests/          unit tests
```
1. **Use case built once** in wiring, held by the router as axum state (it is `Clone`).
2. **Services are pure** free functions. They use `domain` only.
3. **Errors:** see ADR-0014. **Values:** see ADR-0015.
4. **Traits only for ports** (ADR-0012). Stores and repositories are concrete and tested against a real Postgres, never mocked.
5. **Entities from `dbase` never leave `repositories`**; they become domain types there.
