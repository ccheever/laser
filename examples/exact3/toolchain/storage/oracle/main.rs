mod extra;
mod regressions;
#[allow(dead_code)]
mod stock_local;
use exact_toolchain::release;
include!("io_reference.rs");
mod generated;
mod markers;
mod resolver;
mod windows;
mod winwrite;
mod winpath;
use exact_toolchain::{local, Manifest, Refusal, Result, Target};
use serde_json::json;
use std::{fs, os::unix::fs::symlink, path::Path};
#[allow(dead_code)]
mod driver;
use driver as xtc_storage;
#[allow(dead_code, unused_imports)]
mod xtc;
use exact_toolchain::{component_entry, Component};
include!("validation_reference.rs");
fn main() {
    if std::env::args().nth(1).as_deref()==Some("audit") {
        return regressions::compare();
    }
    if std::env::args().nth(1).as_deref() == Some("bench") {
        return markers::bench(&std::env::args().nth(2).unwrap());
    }
    if std::env::args().nth(1).as_deref() == Some("tree") {
        println!("{}", markers::tree_pairs());
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("admit") {
        println!("{}", markers::admit_pairs());
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("generated") {
        return generated::run();
    }
    if std::env::args().nth(1).as_deref() == Some("keep") {
        println!("{}", extra::compare_keep());
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("install") {
        println!("{}", extra::install_pairs());
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("resolve") {
        println!("{}", extra::resolve_pairs());
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("marker") {
        markers::generated();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("winwrite") {
        winwrite::emit();
        return;
    }
    if std::env::args().nth(1).as_deref() == Some("walk") {
        println!("{}", markers::walk_pairs());
        return;
    }
    markers::admissions();
    windows::emit();
    winpath::emit();
    winwrite::emit();
    markers::emit();
    extra::emit();
    extra::records();
    let dir = Path::new("read-tree");
    if dir.exists() {
        fs::remove_dir_all(dir).unwrap();
    }
    fs::create_dir_all(dir.join("a/b")).unwrap();
    fs::write(dir.join("a/b/file"), b"data").unwrap();
    fs::write(dir.join("empty"), b"").unwrap();
    fs::write(dir.join("a/data"), b"xyz").unwrap();
    symlink("a", dir.join("jump")).unwrap();
    symlink("data", dir.join("a/link")).unwrap();
    let root = local::directory(local::CWD, dir).unwrap();
    for s in [
        "",
        "://",
        "a:/",
        "a://",
        "A://x",
        "1://x",
        "x.y+z-2://now",
        "x%://",
        "π://",
        "http://",
        "x:y://a",
        "x/://",
        "x:://",
        "file:///a",
        "Z+4://a\n",
    ] {
        let expected = local::located(s);
        assert_eq!(expected, xtc::xtc_local_located(s.as_bytes()).unwrap());
        println!("{}", json!(["located", s, expected]));
    }
    for (s, limit) in [
        ("", 4),
        (".", 4),
        ("./a", 4),
        ("../xx", 4),
        ("/a", 4),
        ("a/../file", 4),
        ("missing/../file", 4),
        ("a/b/file", 4),
        ("a/b/file", 5),
        ("a/b/file", 3),
        ("a/b/file", 0),
        ("a//b///./file/.", 4),
        ("a/b/file/", 4),
        ("missing/root", 4),
        ("a/missing", 4),
        ("empty", 0),
        ("empty", 8),
        ("a/data", 3),
        ("a/data", 2),
        ("a", 4),
        ("a/b", 4),
        ("a/link", 4),
        ("jump/data", 4),
        ("a/data/child", 4),
        ("a/b/.hidden", 4),
        ("a/b/../../missing", 4),
        ("a/π", 4),
        ("a/b/file/sub", 4),
        ("..hidden", 4),
    ] {
        let path = Path::new(s);
        for kind in [0, 1] {
            let expected = if kind == 0 {
                local::read_confined_optional(&root, path, limit, "invalid")
            } else {
                local::read_confined(&root, path, limit, "unavailable", "invalid").map(Some)
            };
            let mut ops = Vec::new();
            let mut tag = 0;
            let actual = driver::drive(
                &root,
                path,
                kind,
                limit,
                if kind == 0 {
                    "toolchain.io"
                } else {
                    "unavailable"
                },
                "invalid",
                |j, r| {
                    if j[0] == 0 {
                        tag = j[15];
                        return;
                    }
                    ops.push([
                        j[0],
                        j[1],
                        j[2],
                        j[4],
                        j[5],
                        j[6],
                        j[8],
                        j[9],
                        j[14],
                        r[1],
                        r[2],
                        r[3] & 0xf000,
                        r[4],
                    ]);
                },
            )
            .map(|x| x.map(|v| v.bytes));
            let view = |r: Result<Option<Vec<u8>>>| r.map_err(|e| (e.code, e.reason, e.remedy));
            let expected = view(expected);
            assert_eq!(view(actual), expected, "{kind}: {s}");
            println!("{}", json!(["read", s, kind, limit, expected, tag, ops]));
        }
    }
    fs::remove_dir_all(dir).unwrap();
}
