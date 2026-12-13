//! Architecture rules, checked on every production file under `src/` (ADR-0004, ADR-0009,
//! ADR-0011). Files are parsed with `syn`, so comments, strings and formatting cannot hide
//! or fake an import; nested `use` groups are walked item by item; paths are checked
//! wherever they appear (imports, expressions, types, macro bodies).
//!
//! Between top-level folders: wiring (`main`, `lib`, `router`) may use anything;
//! `modules` → `shared` → `platform`, `dbase` → `platform`. A module never imports another
//! module, and reaches `dbase` only from its `repositories`, only `dbase::entity::<itself>`.
//!
//! Inside a module (`modules/<m>/<layer>[.rs|/]`):
//! - layers are a closed set: `apiv1`, `usecase`, `services`, `repositories`, `sources`,
//!   `domain` (and `tests`, the unit-test folder). Any other file name fails.
//! - `apiv1` → `usecase` → `services` / `repositories` / `sources`; every layer → `domain`.
//! - `domain` uses only itself and `shared`. `services` uses only `domain`, itself and
//!   `shared`. Both: no `platform`, no I/O crates.
//! - `shared::http` (envelope, extractors, `Principal`) only in `apiv1` (and wiring).
//! - A layer never imports its module's root (`crate::modules::<m>::X`): go through the layer.
//!
//! Crates per layer: SeaORM only in `dbase` and `repositories`; axum never in `usecase`,
//! `services`, `domain`, `repositories`, `sources`.
//!
//! Banned everywhere in `src/`: renaming a crate-internal path with `as`, `extern crate`,
//! `#[path]`, `include!`, and `#[cfg(test)]` anywhere except on `mod tests;`.
//! Unit-test folders are skipped only when their parent declares `#[cfg(test)] mod tests;`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use proc_macro2::{TokenStream, TokenTree};
use syn::visit::Visit;

// ---------------------------------------------------------------- where a path points

#[derive(Debug, Clone, PartialEq)]
enum Home {
    /// main.rs, lib.rs, router.rs: wiring, may use anything.
    Root,
    Platform,
    Dbase,
    Shared,
    /// modules/mod.rs
    Modules,
    Module {
        name: String,
        part: String,
    },
    /// Something not under src/ that we know (should not happen for internal paths).
    Other(String),
}

const LAYERS: [&str; 6] = [
    "apiv1",
    "usecase",
    "services",
    "repositories",
    "sources",
    "domain",
];

fn home_of(path: &[String]) -> Home {
    match path.first().map(String::as_str) {
        None | Some("router" | "main" | "lib") => Home::Root,
        Some("platform") => Home::Platform,
        Some("dbase") => Home::Dbase,
        Some("shared") => Home::Shared,
        Some("modules") => match path.get(1) {
            None => Home::Modules,
            Some(name) => Home::Module {
                name: name.clone(),
                part: path.get(2).cloned().unwrap_or_default(),
            },
        },
        Some(other) => Home::Other(other.to_string()),
    }
}

/// `modules/notes/apiv1/handler.rs` → [modules, notes, apiv1, handler].
fn module_path(rel: &str) -> Vec<String> {
    let mut parts: Vec<String> = rel
        .trim_end_matches(".rs")
        .split('/')
        .map(String::from)
        .collect();
    if matches!(
        parts.last().map(String::as_str),
        Some("mod" | "main" | "lib")
    ) {
        parts.pop();
    }
    parts
}

fn rank(part: &str) -> Option<u8> {
    match part {
        "apiv1" => Some(0),
        "usecase" => Some(1),
        "services" | "repositories" | "sources" => Some(2),
        _ => None,
    }
}

fn is_pure(part: &str) -> bool {
    part == "domain" || part == "services"
}

// ---------------------------------------------------------------- rules

fn check_internal(from: &Home, target: &[String]) -> Result<(), String> {
    use Home::*;
    let to = home_of(target);
    let ok = match (from, &to) {
        (Root, _) => true,
        (Platform, Platform) => true,
        (Dbase, Dbase | Platform) => true,
        (Shared, Shared | Platform) => true,
        (Modules, Module { .. } | Modules) => true,
        (Module { part, .. }, Platform) => !is_pure(part),
        // `shared::http` (envelope, extractors, `Principal`) is for the HTTP edge only.
        (Module { part, .. }, Shared) => {
            part == "apiv1" || target.get(1).map(String::as_str) != Some("http")
        }
        (Module { name, part }, Dbase) => {
            part == "repositories"
                && target.get(1).map(String::as_str) == Some("entity")
                && target.get(2) == Some(name)
        }
        (
            Module {
                name: a,
                part: from_part,
            },
            Module {
                name: b,
                part: to_part,
            },
        ) => a == b && module_internal(from_part, to_part),
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        Err(format!("{from:?} may not use {}", target.join("::")))
    }
}

fn module_internal(from: &str, to: &str) -> bool {
    if from.is_empty() {
        return true; // the module's mod.rs wires its own layers
    }
    if to.is_empty() || to == "tests" {
        return false; // never through the root re-exports, never into test code
    }
    if from == to || to == "domain" {
        return true;
    }
    match from {
        "domain" => false,
        "services" => false, // pure: only domain and itself
        _ => matches!((rank(from), rank(to)), (Some(f), Some(t)) if t > f),
    }
}

/// Crates a layer may not name at all.
fn check_external(from: &Home, krate: &str, rest: &[String]) -> Result<(), String> {
    let seaorm = matches!(krate, "sea_orm" | "sea_orm_migration" | "sqlx");
    let web = matches!(krate, "axum" | "tower" | "tower_http" | "hyper");
    let io = matches!(krate, "tokio" | "reqwest")
        || (krate == "std"
            && matches!(
                rest.first().map(String::as_str),
                Some("fs" | "net" | "process" | "env" | "thread")
            ));
    let bad = match from {
        Home::Root | Home::Dbase | Home::Other(_) => false,
        Home::Platform | Home::Shared | Home::Modules => seaorm,
        Home::Module { part, .. } => match part.as_str() {
            "" | "tests" => seaorm,
            "apiv1" => seaorm,
            "usecase" => seaorm || web,
            "repositories" => web,
            "sources" => seaorm || web,
            "services" | "domain" => seaorm || web || io,
            _ => false,
        },
    };
    if bad {
        Err(format!("{from:?} may not use crate `{krate}`"))
    } else {
        Ok(())
    }
}

// ---------------------------------------------------------------- collecting paths

#[derive(Default)]
struct Found {
    /// (resolved internal path)
    internal: Vec<Vec<String>>,
    /// (crate name, rest)
    external: Vec<(String, Vec<String>)>,
    banned: Vec<String>,
    cfg_test_total: usize,
    cfg_test_on_mod_tests: usize,
}

struct Collector<'a> {
    file: &'a [String],
    children: BTreeSet<String>,
    found: Found,
}

impl Collector<'_> {
    /// Resolves a path starting at `segs[0]`; `in_use` means uniform-path rules apply.
    fn resolve(&mut self, segs: &[String], in_use: bool) -> Option<Vec<String>> {
        let first = segs.first()?.as_str();
        match first {
            "crate" => Some(segs[1..].to_vec()),
            "super" => {
                let mut base = self.file.to_vec();
                let mut i = 0;
                while segs.get(i).map(String::as_str) == Some("super") {
                    base.pop();
                    i += 1;
                }
                base.extend_from_slice(&segs[i..]);
                Some(base)
            }
            "self" => {
                let mut base = self.file.to_vec();
                base.extend_from_slice(&segs[1..]);
                Some(base)
            }
            _ if self.children.contains(first) && (in_use || segs.len() > 1) => {
                let mut base = self.file.to_vec();
                base.extend_from_slice(segs);
                Some(base)
            }
            _ => {
                if in_use || segs.len() > 1 {
                    self.found
                        .external
                        .push((first.to_string(), segs[1..].to_vec()));
                }
                None
            }
        }
    }

    fn record(&mut self, segs: Vec<String>, in_use: bool) {
        if let Some(path) = self.resolve(&segs, in_use) {
            self.found.internal.push(path);
        }
    }

    fn walk_use(&mut self, prefix: &mut Vec<String>, tree: &syn::UseTree) {
        match tree {
            syn::UseTree::Path(p) => {
                prefix.push(p.ident.to_string());
                self.walk_use(prefix, &p.tree);
                prefix.pop();
            }
            syn::UseTree::Name(n) => {
                let mut segs = prefix.clone();
                if n.ident != "self" {
                    segs.push(n.ident.to_string());
                }
                self.record(segs, true);
            }
            syn::UseTree::Rename(r) => {
                let mut segs = prefix.clone();
                segs.push(r.ident.to_string());
                let first = segs[0].as_str();
                if matches!(first, "crate" | "super" | "self") || self.children.contains(first) {
                    self.found.banned.push(format!(
                        "`use {} as {}` renames a crate path",
                        segs.join("::"),
                        r.rename
                    ));
                }
                if segs.len() > 1 || !matches!(segs[0].as_str(), "crate" | "super" | "self") {
                    self.record(segs, true);
                }
            }
            syn::UseTree::Glob(_) => self.record(prefix.clone(), true),
            syn::UseTree::Group(g) => {
                for item in &g.items {
                    self.walk_use(prefix, item);
                }
            }
        }
    }

    /// `crate :: a :: b` / `super :: x` / `sea_orm :: y` inside macro bodies.
    fn walk_tokens(&mut self, tokens: TokenStream) {
        let flat: Vec<TokenTree> = tokens.into_iter().collect();
        let mut i = 0;
        while i < flat.len() {
            if let TokenTree::Group(g) = &flat[i] {
                self.walk_tokens(g.stream());
                i += 1;
                continue;
            }
            let mut segs = Vec::new();
            let mut j = i;
            while let Some(TokenTree::Ident(id)) = flat.get(j) {
                segs.push(id.to_string());
                let colons = matches!((flat.get(j + 1), flat.get(j + 2)),
                    (Some(TokenTree::Punct(a)), Some(TokenTree::Punct(b))) if a.as_char() == ':' && b.as_char() == ':');
                if !colons {
                    break;
                }
                j += 3;
            }
            if segs.len() > 1 || matches!(segs.first().map(String::as_str), Some("crate" | "super"))
            {
                self.record(segs, false);
            }
            i = j.max(i) + 1;
        }
    }
}

fn is_cfg_test(attr: &syn::Attribute) -> bool {
    attr.path().is_ident("cfg")
        && matches!(&attr.meta, syn::Meta::List(l) if l.tokens.clone().into_iter().any(|t| matches!(t, TokenTree::Ident(ref i) if i == "test")))
}

impl<'ast> Visit<'ast> for Collector<'_> {
    fn visit_item_use(&mut self, node: &'ast syn::ItemUse) {
        if node.leading_colon.is_some() {
            return; // `::krate::...` is external by definition
        }
        self.walk_use(&mut Vec::new(), &node.tree);
        syn::visit::visit_item_use(self, node);
    }

    fn visit_path(&mut self, node: &'ast syn::Path) {
        if node.leading_colon.is_none() {
            let segs: Vec<String> = node.segments.iter().map(|s| s.ident.to_string()).collect();
            self.record(segs, false);
        }
        syn::visit::visit_path(self, node);
    }

    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        if node.path.is_ident("include") {
            self.found
                .banned
                .push("`include!` hides code from review and from this check".into());
        }
        self.walk_tokens(node.tokens.clone());
        syn::visit::visit_macro(self, node);
    }

    fn visit_item_extern_crate(&mut self, _: &'ast syn::ItemExternCrate) {
        self.found.banned.push("`extern crate`".into());
    }

    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        if node.attrs.iter().any(|a| a.path().is_ident("path")) {
            self.found
                .banned
                .push(format!("`#[path]` on mod {}", node.ident));
        }
        if node.ident == "tests" && node.content.is_none() && node.attrs.iter().any(is_cfg_test) {
            self.found.cfg_test_on_mod_tests += 1;
        }
        syn::visit::visit_item_mod(self, node);
    }

    fn visit_attribute(&mut self, attr: &'ast syn::Attribute) {
        if is_cfg_test(attr) {
            self.found.cfg_test_total += 1;
        }
        syn::visit::visit_attribute(self, attr);
    }
}

/// `mod x;` declarations in a file (for uniform paths like `pub use apiv1::routes;`).
fn child_modules(file: &syn::File) -> BTreeSet<String> {
    file.items
        .iter()
        .filter_map(|i| match i {
            syn::Item::Mod(m) => Some(m.ident.to_string()),
            _ => None,
        })
        .collect()
}

// ---------------------------------------------------------------- one file

fn violations(rel: &str, source: &str) -> Vec<String> {
    let file = match syn::parse_file(source) {
        Ok(f) => f,
        Err(e) => return vec![format!("{rel}: does not parse: {e}")],
    };
    let module = module_path(rel);
    let from = home_of(&module);
    let mut c = Collector {
        file: &module,
        children: child_modules(&file),
        found: Found::default(),
    };
    c.visit_file(&file);
    let f = c.found;

    let mut out: Vec<String> = Vec::new();
    if let Home::Module { part, .. } = &from
        && !part.is_empty()
        && !LAYERS.contains(&part.as_str())
    {
        out.push(format!(
            "{rel}: `{part}` is not a layer (one of {LAYERS:?})"
        ));
    }
    if let Home::Other(name) = &from {
        out.push(format!("{rel}: `{name}` is not a known top-level folder"));
    }
    for target in &f.internal {
        if let Err(why) = check_internal(&from, target) {
            out.push(format!("{rel}: {why}"));
        }
    }
    for (krate, rest) in &f.external {
        if let Err(why) = check_external(&from, krate, rest) {
            out.push(format!("{rel}: {why}"));
        }
    }
    for b in f.banned {
        out.push(format!("{rel}: {b}"));
    }
    if f.cfg_test_total > f.cfg_test_on_mod_tests {
        out.push(format!("{rel}: #[cfg(test)] outside `mod tests;` (unit tests live in <module>/tests/, ADR-0008)"));
    }
    out.sort();
    out.dedup();
    out
}

// ---------------------------------------------------------------- the real tree

fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

/// A file is test code only if it sits under a `tests/` folder whose parent file declares
/// `#[cfg(test)] mod tests;`.
fn is_declared_test_file(src: &Path, rel: &str) -> bool {
    let parts: Vec<&str> = rel.split('/').collect();
    let Some(at) = parts.iter().position(|p| *p == "tests") else {
        return false;
    };
    let parent_dir = src.join(parts[..at].join("/"));
    let parent_file = if at == 0 {
        src.join("lib.rs")
    } else {
        parent_dir.join("mod.rs")
    };
    let Ok(code) = fs::read_to_string(parent_file) else {
        return false;
    };
    let Ok(file) = syn::parse_file(&code) else {
        return false;
    };
    file.items.iter().any(|i| {
        matches!(i, syn::Item::Mod(m) if m.ident == "tests" && m.content.is_none() && m.attrs.iter().any(is_cfg_test))
    })
}

#[test]
fn src_follows_the_architecture_rules() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    assert!(
        files.len() > 20,
        "found only {} files under src/",
        files.len()
    );
    let found: Vec<String> = files
        .iter()
        .flat_map(|path| {
            let rel = path
                .strip_prefix(&src)
                .unwrap()
                .to_string_lossy()
                .replace('\\', "/");
            if is_declared_test_file(&src, &rel) {
                return Vec::new();
            }
            violations(&rel, &fs::read_to_string(path).unwrap())
        })
        .collect();
    assert!(
        found.is_empty(),
        "architecture violations:\n{}",
        found.join("\n")
    );
}

// ---------------------------------------------------------------- the checker itself

fn assert_fails(rel: &str, code: &str, n: usize) {
    let v = violations(rel, code);
    assert_eq!(
        v.len(),
        n,
        "{rel}: expected {n} violation(s) for:\n{code}\ngot: {v:#?}"
    );
}

fn assert_passes(rel: &str, code: &str) {
    assert_fails(rel, code, 0);
}

#[test]
fn top_level_direction() {
    assert_fails("platform/config.rs", "use crate::modules::health;", 1);
    assert_fails("platform/config.rs", "use crate::shared::clock::Clock;", 1);
    assert_fails("shared/money.rs", "use crate::dbase::connect;", 1);
    assert_passes("dbase/mod.rs", "use crate::platform::config::DbSettings;");
    assert_passes(
        "router.rs",
        "use crate::modules::notes; use sea_orm::DatabaseConnection;",
    );
}

#[test]
fn a_module_never_uses_another_module_or_its_tables() {
    assert_fails(
        "modules/notes/usecase/mod.rs",
        "use crate::modules::tags::TagsUseCase;",
        1,
    );
    assert_fails(
        "modules/notes/repositories/store.rs",
        "use crate::dbase::entity::tags::tags;",
        1,
    );
    assert_fails(
        "modules/notes/repositories/store.rs",
        "use crate::dbase::migration::Migrator;",
        1,
    );
    assert_passes(
        "modules/notes/repositories/store.rs",
        "use crate::dbase::entity::notes::notes;",
    );
}

#[test]
fn layers_point_down_and_never_through_the_root() {
    assert_fails(
        "modules/notes/repositories/store.rs",
        "use crate::modules::notes::NotesUseCase;",
        1,
    );
    assert_fails(
        "modules/notes/repositories/store.rs",
        "use super::super::NotesUseCase;",
        1,
    );
    assert_fails(
        "modules/notes/repositories/store.rs",
        "use crate::modules::notes::usecase::NotesUseCase;",
        1,
    );
    assert_fails(
        "modules/notes/sources/x.rs",
        "use crate::modules::notes::repositories::NotesStore;",
        1,
    );
    assert_fails(
        "modules/notes/services/s.rs",
        "use crate::modules::notes::repositories::NotesStore;",
        1,
    );
    assert_passes(
        "modules/notes/usecase/a.rs",
        "use crate::modules::notes::{services::s, repositories::NotesStore, sources::TagDirectory, domain::note::Note};",
    );
    assert_passes(
        "modules/notes/apiv1/handler.rs",
        "use super::schemas::X; use crate::modules::notes::usecase::NotesUseCase;",
    );
}

#[test]
fn flat_files_rank_like_folders() {
    assert_fails(
        "modules/small/repositories.rs",
        "use crate::modules::small::usecase::Small;",
        1,
    );
    assert_passes(
        "modules/small/usecase.rs",
        "use crate::modules::small::{domain::X, repositories::Store, services};",
    );
}

#[test]
fn domain_and_services_are_pure() {
    let impure = "use crate::modules::notes::usecase::U;\nuse crate::platform::config;\n\
                  use crate::shared::http::envelope::Envelope;\nuse sea_orm::Set;\nuse axum::Json;\n\
                  use tokio::fs;\nuse std::fs::read;";
    assert_fails("modules/notes/domain/note.rs", impure, 7);
    assert_fails("modules/tags/services.rs", impure, 7);
    assert_passes(
        "modules/notes/domain/note.rs",
        "use crate::modules::notes::domain::values::V; use super::error::E;\n\
         use crate::shared::error::InfraError; use chrono::Utc; use serde::Serialize; use std::fmt;",
    );
}

#[test]
fn crates_per_layer() {
    assert_fails("modules/notes/usecase/a.rs", "use axum::Json;", 1);
    assert_fails(
        "modules/notes/usecase/a.rs",
        "fn f(_: sea_orm::DbErr) {}",
        1,
    );
    assert_fails("modules/notes/apiv1/h.rs", "use sea_orm::DbErr;", 1);
    assert_fails("shared/money.rs", "use sea_orm::DbErr;", 1);
    assert_passes("modules/notes/apiv1/h.rs", "use axum::Router;");
    assert_passes(
        "modules/notes/repositories/s.rs",
        "use sea_orm::{ConnectionTrait, DbErr};",
    );
}

#[test]
fn repositories_and_sources_stay_off_the_web_and_sources_off_seaorm() {
    assert_fails("modules/notes/repositories/s.rs", "use axum::Json;", 1);
    assert_fails("modules/notes/sources/x.rs", "use sea_orm::DbErr;", 1);
    assert_fails("modules/notes/sources/x.rs", "use axum::Json;", 1);
}

#[test]
fn only_repositories_use_the_modules_own_entities() {
    assert_fails(
        "modules/notes/usecase/a.rs",
        "use crate::dbase::entity::notes::notes;",
        1,
    );
    assert_fails(
        "modules/notes/apiv1/h.rs",
        "use crate::dbase::entity::notes::notes;",
        1,
    );
}

#[test]
fn shared_and_dbase_never_use_modules() {
    assert_fails(
        "shared/money.rs",
        "use crate::modules::notes::NotesUseCase;",
        1,
    );
    assert_fails(
        "dbase/mod.rs",
        "use crate::modules::notes::NotesUseCase;",
        1,
    );
}

#[test]
fn shared_http_only_in_apiv1() {
    let code = "use crate::shared::http::auth::Principal;";
    assert_fails("modules/notes/usecase/a.rs", code, 1);
    assert_fails("modules/notes/repositories/s.rs", code, 1);
    assert_fails("modules/notes/sources/x.rs", code, 1);
    assert_fails("modules/tags/usecase.rs", code, 1);
    assert_passes("modules/notes/apiv1/h.rs", code);
    assert_passes("router.rs", code);
}

#[test]
fn nested_groups_are_walked_item_by_item() {
    assert_fails(
        "modules/notes/repositories/s.rs",
        "use crate::modules::{notes::usecase::U};",
        1,
    );
    assert_fails(
        "modules/notes/repositories/s.rs",
        "use crate::{modules::{tags::{TagsUseCase}}, shared::clock::Clock};",
        1,
    );
    assert_passes(
        "modules/notes/usecase/a.rs",
        "use crate::{modules::notes::domain::note::Note, shared::clock::Clock};",
    );
}

#[test]
fn paths_outside_use_and_inside_macros_are_checked() {
    assert_fails(
        "modules/notes/repositories/s.rs",
        "fn f() { let _ = crate::modules::tags::TagsUseCase::new; }",
        1,
    );
    assert_fails(
        "modules/notes/domain/n.rs",
        "fn f(_: crate::modules::notes::usecase::U) {}",
        1,
    );
    assert_fails(
        "modules/notes/domain/n.rs",
        "fn f() { println!(\"{}\", crate::modules::notes::usecase::X); }",
        1,
    );
}

#[test]
fn aliases_and_hiding_tricks_are_banned() {
    assert_fails("modules/notes/usecase/a.rs", "use crate as root;", 1);
    assert_fails(
        "modules/notes/usecase/a.rs",
        "use crate::modules::notes as me;",
        2,
    ); // alias + root
    assert_fails("modules/notes/usecase/a.rs", "use sea_orm as orm;", 1);
    assert_fails("modules/notes/usecase/a.rs", "extern crate app;", 1);
    assert_fails("modules/notes/usecase/a.rs", "#[path = \"x.rs\"] mod x;", 1);
    assert_fails("modules/notes/usecase/a.rs", "include!(\"x.rs\");", 1);
    assert_passes("modules/notes/apiv1/a.rs", "use axum::Json as AxumJson;");
}

#[test]
fn cfg_test_only_on_mod_tests() {
    assert_passes("modules/notes/mod.rs", "#[cfg(test)]\nmod tests;");
    assert_fails("modules/notes/mod.rs", "#[cfg(test)]\nmod tests { }", 1);
    assert_fails(
        "modules/notes/usecase/a.rs",
        "#[cfg(test)]\nfn helper() {}",
        1,
    );
}

#[test]
fn unknown_files_in_a_module_fail() {
    assert_fails("modules/notes/glue.rs", "", 1);
    assert_fails("modules/notes/helpers/x.rs", "", 1);
    assert_fails("utils/x.rs", "", 1);
}

#[test]
fn comments_and_strings_are_not_code() {
    assert_passes(
        "platform/config.rs",
        "// use crate::modules::health;\n/* use crate::modules::x; */\nconst U: &str = \"http://crate::modules::x\";",
    );
}

#[test]
fn uniform_paths_to_child_modules_resolve() {
    assert_passes("modules/notes/mod.rs", "mod apiv1;\npub use apiv1::routes;");
    assert_fails(
        "modules/notes/usecase/mod.rs",
        "mod create;\nuse create::x;\nuse crate::modules::tags::T;",
        1,
    );
}

#[test]
fn test_folders_must_be_declared() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    assert!(is_declared_test_file(&src, "modules/notes/tests/values.rs"));
    assert!(is_declared_test_file(&src, "tests/router.rs"));
    assert!(!is_declared_test_file(
        &src,
        "modules/notes/domain/values.rs"
    ));
}
