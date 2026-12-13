<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0010: Read-modify-write runs a pure rule inside the store's transaction

- **Status:** Accepted (2026-12-13)
- **Example:** `modules/counters` (`repositories.rs` → `CountersStore::update`)

## Context
Rules are pure functions in `services` (ADR-0003). The transaction cannot leave the store (ADR-0005). A use case that does get → rule → save in three calls races: two requests read the same row and one update is lost.

## Decision
1. A store exposes `update(key, now, change)` where `change: impl FnOnce(Entity) -> Result<Entity, ModuleError>`.
2. Inside one transaction the store: creates the row if the operation allows it → reads it **locked** (`SELECT … FOR UPDATE`, SeaORM `lock_exclusive()`) → calls `change` → writes the result → commits.
3. `change` is built by the use case from a pure service function: `|c| Ok(services::increment(c, by, now)?)`. It does no I/O and takes time and ids as values, so it is safe to run under a lock.
4. If `change` returns `Err`, the store returns it without committing: the transaction rolls back.
5. Optimistic locking (a `version` column, `UPDATE … WHERE version = $n`, retry on 0 rows) is the alternative when the rule is slow or the row is hot; choose it per module in a new ADR.

## Consequences
- The rule stays in `services`, testable without a database; the store stays free of rules.
- `tests/counters_api.rs` proves it: 20 concurrent increments give exactly 20.
