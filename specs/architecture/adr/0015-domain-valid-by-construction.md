<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0015: Domain values are valid by construction

- **Status:** Accepted (2026-12-13)

## Decision
1. Every value with a rule is a newtype with a **private** field and one way in: `parse(raw) -> Result<Self, <X>Rejection>` (`Title`, `TagName`, `CounterName`), or `new` when anything goes (`NoteId`, `Author`). Read it with `as_str()` / `as_uuid()`.
2. Entities (`Note`, `Tag`) may have public fields **because every field is such a value**: an entity assembled anywhere is still valid.
3. Ids are newtypes (`NoteId`), never a bare `Uuid`/`String` passed between layers.
4. Raw input has its own type (`NewNote`, plain strings) and becomes domain values only through a service.
5. Repositories rebuild values through the same `parse`; a failure is `InfraError` (ADR-0014).
6. Money is `shared::money::Money` (non-negative `Decimal`, decimal string in JSON). Never a float.
