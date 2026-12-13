//! Imports only point down (ADR-0004), checked on every file under `src/`.
//!
//! Between top-level folders: `modules` → `shared` → `platform`, with `dbase` beside them.
//! A module never imports another module, and only reaches `dbase` from its `repositories/`.
//! Inside a module: `apiv1` → `usecase` → `services` → `repositories` / `sources`, and every
//! layer may use `domain`. `domain` is pure: it uses only itself and `shared`, no axum, no SeaORM.
//! A layer is a file (`usecase.rs`) in a small module and a folder (`usecase/`) once it grows.
//! Only `dbase/` and a module's `repositories/` use SeaORM.
//!
//! Rust's visibility rules keep a module's private parts private; they cannot stop an upward
//! `use crate::...`, which is what this test is for. Test code (`#[cfg(test)]` blocks and `tests/` folders under `src/`) is not checked.

use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
enum Home {
    /// main.rs, lib.rs, router.rs: the wiring, may use anything.
    Root,
    Platform,
    Dbase,
    Shared,
    /// modules/mod.rs: declares the modules.
    Modules,
    Module {
        name: String,
        part: String,
    },
}

/// Rank of a layer inside a module; a file may only use a higher rank or its own part.
/// Not ranked: `domain` (checked on its own) and the module's `mod.rs`.
fn rank(part: &str) -> Option<u8> {
    match part {
        "apiv1" | "consumer" => Some(0),
        "usecase" => Some(1),
        "services" => Some(2),
        "repositories" | "sources" => Some(3),
        _ => None,
    }
}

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
        Some(_) => Home::Root,
    }
}

/// Rust module path of a file under `src/`: `modules/health/apiv1.rs` → [modules, health, apiv1].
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

fn is_ident(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

fn read_ident(code: &[u8], mut j: usize) -> (String, usize) {
    let start = j;
    while j < code.len() && is_ident(code[j]) {
        j += 1;
    }
    (String::from_utf8_lossy(&code[start..j]).into_owned(), j)
}

/// Every `crate::...` / `super::...` path in `code`, resolved to an absolute module path.
/// `use crate::{a::b, c}` yields [a, b] and [c].
fn references(file_module: &[String], code: &str) -> Vec<Vec<String>> {
    let b = code.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i < b.len() {
        let boundary = i == 0 || !is_ident(b[i - 1]);
        let is_crate = b[i..].starts_with(b"crate::");
        let is_super = b[i..].starts_with(b"super::");
        if !(boundary && (is_crate || is_super)) {
            i += 1;
            continue;
        }
        let mut base: Vec<String> = if is_crate {
            i += 7;
            Vec::new()
        } else {
            let mut base = file_module.to_vec();
            while b[i..].starts_with(b"super::") {
                base.pop();
                i += 7;
            }
            base
        };
        loop {
            if b.get(i) == Some(&b'{') {
                let mut depth = 0;
                let mut item_start = i + 1;
                let mut j = i;
                while j < b.len() {
                    match b[j] {
                        b'{' => depth += 1,
                        b'}' | b',' if depth == 1 => {
                            let item = code[item_start..j].trim();
                            let (first, _) = read_ident(item.as_bytes(), 0);
                            if !first.is_empty() && first != "self" {
                                let mut path = base.clone();
                                path.push(first);
                                out.push(path);
                            }
                            item_start = j + 1;
                            if b[j] == b'}' {
                                break;
                            }
                        }
                        b'}' => depth -= 1,
                        _ => {}
                    }
                    j += 1;
                }
                i = j;
                break;
            }
            let (ident, j) = read_ident(b, i);
            if ident.is_empty() {
                out.push(base.clone());
                break;
            }
            base.push(ident);
            i = j;
            if b[i..].starts_with(b"::") {
                i += 2;
            } else {
                out.push(base.clone());
                break;
            }
        }
    }
    out
}

fn uses_sea_orm(code: &str) -> bool {
    let b = code.as_bytes();
    (0..b.len()).any(|i| {
        (i == 0 || !is_ident(b[i - 1]))
            && (b[i..].starts_with(b"sea_orm::") || b[i..].starts_with(b"sea_orm_migration::"))
    })
}

/// Code without comments and without test code.
fn production_code(source: &str) -> String {
    let source = source.split("#[cfg(test)]").next().unwrap_or("");
    source
        .lines()
        .map(|line| match line.find("//") {
            Some(at) => &line[..at],
            None => line,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn module_name(home: &Home) -> String {
    match home {
        Home::Module { name, .. } => name.clone(),
        _ => String::new(),
    }
}

fn uses_axum(code: &str) -> bool {
    let b = code.as_bytes();
    (0..b.len()).any(|i| (i == 0 || !is_ident(b[i - 1])) && b[i..].starts_with(b"axum::"))
}

fn check(from: &Home, to: &Home) -> Result<(), String> {
    use Home::*;
    let ok = match (from, to) {
        (Root, _) => true,
        (Platform, Platform) => true,
        (Dbase, Dbase) => true,
        (Shared, Shared | Platform) => true,
        (Modules, Module { .. } | Modules) => true,
        (Module { part, .. }, Shared) if part == "domain" => true,
        (Module { part, .. }, _) if part == "domain" => {
            matches!(to, Module { name, part: p } if *name == module_name(from) && p == "domain")
        }
        (Module { .. }, Platform | Shared) => true,
        (Module { part, .. }, Dbase) => part == "repositories",
        (
            Module {
                name: a,
                part: from_part,
            },
            Module {
                name: b,
                part: to_part,
            },
        ) => {
            a == b
                && (from_part == to_part
                    || match (rank(from_part), rank(to_part)) {
                        (_, None) => true,
                        (None, Some(_)) => true,
                        (Some(f), Some(t)) => t > f,
                    })
        }
        _ => false,
    };
    if ok {
        Ok(())
    } else {
        Err(format!("{from:?} may not use {to:?}"))
    }
}

/// Unit tests live in a `tests/` folder inside the module they test (`#[cfg(test)] mod tests;`),
/// tokio style. Like `#[cfg(test)]` blocks, they are test code and are not checked.
fn is_test_file(rel: &str) -> bool {
    rel.split('/').any(|part| part == "tests")
}

fn violations(rel: &str, source: &str) -> Vec<String> {
    if is_test_file(rel) {
        return Vec::new();
    }
    let file_module = module_path(rel);
    let from = home_of(&file_module);
    let code = production_code(source);
    let mut found: Vec<String> = references(&file_module, &code)
        .iter()
        .filter_map(|target| {
            check(&from, &home_of(target))
                .err()
                .map(|why| format!("{rel}: {} — {why}", target.join("::")))
        })
        .collect();
    let sea_orm_allowed = matches!(from, Home::Dbase)
        || matches!(&from, Home::Module { part, .. } if part == "repositories");
    if uses_sea_orm(&code) && !sea_orm_allowed {
        found.push(format!(
            "{rel}: uses SeaORM outside dbase/ and repositories/"
        ));
    }
    let is_domain = matches!(&from, Home::Module { part, .. } if part == "domain");
    if is_domain && uses_axum(&code) {
        found.push(format!("{rel}: domain uses axum"));
    }
    found
}

fn rust_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            rust_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn src_imports_only_point_down() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut files = Vec::new();
    rust_files(&src, &mut files);
    assert!(
        files.len() > 5,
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
            violations(&rel, &fs::read_to_string(path).unwrap())
        })
        .collect();
    assert!(
        found.is_empty(),
        "boundary violations:\n{}",
        found.join("\n")
    );
}

// The checker itself: each rule must actually fire.

#[test]
fn platform_may_not_use_a_module() {
    let v = violations("platform/config.rs", "use crate::modules::health;");
    assert_eq!(v.len(), 1, "{v:?}");
}

#[test]
fn a_module_may_not_use_another_module() {
    let v = violations(
        "modules/notes/usecase.rs",
        "use crate::modules::health::routes;",
    );
    assert_eq!(v.len(), 1, "{v:?}");
}

#[test]
fn a_repository_may_not_reach_up_to_its_usecase() {
    let v = violations(
        "modules/notes/repositories/note_repository.rs",
        "use super::super::usecase::NotesUseCase;",
    );
    assert_eq!(v.len(), 1, "{v:?}");
}

#[test]
fn a_service_may_not_use_seaorm_or_dbase() {
    let v = violations(
        "modules/notes/services/note_service.rs",
        "use sea_orm::DatabaseConnection;\nuse crate::dbase::connect;",
    );
    assert_eq!(v.len(), 2, "{v:?}");
}

#[test]
fn grouped_imports_are_checked_item_by_item() {
    let v = violations(
        "shared/envelope.rs",
        "use crate::{platform::config, modules::health};",
    );
    assert_eq!(v.len(), 1, "{v:?}");
}

#[test]
fn downward_imports_pass() {
    let v = violations(
        "modules/notes/usecase.rs",
        "use crate::modules::notes::{services::note_service, repositories::NotesStore};\n\
         use super::domain::values::Visibility;\nuse crate::shared::Envelope;\nuse crate::platform::config;",
    );
    assert!(v.is_empty(), "{v:?}");
    let v = violations(
        "modules/notes/repositories/note_repository.rs",
        "use sea_orm::ConnectionTrait;\nuse crate::dbase::entity;",
    );
    assert!(v.is_empty(), "{v:?}");
}

#[test]
fn comments_and_test_code_are_ignored() {
    let v = violations(
        "platform/config.rs",
        "// see crate::modules::health\n#[cfg(test)]\nmod tests { use crate::modules::health; }",
    );
    assert!(v.is_empty(), "{v:?}");
}

#[test]
fn unit_test_folders_are_not_checked() {
    let source = "use crate::modules::health::apiv1::routes;\nuse sea_orm::DatabaseConnection;";
    assert!(violations("modules/notes/tests/note_service.rs", source).is_empty());
    assert!(!violations("modules/notes/note.rs", source).is_empty());
}

#[test]
fn domain_is_pure() {
    let v = violations(
        "modules/notes/domain/note.rs",
        "use crate::modules::notes::services::note_service;\nuse crate::platform::config;\n\
         use crate::dbase::entity;\nuse sea_orm::Set;\nuse axum::Json;",
    );
    assert_eq!(v.len(), 5, "{v:?}");
    let v = violations(
        "modules/notes/domain/note.rs",
        "use crate::modules::notes::domain::values::Visibility;\nuse super::error::NotesError;\n\
         use crate::shared::clock::Clock;",
    );
    assert!(v.is_empty(), "{v:?}");
}

#[test]
fn every_layer_may_use_domain_and_flat_files_rank_like_folders() {
    for file in [
        "modules/notes/apiv1/handler.rs",
        "modules/notes/usecase/create_note.rs",
        "modules/notes/services/note_service.rs",
        "modules/notes/repositories/store.rs",
        "modules/small/usecase.rs",
    ] {
        let module = file.split('/').nth(1).unwrap();
        let code = format!("use crate::modules::{module}::domain::note::Note;");
        assert!(violations(file, &code).is_empty(), "{file}");
    }
    let v = violations(
        "modules/small/repositories.rs",
        "use crate::modules::small::usecase::Small;",
    );
    assert_eq!(v.len(), 1, "{v:?}");
}
