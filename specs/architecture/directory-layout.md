<!-- Updated: 2026-12-13 | Verified-against-code: yes (tags = small shape, notes = grown shape) -->
# Directory layout

The single reference for where every file goes. Rules behind it: ADR-0002 (outer layout),
ADR-0003 (module shape), ADR-0004 (imports), ADR-0005 (store), ADR-0008 (tests),
ADR-0009 (domain layer, file or folder).

## 1. Repository root

```
<service>/
├── Cargo.toml                 one package: lib "app" + bin "app"
├── Cargo.lock                 committed; CI builds with --locked
├── rust-toolchain.toml        pinned toolchain + rustfmt, clippy
├── Makefile                   fmt · lint · test · check · run · migrate · image · up · down
├── Dockerfile                 multi-stage, rustls only, non-root
├── docker-compose.yml         local only: db → migrate → api
├── .env.example               every setting, secrets marked
├── .gitignore · .dockerignore
├── .github/workflows/         lint.yml · test.yml
├── README.md                  what it is, how to run
├── CLAUDE.md                  rules for AI agents, points to specs/
├── specs/                     the standard and this service's decisions (§2)
├── src/                       the code (§3)
└── tests/                     integration tests (§6)
```

## 2. specs/

```
specs/
├── README.md                  index, freshness header rule, ADR list
├── architecture/
│   ├── overview.md            layers, import direction, request flow
│   ├── directory-layout.md    this file
│   └── adr/NNNN-<decision>.md one decision per file, never edited after Accepted
├── conventions/
│   └── coding-and-testing.md  everyday rules
├── development/
│   └── adding-a-module.md     step by step
└── templates/
    └── adr-template.md
```

Every file starts with `<!-- Updated: YYYY-MM-DD | Verified-against-code: yes/no -->`.

## 3. src/: top level

```
src/
├── main.rs        WIRING  mode switch, settings, connect, build use cases, run
├── lib.rs         WIRING  declares the top-level modules; #[cfg(test)] mod tests;
├── router.rs      WIRING  `Modules` (app state: one use case per module), mounting, serve
├── tests/         unit tests of the wiring (router.rs)
│
├── platform/      lowest: config · logging · shutdown (later: otel). No product rules.
│   └── tests/
├── dbase/         Postgres. Only `repositories` may use it.
│   ├── mod.rs     connect(), migrate()
│   ├── entity/    one file per table: <table>.rs
│   └── migration/ mYYYYMMDD_NNNNNN_<what>.rs, listed in mod.rs
├── shared/        mechanism used by several modules: envelope, clock, id / money types.
│   └── tests/     Never product rules.
└── modules/       one bounded context per folder (§4, §5)
    └── mod.rs     `pub mod <name>;` for each
```

Import direction between these (ADR-0004):

```
wiring ──▶ anything
modules ──▶ shared ──▶ platform
modules/<m>/repositories ──▶ dbase
module ──✗──▶ another module
```

## 4. A module: the layers

| Layer | Holds | May use | Never |
|---|---|---|---|
| `apiv1` | handlers + serde schemas, `/v1/...` routes | usecase, services, repositories*, domain, shared | decide anything |
| `usecase` | one struct built once; one method per action | services, repositories, sources, domain, shared | axum, SeaORM |
| `services` | domain rules as pure functions | repositories*, sources*, domain, shared | I/O |
| `repositories` | `store` (owns transactions) + free-fn repositories | domain, shared, dbase, SeaORM | rules |
| `sources` | clients for outside services, behind a trait | domain, shared | exist before they are needed |
| `domain` | entities, value objects, the module error | itself, shared | any other layer, platform, dbase, axum, SeaORM |

\* allowed by direction, but in practice handlers go through the use case and services stay pure.

Direction: `apiv1` → `usecase` → `services` → `repositories` / `sources`, and all of them → `domain`.

**Every layer is a file or a folder with the same name.** Start with the file; turn it into a
folder when it holds more than one thing of a kind or passes ~300 lines. The rules are identical.

## 5. A module: small vs grown

### 5a. Small module: one file per layer (reference: `modules/tags`)

Only the layers it needs. A module with no table has no `repositories.rs`.

```
modules/<name>/
├── mod.rs              //! what this context owns; `pub use` of routes, store, use case
├── apiv1.rs            routes() + handlers + request/response structs
├── usecase.rs          struct <Name>UseCase { store, clock }, its methods
├── services.rs         pure rule functions
├── repositories.rs     struct <Name>Store + private repository functions
├── domain.rs           entities, value enums, <Name>Error
└── tests/
    ├── mod.rs          mod services; mod domain; mod fixtures;
    ├── fixtures.rs     shared test data, fixed time
    ├── services.rs
    └── domain.rs
```

Smallest possible (`health`): `mod.rs · apiv1.rs · tests/`.

### 5b. Grown module: folders (reference: `modules/notes`)

```
modules/notes/
├── mod.rs                      public surface: routes, NotesStore, NotesUseCase
│
├── apiv1/                      ── layer 0: HTTP
│   ├── mod.rs                  routes(usecase) -> Router
│   ├── handler.rs              thin; one `failed()` mapping every NotesError variant
│   └── schemas.rs              CreateNoteRequest, ListParams, NoteResponse (+ From impls)
│
├── usecase/                    ── layer 1: one file per use case
│   ├── mod.rs                  struct NotesUseCase { store, clock } + new()
│   ├── create_note.rs          impl NotesUseCase { create() }
│   ├── get_note.rs             impl NotesUseCase { get() }
│   └── list_notes.rs           impl NotesUseCase { list() }
│
├── services/                   ── layer 2: pure rules
│   ├── mod.rs
│   └── note_service.rs         new_note(), page_size()
│
├── repositories/               ── layer 3: the only database access
│   ├── mod.rs                  pub use store::NotesStore
│   ├── store.rs                NotesStore: one method per business read/write; owns the txn
│   ├── note_repository.rs      free fns over &C: ConnectionTrait; row → Note
│   └── audit_repository.rs
│
├── sources/                    ── layer 3: outside services (only when needed)
│   ├── mod.rs                  trait <Service>Port
│   ├── <service>.rs            real client
│   └── fake.rs                 test double (or under tests/)
│
├── domain/                     ── pure center
│   ├── mod.rs
│   ├── note.rs                 entities: Note, NewNote
│   ├── values.rs               value objects: Visibility (closed enum)
│   └── error.rs                NotesError (thiserror)
│
└── tests/                      ── unit tests, one file per source file tested
    ├── mod.rs
    ├── fixtures.rs
    ├── note_service.rs
    └── values.rs
```

### 5c. Growing step by step

A layer moves from file to folder on its own; the others stay files.

```
usecase.rs          ──▶  usecase/{mod.rs, create_x.rs, get_x.rs, ...}
services.rs         ──▶  services/{mod.rs, <topic>_service.rs, ...}
repositories.rs     ──▶  repositories/{mod.rs, store.rs, <table>_repository.rs, ...}
domain.rs           ──▶  domain/{mod.rs, <entity>.rs, values.rs, error.rs}
apiv1.rs            ──▶  apiv1/{mod.rs, handler.rs, schemas.rs}
```

The module's `pub use` lines in `mod.rs` do not change, so `router.rs` and `main.rs` do not either.

## 6. tests/: integration

```
tests/
├── common/mod.rs           TestDb (fresh migrated database per test, local hosts only) + app(), call(), get(), post()
├── boundaries.rs           import rules + self-tests (ADR-0004, ADR-0009)
├── health.rs               real TCP server, graceful shutdown
├── notes_api.rs            real router + real Postgres, one file per module
└── tags_api.rs
```

## 7. Naming

| Thing | Name |
|---|---|
| Module folder | singular or plural noun of the context: `notes`, `billing` |
| Use case struct | `<Module>UseCase` |
| Use case file | `<verb>_<noun>.rs`: `create_note.rs` |
| Store | `<Module>Store` in `store.rs` |
| Repository | `<table>_repository.rs`, free functions |
| Service | `<topic>_service.rs`, free functions |
| Error | `<Module>Error` in `domain/error.rs` |
| Entity file | `<entity>.rs` in `domain/` |
| Migration | `mYYYYMMDD_NNNNNN_<what>.rs` |
| HTTP version | `apiv1` → `/v1/...`; breaking change = `apiv2` beside it |
