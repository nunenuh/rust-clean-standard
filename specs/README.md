<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# rust-clean-standard: the specs

This folder **is** the standard. The code in `src/` is the smallest service that follows it.

Every file here starts with `<!-- Updated: YYYY-MM-DD | Verified-against-code: yes/no -->`.
Older than ~3 months or `no`: re-check against the code before trusting it.

| Read this | When |
|---|---|
| `architecture/overview.md` | First. The whole shape on one page. |
| `architecture/directory-layout.md` | Where every file goes: small vs grown module, naming. |
| `architecture/adr/` | Why each rule exists. One decision per file. |
| `conventions/coding-and-testing.md` | Everyday rules: errors, logs, data, HTTP, deps, tests, commits. |
| `development/adding-a-module.md` | Adding or growing a bounded context. |
| `templates/adr-template.md` | Writing a new ADR. |

## ADR index

- ADR-0001: One binary, a mode per process
- ADR-0002: Outer layout: platform, dbase, shared, modules
- ADR-0003: Module shape: apiv1 → usecase → services → repositories / sources
- ADR-0004: Imports only point down, enforced by a test
- ADR-0005: A store in repositories/ owns the transaction
- ADR-0006: Database access through SeaORM, only in dbase/ and repositories/
- ADR-0007: Migrations run by their own mode, never by the api
- ADR-0008: Unit tests in a tests/ folder inside each module
- ADR-0009: A named domain layer, and a layer is a file until it grows into a folder

Changing a rule = a new ADR that supersedes the old one, plus the code and `tests/boundaries.rs` in the same change.
