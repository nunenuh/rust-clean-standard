<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0017: Lints, supply chain and CI

- **Status:** Accepted (2026-12-13)

## Decision
1. `Cargo.toml [lints]`: `unsafe_code = "forbid"`; clippy `unwrap_used`, `expect_used`, `dbg_macro`, `todo`, `disallowed_methods` = deny. Tests may unwrap (`clippy.toml` `allow-*-in-tests`; integration files `#![allow]` it at the top).
2. `cargo clippy --all-targets -- -D warnings` and `cargo fmt --check` gate every PR.
3. `deny.toml`: `cargo deny check advisories bans`: known vulnerabilities, yanked crates, and `openssl`/`openssl-sys` banned (rustls only).
4. CI jobs: lint · test (Postgres service) · deny · image build. `Cargo.lock` committed; everything `--locked`.
5. Toolchain pinned in `rust-toolchain.toml`; CI uses the same image tag.
