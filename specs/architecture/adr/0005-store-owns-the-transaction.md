<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0005: A store in repositories/ owns the transaction

- **Status:** Accepted (2026-12-13)

## Context
Opening a transaction needs SeaORM, which only `repositories/` may use (ADR-0004). Passing a transaction through the use case would leak SeaORM upward.

## Decision
1. Each module that touches Postgres has one **store** (`repositories/store.rs`, e.g. `NotesStore`): holds the `DatabaseConnection`, is `Clone`, built once at startup.
2. **One store method per business read or write** (`create(&note)`, `get(id)`). A write over several tables opens, runs and commits one transaction inside that method. It returns domain types or the module error (`DbErr` becomes `InfraError`), never `DbErr`.
3. **Repositories are free functions** over `&C: ConnectionTrait`, so the same code runs on the pool (reads) or inside the store's transaction (writes), without lifetimes on structs.
4. The use case decides *what* happens; the store decides *in what order inside one transaction*.
5. **Read-modify-write** passes a pure rule into the store: ADR-0010.

## Consequences
- A transaction cannot span two stores. If a use case needs that, the writes belong in one store method.
