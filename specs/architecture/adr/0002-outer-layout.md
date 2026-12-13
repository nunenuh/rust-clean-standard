<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0002: Outer layout: platform, dbase, shared, modules

- **Status:** Accepted (2026-12-13)

## Decision
```
src/
  main.rs · lib.rs · router.rs   wiring: mode switch, module list, route mounting, app state
  platform/                      config, logging, shutdown (later: otel)
  dbase/                         connection, entity/ (one file per table), migration/
  shared/                        mechanism, no product rules
  modules/<module>/              one bounded context each
```
1. **`platform/`, not `core/`:** `core` is Rust's built-in library; a local `mod core` makes `core::` ambiguous.
2. **`dbase/` and `shared/`**, not `db`/`common`: same names across every service of this standard, whatever the language.
3. **`shared/` holds mechanism only:** response envelope, clock, id and money newtypes, request extractors. Product rules never. A thing lands there when a second module needs it, or when it is pure mechanism every module uses.
4. **App state lives in `router.rs`** (`Modules`), not `platform/`: it holds module use cases and `platform` may not import `modules`.
5. **No folder ahead of its code.** A module, layer or file appears with the change that fills it.
6. **`mod.rs` style**, so each module is one folder.
7. **One package, not a workspace**, until a domain crate with real logic exists (ADR-0004).
