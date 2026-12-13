<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# rust-clean-standard: the specs

This folder **is** the standard. `src/` is the smallest service that follows it, with an example module of every size.

Every file starts with `<!-- Updated: YYYY-MM-DD | Verified-against-code: yes/no -->`. Older than ~3 months or `no`: re-check against the code before trusting it.

| Read this | When |
|---|---|
| `architecture/overview.md` | First. The whole shape on one page. |
| `architecture/directory-layout.md` | Where every file goes; small vs grown module; naming. |
| `architecture/adr/` | Why each rule exists. One decision per file. |
| `conventions/coding-and-testing.md` | Everyday rules. |
| `development/adding-a-module.md` | Adding or growing a bounded context. |
| `templates/adr-template.md` | Writing a new ADR. |

## ADR index

| ADR | Decision |
|---|---|
| 0001 | One binary, a mode per process, settings per mode |
| 0002 | Outer layout: platform, dbase, shared, modules |
| 0003 | Module shape: layers with one job each |
| 0004 | Architecture rules are enforced by a test that parses the code |
| 0005 | A store in repositories owns the transaction |
| 0006 | Database access through SeaORM, only in dbase and repositories |
| 0007 | Migrations run by their own mode, never by the api |
| 0008 | Unit tests in a tests/ folder inside each module |
| 0009 | A pure domain at the center; a layer is a file until it grows into a folder |
| 0010 | Read-modify-write runs a pure rule inside the store's transaction |
| 0011 | Modules talk through ports; every table has one owner |
| 0012 | Ports are async traits behind Arc<dyn …>, with a fake for tests |
| 0013 | The HTTP edge: envelope everywhere, auth, middleware stack, paging |
| 0014 | Errors are typed: rejections with codes, infrastructure with its cause |
| 0015 | Domain values are valid by construction |
| 0016 | Time and ids are injected |
| 0017 | Lints, supply chain and CI |

## Changing the standard
Until v1.0.0 the ADRs are edited in place so they stay one consistent set. From v1.0.0, an Accepted ADR is never edited except its Status line; a change is a new ADR that supersedes it. Either way, the code and `tests/boundaries.rs` change in the same commit.
