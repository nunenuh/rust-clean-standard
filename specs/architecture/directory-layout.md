<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# Directory layout

Where every file goes. Rules behind it: ADR-0002, 0003, 0004, 0008, 0009, 0011.

## 1. Repository root

```
<service>/
├── Cargo.toml                 one package: lib "app" + bin "app"; [lints] (ADR-0017)
├── Cargo.lock                 committed; everything --locked
├── rust-toolchain.toml        pinned toolchain
├── clippy.toml                tests may unwrap; Utc::now / Uuid::new_v4 disallowed (ADR-0016)
├── deny.toml                  cargo deny: advisories, openssl banned
├── Makefile                   fmt · lint · test · check · deny · run · migrate · image · up · down
├── Dockerfile                 multi-stage, rustls only, non-root
├── docker-compose.yml         local only: db → migrate → api
├── .env.example               every setting, secrets marked
├── .gitignore · .dockerignore
├── .github/workflows/         lint.yml · test.yml · deny.yml · image.yml
├── README.md · CLAUDE.md
├── specs/                     the standard (§2)
├── src/                       the code (§3–§5)
└── tests/                     integration tests + boundaries (§6)
```

## 2. specs/

```
specs/
├── README.md                  index, ADR table, how the standard changes
├── architecture/
│   ├── overview.md
│   ├── directory-layout.md    this file
│   └── adr/NNNN-<decision>.md
├── conventions/coding-and-testing.md
├── development/adding-a-module.md
└── templates/adr-template.md
```

## 3. src/: top level

```
src/
├── main.rs        WIRING  mode, per-mode settings, connect, run, close pool
├── lib.rs         WIRING  top-level modules; #[cfg(test)] mod tests;
├── router.rs      WIRING  modules() builds use cases; port adapters; api() mounts + auth + stack
├── tests/         unit tests of the wiring
│
├── platform/      config (DbSettings, ApiSettings) · logging · shutdown        + tests/
├── dbase/
│   ├── mod.rs     connect(&DbSettings), connect_url, migrate, ping
│   ├── entity/
│   │   └── <module>/          one folder per OWNING module
│   │       ├── mod.rs
│   │       └── <table>.rs
│   └── migration/ mod.rs + mYYYYMMDD_NNNNNN_<what>.rs
├── shared/
│   ├── clock.rs   Clock, SystemClock, FixedClock
│   ├── ids.rs     Ids, RandomIds, SequentialIds
│   ├── error.rs   InfraError (cause kept)
│   ├── money.rs   Money (non-negative Decimal, string in JSON)
│   ├── http/      envelope · extract · error (ApiError) · auth · stack
│   └── tests/
└── modules/
    └── mod.rs     pub mod <name>; for each
```

## 4. A module: the layers

| Layer | May use (inside the module) | May use (outside) | Never |
|---|---|---|---|
| `apiv1` | usecase, services, repositories, sources, domain | shared (incl. http), platform, axum | SeaORM |
| `usecase` | services, repositories, sources, domain | shared (not http), platform | axum, SeaORM |
| `services` | domain | shared (not http) | other layers, platform, axum, SeaORM, I/O |
| `repositories` | domain | shared (not http), platform, `dbase::entity::<self>`, SeaORM | axum, other modules' tables |
| `sources` | domain | shared (not http), platform | axum, SeaORM, other modules |
| `domain` | domain | shared (not http) | everything else |

No layer imports its own module root (`crate::modules::<m>::X`); `mod.rs` is for wiring only.

## 5. A module: small vs grown

### 5a. Small: one file per layer it needs

```
modules/<name>/
├── mod.rs              //! what it owns; pub use routes, store, use case, ports
├── apiv1.rs            routes + handlers + wire types + impl ApiError
├── usecase.rs          <Name>UseCase
├── services.rs         pure rules
├── repositories.rs     <Name>Store + private repository fns      (only if it has tables)
├── sources.rs          port traits                                (only if it has ports)
├── domain.rs           values, entities, <Module>Rejection, <Module>Error
└── tests/
    ├── mod.rs · fixtures.rs
    └── <file>.rs       one per source file tested
```

Real examples:

```
health/     mod.rs · apiv1.rs · sources.rs · tests/
pricing/    mod.rs · apiv1.rs · usecase.rs · services.rs · domain.rs · tests/
tags/       mod.rs · apiv1.rs · usecase.rs · services.rs · repositories.rs · domain.rs · tests/
counters/   mod.rs · apiv1.rs · usecase.rs · services.rs · repositories.rs · domain.rs · tests/
```

### 5b. Grown: folders (reference: `modules/notes`)

```
modules/notes/
├── mod.rs
├── apiv1/          mod.rs (routes) · handler.rs · schemas.rs · errors.rs (ApiError)
├── usecase/        mod.rs (NotesUseCase) · create_note.rs · get_note.rs · list_notes.rs
├── services/       mod.rs · note_service.rs
├── repositories/   mod.rs · store.rs · note_repository.rs · note_tag_repository.rs · audit_repository.rs
├── sources/        mod.rs · tag_directory.rs (port to tags)
├── domain/         mod.rs · note.rs · values.rs · error.rs
└── tests/          mod.rs · fixtures.rs · note_service.rs · values.rs
```

### 5c. Growing one layer at a time

```
usecase.rs       ──▶ usecase/{mod.rs, <verb>_<noun>.rs, …}
services.rs      ──▶ services/{mod.rs, <topic>_service.rs, …}
repositories.rs  ──▶ repositories/{mod.rs, store.rs, <table>_repository.rs, …}
sources.rs       ──▶ sources/{mod.rs, <port>.rs, …}
domain.rs        ──▶ domain/{mod.rs, <entity>.rs, values.rs, error.rs}
apiv1.rs         ──▶ apiv1/{mod.rs, handler.rs, schemas.rs, errors.rs}
```

Grow when a file holds more than one thing of a kind or passes ~300 lines. Example: `tags` has one entity, one table and one store, so its layers are files; `notes` has an entity plus several values, three repositories plus a store and three use cases, so its layers are folders. The new folder's `mod.rs` must `pub use` what other layers imported from the old file, or those imports change in the same change (`adding-a-module.md`).

## 6. tests/

```
tests/
├── common/mod.rs       TestDb (own database per test, dropped even on failure),
│                       app(), call(), get(), post(), fakes
├── boundaries.rs       syn-based architecture rules + self-tests; does not scan unit-test
│                       folders (<module>/tests/ declared by #[cfg(test)] mod tests;)
├── health.rs           real TCP server, graceful shutdown
└── <module>_api.rs     one per module: real router, real Postgres
```

## 7. Naming

| Thing | Name |
|---|---|
| Module folder | noun of the context: `notes`, `billing` |
| Use case | `<Module>UseCase`; file `<verb>_<noun>.rs` when a folder |
| Store | `<Module>Store` in `store.rs` / `repositories.rs` |
| Repository | `<table>_repository.rs`, free functions |
| Service | `<topic>_service.rs`, free functions |
| Port | trait named for what it answers: `TagDirectory`, `Probe` |
| Rejection / error | `<Module>Rejection` (with `code()`), `<Module>Error`: the module name, plural like the folder (`NotesRejection`, `TagsError`) |
| Entity folder | `dbase/entity/<module>/<table>.rs` |
| Migration | `mYYYYMMDD_NNNNNN_<what>.rs` |
| Error code | snake_case, stable: `title_empty`, `not_found` |
| HTTP | `apiv1` → `/v1/…`; breaking change = `apiv2` |
