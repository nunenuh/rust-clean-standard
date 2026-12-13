<!-- Updated: 2026-12-13 | Verified-against-code: yes -->
# ADR-0004: Architecture rules are enforced by a test that parses the code

- **Status:** Accepted (2026-12-13)

## Context
Rust's visibility rules cannot stop an upward `use crate::…` inside one crate. Rules only in docs erode. A text scanner is easy to fool (aliases, nested groups, macros, comments).

## Decision
1. `tests/boundaries.rs` parses every production file under `src/` with `syn` and checks every path (imports, nested groups item by item, expressions, types, macro bodies):
   - wiring → anything; `modules` → `shared` → `platform`; `dbase` → `platform`;
   - a module never uses another module; a layer never uses its module root; only `repositories` use `dbase`, only `dbase::entity::<itself>` (ADR-0011);
   - inside a module: `apiv1` → `usecase` → `services` / `repositories` / `sources`; everything → `domain`; `domain` and `services` are pure (ADR-0009); `shared::http` (envelope, extractors, `Principal`) only in `apiv1` and wiring;
   - crates per layer: SeaORM only in `dbase` and `repositories`; axum not in `usecase`, `services`, `domain`, `repositories`, `sources`; no `tokio`/`std::fs|net|process|env|thread` in `domain`/`services`;
   - a module file must be a known layer; a top-level folder must be known.
2. Banned: `use <crate path> as …`, `extern crate`, `#[path]`, `include!`, `#[cfg(test)]` except on `mod tests;`.
3. Unit-test files (the `tests/` folder inside a module, `shared`, `platform` or `src/`) are not scanned, but only when the folder's parent declares `#[cfg(test)] mod tests;`; otherwise `tests` is treated as an unknown layer and fails.
4. Every rule has a self-test in `tests/boundaries.rs` that proves it fires. **No allow-list**: a breach is fixed in the same change.
5. A Cargo workspace (domain crate without axum/SeaORM) would make some of this a compile error; adopt it when a domain crate has enough logic to pay for the build and CI change (new ADR).
