<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# Overview

Clean architecture and DDD, the Rust way: bounded contexts as folders, layers inside each,
dependencies that only point down, and a test that fails the build when one points up.
No base classes, no DI container, no trait for every struct.

## The two axes

```
              ┌──────────────────────── src/ ────────────────────────┐
 wiring       │ main.rs · lib.rs · router.rs        (may use anything)│
              ├───────────────────────────────────────────────────────┤
 contexts     │ modules/<name>/   one bounded context per folder      │
              │   apiv1/ ─▶ usecase ─▶ services/ ─▶ repositories/     │
              │                                  └▶ sources/          │
              │   vocabulary: catalogue.rs · error.rs · <domain>.rs   │
              ├──────────────────────────┬────────────────────────────┤
 mechanism    │ shared/  (envelope, clock│ dbase/  (connection,       │
              │ ids, money; no rules)    │ entity/, migration/)       │
              ├──────────────────────────┴────────────────────────────┤
 platform     │ platform/  config · logging · shutdown                │
              └───────────────────────────────────────────────────────┘
```

- **Between folders:** `modules` → `shared` → `platform`; `dbase` beside them, reachable only from a module's `repositories/`.
- **Between modules:** never. What two modules both need moves to `shared/`.
- **Inside a module:** `apiv1` → `usecase` → `services` → `repositories` / `sources`. The vocabulary files (`catalogue.rs`, `error.rs`, domain types such as `note.rs`) are usable from every layer of that module.

## Who does what inside a module

| Layer | Does | Never |
|---|---|---|
| `apiv1/handler.rs` | Extract, call the use case, map every error variant to a status | Decide anything; touch the DB |
| `apiv1/schemas.rs` | serde request/response, `From` into/out of domain types | Hold rules |
| `usecase.rs` | Built once at startup. Orchestrates: rules, store, answer | Import axum or SeaORM |
| `services/` | Domain rules as pure functions (time, ids passed in) | I/O of any kind |
| `repositories/store.rs` | The module's only way into Postgres; owns transactions | Hold rules |
| `repositories/*_repository.rs` | Free fns over `&C: ConnectionTrait`; SQL only, values bound | Open transactions |
| `sources/` | The only code that calls an outside service; a trait so tests can fake it | Be created before it is needed |
| `catalogue.rs` | Closed allow-lists as enums | Accept unknown values |
| `error.rs` | One `thiserror` enum for the module | Leak detail to callers |

## Request flow (example: `POST /v1/notes`)

```
handler ─parse─▶ NewNote ─▶ NotesUseCase::create
                              ├─ note_service::new_note(input, id, clock.now())   rules
                              └─ NotesStore::create(&note)                        one txn:
                                    ├─ note_repository::insert(&txn, …)
                                    └─ audit_repository::insert(&txn, …)
handler ◀─ Result<Note, NotesError> ─ map to 201 / 400 / 404 / 500 in the Envelope
```

## Modes

`APP_MODE=api` (default) serves HTTP. `APP_MODE=migrate` applies migrations and exits (ADR-0001, ADR-0007).
