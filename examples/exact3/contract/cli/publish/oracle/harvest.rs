#![allow(dead_code)]
use contract::{BakeError, CompileError};
use serde_json::json;
use std::{
    fs,
    path::Path,
    time::{Duration, SystemTime},
};
#[path = "../src/surface.rs"]
mod surface;

fn write_at(root: &Path, file: &str, seconds: u64, ns: u32) {
    let path = root.join(file);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let f = fs::File::create(path).unwrap();
    f.set_modified(SystemTime::UNIX_EPOCH + Duration::new(seconds, ns))
        .unwrap();
}

fn main() {
    let dir = std::env::temp_dir().join(format!("surface-oracle-{}", std::process::id()));
    surfaces(&dir);
    reference::capture(&dir);
    let clock = |path: &str| {
        let time = fs::metadata(dir.join(path))
            .unwrap()
            .modified()
            .unwrap()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap();
        (time.as_secs(), time.subsec_nanos())
    };
    let mut cases: Vec<Vec<(&str, u64, u32)>> = include!("cases/mtime.rs");
    let mut seed = 7331u32;
    for name in [
        "logic/.rs",
        "logic/a.rs",
        "logic/Cargo.toml",
        "logic/cargo.toml",
        "logic/x.RS",
        "logic/Cargo.toml.txt",
        "logic/.a.rs",
        "logic/xrs",
        "logic/a-/t.rs",
        "logic/a/b.rs",
        "logic/a.rs.rs",
        "logic/file",
        "logic/á.rs",
        "logic/Cargo.tom",
        "logic/Cargo.tomlx",
    ] {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        cases.push(vec![
            (name, 100, 0),
            (name, 101, 0),
            (name, 101, 5),
            (name, 99, seed % 1000),
        ]);
    }
    cases.push(vec![
        ("logic/a-/t.rs", 101, 0),
        ("logic/a/b.rs", 101, 0),
        ("logic/a.rs", 101, 0),
    ]);
    cases.push(vec![
        ("logic/a/b.rs", 101, 0),
        ("logic/a-/t.rs", 101, 0),
        ("logic/a/c.rs", 101, 0),
    ]);
    for case in cases {
        let decl = contract::SURFACE_ARGUMENTS_FILE;
        write_at(&dir, decl, 100, 0);
        let mut best = String::new();
        let mut prior = clock(decl);
        for (path, sec, ns) in case {
            // Replacing a previous candidate tests a fresh two-entry comparison.
            if best == path {
                fs::remove_dir_all(dir.join("logic")).unwrap();
                best.clear();
                prior = clock(decl);
            }
            write_at(&dir, path, sec, ns);
            let now = clock(path);
            let selected = surface::newer_rust(&dir)
                .map(|p| p.strip_prefix(&dir).unwrap().to_str().unwrap().to_owned())
                .unwrap_or_default();
            println!(
                "{}",
                json!([
                    "mtime",
                    path,
                    now.0,
                    now.1,
                    best,
                    prior.0,
                    prior.1,
                    selected == path
                ])
            );
            best = selected;
            if !best.is_empty() {
                prior = clock(&best);
            }
        }
        fs::remove_dir_all(&dir).unwrap();
    }
    println!("{}", json!(["default", contract::SURFACE_ARGUMENTS_FILE]));
}
include!("cases/surfaces.rs");
pub use contract::plan_digest;
include!("cases/publication.rs");
