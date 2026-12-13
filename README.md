# rust-clean-standard

My standard for Rust services: clean architecture and DDD, done the Rust way. It comes in two parts:

- **`specs/`** is the standard: layout, layers, import rules, transactions, tests, conventions, and an ADR for every rule.
- **`src/`** is the smallest service that follows it: `health` (one file), `tags` (small module: one file per layer) and `notes` (grown module: one folder per layer), axum + SeaORM + Postgres, with a test that fails the build when an import points the wrong way.

Start with `specs/architecture/overview.md`.

## Shape

```
src/
  main.rs · lib.rs · router.rs     wiring
  platform/                        config · logging · shutdown
  dbase/                           connection · entity/ · migration/
  shared/                          envelope · clock (mechanism, no rules)
  modules/
    health/                        smallest: apiv1.rs only
    tags/                          small: apiv1.rs · usecase.rs · services.rs · repositories.rs · domain.rs
    notes/                         apiv1/ → usecase/ → services/ → repositories/
                                   domain/ (pure center) · tests/
tests/                             boundaries · health · notes_api · tags_api (real Postgres)
```

## Run it

```sh
make check              # fmt, clippy -D warnings, tests (starts Postgres with docker compose)
make DOCKER=1 check     # same, without a local Rust toolchain
docker compose up --build   # migrate, then api on http://127.0.0.1:8080
curl -s -XPOST localhost:8080/v1/notes -H 'content-type: application/json' -d '{"title":"hi"}'
```

## Use it for a new service

1. Copy the repo and rename the package in `Cargo.toml`.
2. Replace `modules/tags` / `modules/notes` with your first bounded context (`specs/development/adding-a-module.md`).
3. Keep `tests/boundaries.rs` and the specs. Change a rule only by adding a new ADR.
