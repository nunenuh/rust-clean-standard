<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0016: Time and ids are injected

- **Status:** Accepted (2026-12-13)

## Decision
1. `shared::clock::Clock` (`SystemClock`, `FixedClock`) and `shared::ids::Ids` (`RandomIds`, `SequentialIds`). Use cases hold them as `Arc<dyn …>` and pass `now` / ids **as values** into services and stores.
2. `clippy.toml` disallows `chrono::Utc::now` and `uuid::Uuid::new_v4`; only `SystemClock` and `RandomIds` carry `#[allow(clippy::disallowed_methods)]`.
3. Database defaults (`gen_random_uuid()`) are fine for ids nothing reads back (audit rows).

## Consequences
- Integration tests predict ids (`00000000-…-0001`) and timestamps exactly.
