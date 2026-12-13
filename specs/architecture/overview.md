<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# Overview

Clean architecture and DDD, the Rust way: bounded contexts as folders, layers inside each, a pure domain at the center, dependencies that only point inward, and a test that parses the code and fails the build when one points the wrong way. No base classes, no DI container, no trait per struct: traits only for ports.

## The shape

```
 wiring      main.rs · lib.rs · router.rs   builds modules, adapts ports, mounts routes
 ─────────────────────────────────────────────────────────────────────────────
 modules/<m>/                                one bounded context each
     apiv1 ──▶ usecase ──▶ services        (pure rules)
                  │  ├───▶ repositories    (store owns the transaction) ──▶ dbase/entity/<m>
                  │  └───▶ sources         (ports: outside services, other modules)
                  └─────────────────────────────▶ domain   (pure center; every layer uses it)
 ─────────────────────────────────────────────────────────────────────────────
 shared/     clock · ids · error · money · http/ (envelope, extract, auth, stack)
 dbase/      pool · entity/<module>/ · migration/
 platform/   config · logging · shutdown
```

- **Between folders:** `modules` → `shared` → `platform`; `dbase` → `platform`; wiring → anything.
- **Between modules:** never directly. The consumer declares a port in `sources`; `router.rs` adapts the provider's use case to it (ADR-0011). Tables have one owner.
- **Inside a module:** as drawn. `domain` and `services` are pure: no `platform`, no axum/SeaORM/I/O. `shared::http` only in `apiv1`.
- **File or folder:** `usecase.rs` while small, `usecase/` once grown. Same rules (ADR-0009).

## Who does what

| Layer | Does | Never |
|---|---|---|
| `apiv1` | Extract (`shared::http::extract`), call the use case, wrap in the envelope; `impl ApiError` for the module error | Decide anything; touch SeaORM |
| `usecase` | Built once; asks ports, runs rules, calls the store, decides the answer; authorisation rules | Import axum or SeaORM |
| `services` | Pure rule functions; time and ids as arguments | I/O; call stores or ports |
| `repositories` | Store: one method per business read/write, owns transactions, runs RMW rules under a lock; free-fn repositories over `&C: ConnectionTrait` | Hold rules; touch another module's tables |
| `sources` | Port traits (`#[async_trait]`) and outside-service clients | Know another module's types |
| `domain` | Newtype values valid by construction, entities, `<X>Rejection` with codes, `<X>Error` | Import any other layer |

## A request (`POST /v1/notes`, `notes` module)

```
stack: request id → trace → panic guard → timeout → body limit
auth:  Bearer token → Principal { subject }                        (401 otherwise)
apiv1: Json<CreateNoteRequest> (400/413/415/422 in envelope) → NewNote
usecase::create_note
   ├─ note_service::new_note(input, ids.new_uuid(), Author(subject), clock.now())   pure
   ├─ tags: TagDirectory::missing(names)    port → router adapter → tags use case
   └─ NotesStore::create(&note)             one txn: notes + note_tags + note_audit
apiv1: Result<Note, NotesError> → 201 envelope | ApiError → 422 title_empty / unknown_tags / 500 internal
```

## Wiring: `modules()` and `Edge` (`router.rs`)

- `modules(db, clock, ids)` builds each module's use case from the pool, clock and ids, and plugs modules into each other's ports. Every module lives here.
- `Edge` is what the HTTP edge needs that belongs to no module: build `version`, `HttpLimits` (body size, timeout), bearer `ApiTokens`, and the readiness `probe`.
- `api(edge, modules)` mounts the module routes behind auth and the middleware stack.

## Terms

| Term | Meaning |
|---|---|
| `Principal` | The authenticated caller, `Principal { subject }`, put on the request by the bearer-token layer (`shared::http::auth`). Only `apiv1` handlers take it; they pass `subject` inward as plain data (e.g. `Author`). |
| Port | A trait in the consumer's `sources`; wiring supplies the adapter (ADR-0011, ADR-0012). |
| Store | The one struct in `repositories` that owns transactions (ADR-0005). |
| Small / grown | Layers as files (`tags`) / layers as folders (`notes`) (ADR-0009). |

## Examples in `src/modules`, smallest first

| Module | Shape | Shows |
|---|---|---|
| `health` | `apiv1.rs` + `sources.rs` | Liveness vs readiness; a port filled by wiring |
| `pricing` | `apiv1 · usecase · services · domain` (files) | No database; `Money`; closed enum |
| `tags` | `apiv1 · usecase · services · repositories · domain` (files) | CRUD, natural-key idempotency (409), provider side of a port |
| `counters` | same, files | Read-modify-write under a row lock (ADR-0010) |
| `notes` | every layer a folder | Newtypes, keyset paging, `Principal`, consumer side of a port, audit in one txn |
