<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0014: Errors are typed: rejections with codes, infrastructure with its cause

- **Status:** Accepted (2026-12-13)

## Decision
1. Each module has, in `domain`, two enums named after the module (folder name, so plural, in PascalCase): `NotesRejection`/`NotesError`, `TagsRejection`/`TagsError`, `CountersRejection`/`CountersError`, `PricingRejection`/`PricingError`. Below, `<X>` is that name.
   - `<X>Rejection`: a `Copy` enum of everything that is the caller's fault, each with `code() -> &'static str` (stable, snake_case).
   - `<X>Error`: `Rejected(#[from] <X>Rejection)`, `NotFound` / `Exists` / other outcomes, `Infra(#[from] InfraError)`. A module with no infrastructure has no `Infra` (`pricing`).
2. `shared::error::InfraError` wraps the cause as `#[source] Box<dyn Error + Send + Sync>`. Never `String`: the chain is logged in full (`shared::http::error::into_response`).
3. In `apiv1`, the module implements `shared::http::error::ApiError` (`status`, `code`) with exhaustive `match`es and `IntoResponse` via `into_response`. Handlers return `Result<Response, <X>Error>` and use `?`.
4. Status by kind: rejection 422, malformed input 400 (extractor), not found 404, conflict 409, infrastructure 500 `internal`.
5. A stored row that no longer passes the domain rules becomes `InfraError` in the repository (500), never a panic. Postgres `CHECK` constraints mirror closed enums so bad rows are rare.

## Consequences
- A new variant that is not mapped does not compile.
- Clients get stable codes; logs get the full cause.
