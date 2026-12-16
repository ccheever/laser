#![allow(dead_code)]
use std::{
    ffi::OsStr,
    fs,
    os::unix::{ffi::OsStrExt, fs::symlink},
    path::{Path, PathBuf},
};
include!("abi/publication.rs");
mod walk;
mod original {
    use super::*;
    type Result<T> = std::result::Result<T, String>;
    include!("walk_body.rs");
}
fn files(root: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut result = vec![];
    if root.is_dir() {
        for e in fs::read_dir(root).unwrap() {
            let e = e.unwrap();
            let name = PathBuf::from(e.file_name());
            if e.path().is_dir() {
                result.push((name.clone(), vec![]));
                for (p, b) in files(&e.path()) {
                    result.push((name.join(p), b));
                }
            } else {
                result.push((name, fs::read(e.path()).unwrap()));
            }
        }
    }
    result.sort();
    result
}
fn main() {
    if let Some(mode) = std::env::args().nth(1) {
        return measure(&mode);
    }
    let root = Path::new("walk-fs");
    let _ = fs::remove_dir_all(root);
    let app = root.join("app");
    fs::create_dir_all(app.join("assets/nested")).unwrap();
    fs::create_dir_all(app.join("node_modules")).unwrap();
    fs::create_dir_all(app.join(".exact")).unwrap();
    fs::write(
        app.join("app.contract"),
        "component App\n  view\n    text \"ok\"\n",
    )
    .unwrap();
    fs::write(app.join("assets/nested/icon.png"), b"png").unwrap();
    fs::write(app.join(".exact/hidden.swift"), b"test").unwrap();
    symlink("..", app.join("assets/loop")).unwrap();
    symlink("../..", app.join("node_modules/cycle")).unwrap();
    symlink("app/assets", root.join("alias")).unwrap();
    for (i, (dest, skip)) in [
        ("copied-app", true),
        ("copied-assets", false),
        ("app/out/source", true),
        ("app", true),
        ("app/assets/sub", false),
        ("app/.exact/sub", false),
        ("app/.exact/dev-ios/run-1/gen-1/source", true),
        ("alias/../sub", true),
        ("app/.exactly", true),
        ("app2", false),
        ("unknown/../app", true),
        ("./two//nested", false),
        ("app/.exact/capture", true),
        ("bad", true),
    ]
    .into_iter()
    .enumerate()
    {
        let to = root.join(dest);
        if dest == "bad" {
            fs::write(&to, b"file").unwrap();
        }
        let expected = original::copy_dir(&app, &to, skip);
        let snapshot = expected.is_ok().then(|| files(&to));
        if expected.is_ok() {
            fs::remove_dir_all(&to).unwrap();
        }
        let actual = walk::drive(&app, Some((&to, skip)), false).map(drop);
        assert_eq!(expected, actual, "{dest}");
        assert_eq!(snapshot, actual.is_ok().then(|| files(&to)));
        let a = fs::canonicalize(&app).unwrap();
        let b = original::resolve_path(&to).unwrap();
        let relative = b.strip_prefix(&a).ok();
        if dest != "bad" {
            let (s, d) = if let Some(r) = relative {
                (
                    "/app",
                    format!("/app/{}", r.display())
                        .trim_end_matches('/')
                        .to_string(),
                )
            } else {
                ("/app", format!("/{dest}"))
            };
            println!("pub fn test_copy_{i}() -> bool:\n\treturn at_resident_destination(src: b{s:?}, dst: b{d:?}, skip_exact: {skip})=={}",expected.is_ok());
        }
    }
    for name in [
        "ok.Swift",
        "node_modules/no.swift",
        "target/no.swift",
        "assets/name.swift",
        "assets/.hidden.swift",
        "file.swift.",
    ] {
        let path = app.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, b"x").unwrap();
        assert_eq!(
            original::reject_swift(&app, &app),
            walk::drive(&app, None, true).map(drop)
        );
        fs::remove_file(&path).unwrap();
    }
    let bad = app.join(OsStr::from_bytes(b".\xff"));
    if fs::write(&bad, b"x").is_ok() {
        assert_eq!(
            original::reject_swift(&app, &app),
            walk::drive(&app, None, true).map(drop)
        );
    } else {
        eprintln!("OS rejected non-UTF8 name. Raw bytes covered by K test.");
    }
    for path in [
        app.join("assets/nested"),
        root.join("copied-app"),
        root.join("missing"),
    ] {
        assert_eq!(
            original::directory_bytes(&path),
            walk::drive(&path, None, false)
        );
    }
    fs::remove_dir_all(root).unwrap();
}

fn measure(mode: &str) {
    use std::{hint::black_box, time::Instant};
    let root = Path::new("bundle-timing");
    if mode == "prepare" {
        if root.exists() {
            fs::remove_dir_all(root).unwrap();
        }
        for level in 0..8 {
            let folder = root.join(format!("assets/{level}"));
            fs::create_dir_all(&folder).unwrap();
            for j in 0..12 {
                fs::write(folder.join(format!("{j}.dat")), vec![0u8; 64 + j]).unwrap();
            }
        }
        return;
    }
    let reference = original::directory_bytes(root).unwrap();
    assert_eq!(reference, 6672);
    assert_eq!(walk::drive(root, None, false).unwrap(), reference);
    let scan: fn(&Path) -> Result<u64, String> = match mode {
        "0" | "2" => original::directory_bytes,
        "1" => |p| walk::drive(p, None, false),
        _ => unreachable!(),
    };
    let scan = black_box(scan);
    let start = Instant::now();
    for _ in 0..100 {
        let n = scan(black_box(root)).unwrap();
        assert_eq!(black_box(n), reference);
    }
    println!("{}", start.elapsed().as_nanos() as f64 / 100.);
}
