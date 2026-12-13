# rust-clean-standard

My standard for Rust services: clean architecture and DDD, done the Rust way.

- **`specs/`** is the standard: layout, layers, enforced rules, transactions, ports, HTTP edge, errors, values, testing, and an ADR for every rule (17).
- **`src/`** is a service that follows it, with an example module of every size, axum + SeaORM + Postgres, and a `syn`-based test that fails the build when the code breaks a rule.

Start with `specs/architecture/overview.md`, then `specs/architecture/directory-layout.md`.

## Shape

```
src/
  main.rs · lib.rs · router.rs     wiring: modules, port adapters, auth, middleware
  platform/                        config (per mode) · logging · shutdown
  dbase/                           pool · entity/<module>/ · migration/
  shared/                          clock · ids · error · money · http/
  modules/
    health/     apiv1.rs · sources.rs                          liveness + readiness port
    pricing/    apiv1 · usecase · services · domain  (.rs)     no database
    tags/       … + repositories.rs                            CRUD, 409 on duplicate
    counters/   … + repositories.rs                            read-modify-write under a lock
    notes/      apiv1/ usecase/ services/ repositories/ sources/ domain/   grown
tests/          boundaries · health · <module>_api (real Postgres)
```

## Run it

```sh
make check              # fmt, clippy -D warnings, tests (starts Postgres with docker compose)
make DOCKER=1 check     # same, without a local Rust toolchain
make deny               # advisories + banned crates
docker compose up --build   # migrate, then api on http://127.0.0.1:8080
curl -s localhost:8080/ready
curl -s -XPOST localhost:8080/v1/tags -H 'authorization: Bearer local-dev-token-0001' \
     -H 'content-type: application/json' -d '{"name":"rust"}'
```

## Use it for a new service

1. Copy the repo; rename the package in `Cargo.toml`.
2. Delete the example modules you don't need; copy the closest one for your first context (`specs/development/adding-a-module.md`).
3. Keep `tests/boundaries.rs` and the specs. Change a rule only with an ADR.

## License

Apache License 2.0. See [LICENSE](LICENSE).
