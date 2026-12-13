<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0002: Outer layout: platform, dbase, shared, modules

- **Status:** Accepted (2026-12-13)

## Decision
```
src/
  main.rs · lib.rs · router.rs   wiring: modes, module construction, adapters, mounting
  platform/                      config, logging, shutdown
  dbase/                         pool, entity/<module>/<table>.rs, migration/
  shared/                        mechanism: clock, ids, error, money, http/
  modules/<module>/              one bounded context each
```
1. **`platform/`, not `core/`:** `core` is Rust's built-in library.
2. **`shared/` is mechanism, never product rules:** injected time and ids, `InfraError`, `Money`, and `shared/http` (envelope, extractors, auth, middleware). Product concepts shared by two modules are owned by one and reached through a port (ADR-0011).
3. **`shared/http` is the HTTP edge.** A module's `domain` and `services` may not use it (ADR-0009).
4. **Wiring lives in `router.rs`:** `modules()` builds every use case, adapters connect modules' ports (ADR-0011), `api()` mounts routes. Not in `platform/`, which may not import `modules`.
5. **`dbase`** reads its pool settings from `platform`; entities are foldered by owning module.
6. **No folder ahead of its code**; **`mod.rs` style**; **one package** until a domain crate has real logic (ADR-0004).
