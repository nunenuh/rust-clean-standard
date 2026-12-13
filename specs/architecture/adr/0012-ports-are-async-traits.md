<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0012: Ports are async traits behind `Arc<dyn …>`, with a fake for tests

- **Status:** Accepted (2026-12-13)
- **Examples:** `notes/sources/tag_directory.rs`, `health/sources.rs`; fakes in `tests/common/mod.rs` and `health/tests/apiv1.rs`

## Context
Outside services (other modules, HTTP APIs, queues, the database ping) must be replaceable in tests. Native `async fn` in traits is not object-safe, and generic use cases (`NotesUseCase<T: TagDirectory>`) spread type parameters through wiring and handlers.

## Decision
1. A port is a trait in the module's `sources` (file or folder), marked `#[async_trait]`, bound `Send + Sync + 'static`.
2. Use cases hold ports as `Arc<dyn Port>`; `main.rs`/`router.rs` pass the real adapter, tests pass a fake.
3. Port errors are `shared::error::InfraError` unless the caller must react to a specific failure (then a small enum in the module's `domain`).
4. Sync ports (`Clock`, `Ids`) are plain traits, also behind `Arc<dyn …>`.
5. Where the real adapter lives depends on what it needs. An adapter that needs SeaORM or another module lives in wiring (`router.rs`), because `sources` may use neither: `DbProbe` (Postgres ping for `health::Probe`) and `TagsForNotes` (tags use case for `notes::TagDirectory`, ADR-0011). `sources` holds the port traits, plus adapters to outside services that need neither SeaORM nor another module, e.g. an HTTP client for a third-party API, next to its trait.

## Consequences
- One heap allocation per port call; irrelevant next to the I/O it wraps.
- Stores and repositories are not ports: they are concrete and tested against a real Postgres (ADR-0003).
