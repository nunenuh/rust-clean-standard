<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0006: Database access through SeaORM, only in dbase/ and repositories/

- **Status:** Accepted (2026-12-13)

## Decision
1. SeaORM 2 with `sqlx-postgres` and rustls (no OpenSSL).
2. Entities: one file per table in `dbase/entity/`. Migrations with the schema builder. Repositories with the query builder; raw SQL only for what the builder cannot express (triggers, functions, `ON CONFLICT` edge cases), always with bound values.
3. Entities never leave `repositories/`: they are converted to the module's domain types there. An unknown stored enum value is a `DbErr::Custom`, not a panic.
