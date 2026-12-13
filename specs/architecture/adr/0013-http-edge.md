<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0013: The HTTP edge: envelope everywhere, auth, middleware stack, paging

- **Status:** Accepted (2026-12-13)
- **Code:** `shared/http/{envelope, extract, error, auth, stack}.rs`, `router.rs::api`

## Decision
1. **Envelope on every response**, including framework ones: `{"success", "data", "error": {"code", "message"}, "meta"?}`. `code` is a stable snake_case string clients may branch on; `message` is the generic status text. Detail goes to the log only.
2. **Extractors:** handlers use `shared::http::extract::{Json, Path, Query}`, never axum's. Their rejections are enveloped (`invalid_json` 400/422, `body_too_large` 413, `unsupported_media_type` 415, `invalid_path`, `invalid_query` 400). JSON needs `Content-Type: application/json`.
3. **Middleware stack** (`stack::harden`), outermost first: set `x-request-id` (UUID if absent) → trace span with method, path, request id → echo `x-request-id` → panic → 500 `internal` → timeout → 408 `timeout` → body limit. Plus enveloped 404 `not_found` and 405 `method_not_allowed`. Limits come from `ApiSettings`.
4. **Auth:** every module route sits behind `require_token` (`route_layer`, so unknown paths stay 404). It turns `Authorization: Bearer <token>` into a `Principal { subject }` extension; 401 `unauthorized` otherwise. Handlers that need the caller take `Principal` and pass `subject` inward as plain data. **Authorisation** (may this subject do X) is a use-case rule. Static `API_TOKENS` are the template's mechanism; JWT/sessions replace `ApiTokens` without touching modules.
5. **Open routes:** `GET /health` (process up, no dependencies) and `GET /ready` (dependencies reachable, 503 `not_ready` otherwise) only.
6. **Paging:** lists take `limit` (default and cap per module, 0 refused) and return a stable order with a unique tiebreaker. Large or growing lists use **keyset** paging: `meta.next_cursor` is opaque; pass it back as `?after=`. (`notes`.)
7. **Idempotency:** a create that clients may retry is made idempotent by a natural key (`tags`: name → 409 `already_exists`) or, when there is none, an `Idempotency-Key` header stored with the result (add when first needed, new ADR).
8. **Versioning:** routes live under `/v1` in `apiv1`; a breaking change is `apiv2` beside it.

## Consequences
- `tests/*_api.rs` assert the code of every refusal path; `src/tests/router.rs` asserts 401/404/405 and the request id.
