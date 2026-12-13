<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0006: Database access through SeaORM, only in dbase/ and repositories/

- **Status:** Accepted (2026-12-13)

## Decision
1. SeaORM 2 with `sqlx-postgres` and rustls (no OpenSSL).
2. The pool is configured from `DbSettings` (size and one timeout: `DB_CONNECT_TIMEOUT_SECS` is used for both the connect timeout and the acquire timeout); statement logging is off (enable with `RUST_LOG` if needed).
3. Entities: `dbase/entity/<owning module>/<table>.rs` (ADR-0011). Migrations with the schema builder; repositories with the query builder; raw SQL only where the builder cannot express it, values always bound.
4. Closed enums are stored as text **with a `CHECK` constraint** listing the values.
5. Entities never leave `repositories`; they are rebuilt into domain values through `parse` (ADR-0015).
