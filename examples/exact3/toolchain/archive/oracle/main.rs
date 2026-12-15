use exact_toolchain::{
    release::signature_hex as encoded, Component, Fetch, Manifest, Part, Refusal, Result, Target,
    Use,
};
use flate2::{Compression, GzBuilder};
use serde_json::json;
use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    os::unix::{ffi::OsStrExt, fs::PermissionsExt},
    path::Path,
};
mod bootstrap;
mod driver;
mod extraction;
mod gzip_cases;
mod xtc_unpack;
use exact_toolchain::digest;
use flate2::read::MultiGzDecoder;
use std::io::Read;
mod generated;
mod manifest;
mod pin;
mod tar_cases;
mod wire;
use exact_toolchain::{parts_for, Installed, AIRGAPPED_ORIGIN};
use std::path::PathBuf;
mod transaction;
use transaction::{cache, install_as, manifest_for};
mod participants;
use exact_toolchain::component_entry;
#[allow(dead_code, unused_imports)]
mod xtc;
include!("reference.rs");

fn path_case(s: &str, emit: bool) -> bool {
    let yes = safe(s);
    assert_eq!(xtc::xtc_archive_safe(s.as_bytes()).unwrap(), yes, "{s:?}");
    if emit {
        println!("{}", json!(["path", s, yes]));
    }
    yes
}
fn hex_case(s: &str, n: usize, emit: bool) -> bool {
    let yes = hex(s, n);
    assert_eq!(xtc::xtc_archive_hex(s.as_bytes(), n as u64).unwrap(), yes);
    if emit {
        println!("{}", json!(["hex", s, n, yes]));
    }
    yes
}
fn digest_case(bytes: &[u8], emit: bool) {
    let expected = exact_toolchain::digest(bytes);
    assert_eq!(driver::digest(bytes), expected);
    if emit {
        println!("{}", json!(["digest", encoded(bytes), expected]));
    }
}
fn mode_case(name: &str, target: &str, meta: &fs::Metadata, emit: bool) -> bool {
    let path = Path::new(name);
    let yes = archive_executable(path, meta, target);
    let leaf = path.file_name().unwrap_or_default().as_bytes();
    let mode = meta.permissions().mode();
    assert_eq!(
        xtc::xtc_archive_executable(leaf, target.as_bytes(), mode, true).unwrap(),
        yes,
        "{name:?} {target:?}"
    );
    if emit {
        println!("{}", json!(["mode", encoded(leaf), target, mode, yes]));
    }
    yes
}
fn modes() -> Vec<fs::Metadata> {
    let path = format!("mode-input-{}", std::process::id());
    let file = fs::File::create_new(&path).unwrap();
    fs::remove_file(&path).unwrap();
    [0o600, 0o644, 0o645, 0o654, 0o744, 0o755, 0o4000, 0o1000]
        .into_iter()
        .map(|mode| {
            file.set_permissions(fs::Permissions::from_mode(mode))
                .unwrap();
            file.metadata().unwrap()
        })
        .collect()
}

fn limits(raw: &[u8]) {
    let zipped = gzip(raw).unwrap();
    let n = raw.len() as u64;
    let z = zipped.len() as u64;
    let limits = std::collections::BTreeSet::from([
        0,
        1,
        n.saturating_sub(1),
        n,
        n + 1,
        z - 1,
        z,
        z + 1,
        1 << 29,
        u64::MAX,
    ]);
    for limit in limits {
        let mut calls = 0;
        let got = driver::compress(raw, limit, |b| {
            calls += 1;
            assert_eq!(b, raw);
            gzip(b)
        });
        let reason = match (compress_archive(raw, limit), got) {
            (Ok(a), Ok(b)) => {
                assert_eq!(a, b);
                assert_eq!(b, zipped);
                String::new()
            }
            (Err(a), Err(b)) => {
                assert_eq!(
                    (a.code, &a.reason, &a.remedy),
                    (b.code, &b.reason, &b.remedy)
                );
                assert_eq!(a.code, "toolchain.archive-size");
                assert_eq!(a.remedy, None);
                a.reason
            }
            a => panic!("limit mismatch {a:?}"),
        };
        assert_eq!(calls, usize::from(n <= limit));
        println!(
            "{}",
            json!([
                "limit",
                encoded(raw),
                limit,
                if calls == 1 {
                    encoded(&zipped)
                } else {
                    String::new()
                },
                reason
            ])
        );
    }
}

fn directories() {
    for (i, name) in [
        "web-motion",
        "web-bake",
        "managed-rust",
        "javascript",
        "browser",
        "web-motionx",
        "wEb-bake",
        "",
        "ios-dev-host",
        "web-bake/",
    ]
    .into_iter()
    .enumerate()
    {
        let hash = format!("{i:064x}");
        let cache = std::env::current_dir().unwrap().join("test-cache");
        fs::create_dir_all(&cache).unwrap();
        let d = cache.join(&hash);
        let marker = d.join(".complete.json");
        let m = Manifest {
            version: 2,
            commit: "a".repeat(40),
            target: "any".into(),
            files: BTreeMap::new(),
            component: Component::Core,
            parts: BTreeMap::from([(
                name.to_owned(),
                Part {
                    sha256: hash.clone(),
                    archive_bytes: 1,
                },
            )]),
        };
        let f = Fetch {
            hash: String::new(),
            origin: String::new(),
            cache,
            target: String::new(),
        };
        for state in 0..5 {
            if d.is_dir() {
                fs::remove_dir_all(&d).unwrap();
            } else if d.exists() {
                fs::remove_file(&d).unwrap();
            }
            match state {
                1 => fs::create_dir_all(&d).unwrap(),
                2 => {
                    fs::create_dir_all(&d).unwrap();
                    fs::write(&marker, b"not-json").unwrap();
                }
                3 => fs::create_dir_all(&marker).unwrap(),
                4 => fs::write(&d, b"file").unwrap(),
                _ => (),
            }
            let actual = exact_toolchain::part_directories(&f, &m);
            assert!(actual.is_empty() || actual.get(name) == Some(&d));
            let mut operations = vec![];
            let seen = driver::show(name, |op| {
                operations.push(op);
                match op {
                    1 => fs::symlink_metadata(&d)
                        .is_err_and(|e| e.kind() == std::io::ErrorKind::NotFound),
                    2 => marker.is_file(),
                    _ => unreachable!(),
                }
            });
            assert_eq!(seen, actual.contains_key(name));
            let expected = if matches!(name, "web-motion" | "web-bake") {
                vec![]
            } else if state == 0 {
                vec![1]
            } else {
                vec![1, 2]
            };
            assert_eq!(operations, expected);
            println!("{}", json!(["directory", name, state, expected, seen]));
        }
    }
}
fn fixed() {
    for u in [
        Use::Hostless,
        Use::WebBuild,
        Use::WebMotion,
        Use::WebBake,
        Use::Browser,
        Use::IosDeviceStamp,
        Use::IosSimStamp,
    ] {
        let expected = exact_toolchain::parts_for(u);
        assert_eq!(driver::parts(u), expected);
        let ids: Vec<u8> = expected
            .iter()
            .map(|s| Component::from_part_name(s).unwrap() as u8)
            .collect();
        println!("{}", json!(["parts", u as u32, ids]));
    }
    directories();
    windows_fixed();
    manifest::fixed();
    transaction::fixed();
    bootstrap::fixed();
    pin::fixed();
    extraction::fixed();
    tar_cases::fixed();
    wire::fixed();
    for c in std::iter::once(Component::Core).chain(
        ALLOWED_PARTS
            .iter()
            .map(|s| Component::from_part_name(s).unwrap()),
    ) {
        for target in Target::ALL.iter().map(|v| v.tag()).chain([
            "any",
            "ios-arm64",
            "x86_64-pc-windows-msvc ",
            "",
            "λ",
        ]) {
            let expected = exact_toolchain::component_entry(c, target);
            assert_eq!(driver::entry(c, target), expected);
            println!("{}", json!(["entry", c as u32, target, expected]));
        }
    }
    for s in [
        "",
        "/",
        "//",
        "a",
        "a/b",
        "a/",
        "/a",
        "a//b",
        ".",
        "..",
        "...",
        "a/./b",
        "a/../b",
        "a/.../b",
        "a/..",
        "./a",
        "../a",
        "a/.",
        "a\\b",
        "b:c",
        "c:\\",
        "λ",
        "a\0",
        "\0x",
        "a/è",
        " ",
        " .",
        "\\",
        "/",
        ".complete.json",
        "manifest.json",
        "a\nb",
    ] {
        path_case(s, true);
    }
    for s in [
        "",
        "0",
        "9",
        "a",
        "f",
        "F",
        "A",
        "z",
        "/",
        "g",
        ":",
        "`",
        "é",
        "00001234",
        "abcdef",
        "01abcdef789",
    ] {
        for n in [s.len(), s.len() + 1, usize::MAX] {
            hex_case(s, n, true);
        }
    }
    for n in [39, 40, 41, 63, 64, 65] {
        hex_case(&"a".repeat(n), n, true);
    }
    let rows = modes();
    for name in [
        "",
        "exe",
        ".exe",
        "..exe",
        "a.ExE",
        "foo.exe/",
        "a.eXe.bar",
        "d/.EXE",
        "a.exe.",
        "a.exe",
        "b.ex",
        "bin/exact.exe",
        "bin/exact",
        "rust/bin/rustc.exe",
        "λ.ExE",
    ] {
        for t in [Target::WindowsX64.tag(), Target::LinuxX64.tag()] {
            for m in &rows[..2] {
                mode_case(name, t, m, true);
            }
        }
    }
    for m in &rows[2..] {
        mode_case("a.exe", "any", m, true);
        mode_case("a", Target::WindowsX64.tag(), m, true);
    }
    for n in [0, 1, 31, 32, 55, 56, 63, 64, 65, 127, 128, 129, 1024] {
        digest_case(&(0..n).map(|x| x as u8).collect::<Vec<_>>(), true);
    }
    // Replay the raw tar and tiny file from payload_tests.rs. Rust owns
    // the compression result, K sees both byte loans and orders the checks.
    for raw in [
        &[0u8; 1024][..],
        b"x",
        b"",
        b"abc",
        &[9u8; 22],
        &(0..=255u8).collect::<Vec<_>>(),
    ] {
        limits(raw);
    }
}
fn main() {
    if std::env::args().nth(1).as_deref() == Some("generated") {
        generated::run();
        gzip_cases::generated()
    } else if std::env::args().nth(1).as_deref() == Some("limits") {
        extraction::count_limit()
    } else {
        fixed();
        gzip_cases::fixed()
    }
}

fn manifest_files(names: &[&str]) -> Manifest {
    let mut m = Manifest {
        component: Component::Core,
        version: 2,
        commit: "a".repeat(40),
        target: Target::WindowsX64.tag().into(),
        files: BTreeMap::new(),
        parts: BTreeMap::new(),
    };
    for key in names {
        m.files.insert(
            (*key).to_owned(),
            exact_toolchain::File {
                sha256: String::new(),
                bytes: 0,
                executable: false,
            },
        );
    }
    m
}
fn windows_case(names: &[&str], emit: bool) -> bool {
    let m = manifest_files(names);
    let expected = validate_windows_files(&m)
        .err()
        .map(|e| (e.code, e.reason, e.remedy));
    assert_eq!(
        driver::windows(&m)
            .err()
            .map(|e| (e.code, e.reason, e.remedy)),
        expected,
        "{names:?}"
    );
    if let Some((code, _, remedy)) = &expected {
        assert_eq!(*code, "toolchain.unsafe-path");
        assert!(remedy.is_none());
    }
    if emit {
        println!(
            "{}",
            json!([
                "windows",
                m.files.keys().collect::<Vec<_>>(),
                expected.as_ref().map(|e| &e.1)
            ])
        );
    }
    expected.is_none()
}
fn windows_fixed() {
    for names in [
        &[][..],
        &[""],
        &["bin/exact.exe"],
        &["A", "a"],
        &["a", "A/b"],
        &["z", "Z/a", "B", "b/b"],
        &["A", "a/b", "z", "Z/b"],
        &["b", "b/ß", "B/z"],
        &["x/y", "x/y/z", "0", "z/con"],
        &["ß", "ss"],
        &["ß", "SS/f"],
        &["a/ß/b", "a/SS"],
        &["ı", "I"],
        &["ﬃ", "Ffi"],
        &["é", "e\u{301}"],
        &[".complete.json"],
        &[".complete.JSON/x"],
        &["manifest.json"],
        &["MaNifest.json/foo"],
        &["manifest.jsonx"],
        &[".complete.jsonx"],
        &["manifest.JSON/./v"],
        &["bin/eXaCt-"],
        &["BIN/EXACT-foo.exe"],
        &["bin/exact"],
        &["bin/exacta-"],
        &["BIn", "BiN/x", "bIN/EXACT-p"],
        &["a/manifest.json"],
        &["bin/exact.exe", "bin/x"],
        &["文件/内容", "ação", "☘"],
        &["a", "aa/b"],
        &["b/c/d", "b", "b/c"],
        &["z/a", "Z", "A/b", "a"],
        &["ẞ", "ß"],
    ] {
        windows_case(names, true);
    }
    for s in [
        "CON",
        "PRN",
        "nul",
        "COM1.ext",
        "lpt¹",
        "COM².bin",
        "LPT³",
        "COM0",
        "COM10",
        "conin$",
        "CLOCK$",
        "AUX",
        "a ",
        "a.",
        ".",
        "..",
        "a/b",
        "/a",
        "a/",
        "a//b",
        "a:b",
        "a\0b",
        "\x7f",
        "\u{80}",
        "a\\b",
        "*",
        "?",
        "\"",
        "|",
        "<",
        ">",
        "😀",
        "COM⁴",
        "ok",
    ] {
        windows_case(&[s], true);
        windows_case(&[&format!("nested/{s}/ok")], true);
    }
    for (unit, n) in [
        ("a", 255),
        ("a", 256),
        ("é", 255),
        ("é", 256),
        ("😀", 127),
        ("😀", 128),
    ] {
        windows_case(&[&unit.repeat(n)], true);
        windows_case(&[&format!("{}x", unit.repeat(n))], true);
    }
}
