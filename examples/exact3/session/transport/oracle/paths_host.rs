use std::fs;
use std::io;
use std::os::unix::fs::symlink;
use std::path::{Path, PathBuf};

fn name(result: io::Result<PathBuf>) -> Result<std::ffi::OsString, io::ErrorKind> {
    result.map(|p| p.into_os_string()).map_err(|e| e.kind())
}

pub fn compare() {
    let root = Path::new("path_fixtures").join(std::process::id().to_string());
    let app = root.join("app");
    let alias = root.join("alias");
    let real = app.join(".exact");
    fs::create_dir_all(&real).unwrap();
    symlink("app", &alias).unwrap();
    symlink("loop", root.join("loop")).unwrap();
    fs::write(app.join("file"), b"x").unwrap();
    let mut count = 0;
    for suffix in [
        "",
        "app",
        "alias",
        "alias/",
        "alias/.exact/../.exact",
        "alias/missing/../s",
        "app/miss/../../other/./",
        "app/file/x",
        "app/file/../z",
        "loop",
        "loop/sub",
        "alias/.exactly",
        "app/.exact/s",
        "app/.exact/../s",
        "alias/.exact/s",
        "absent",
        "app/.exact//./child",
        "app/\0bad",
    ] {
        let p = root.join(suffix);
        assert_eq!(
            name(exact_session::destination(&p)),
            name(crate::adapted::canonical_destination(&p)),
            "{p:?}"
        );
        assert_eq!(
            name(exact_session::default_dir(&p)),
            name(crate::adapted::default_dir(&p))
        );
        assert_eq!(
            exact_session::id(&p).map_err(|e| e.kind()),
            crate::adapted::id(&p).map_err(|e| e.kind())
        );
        assert_eq!(
            exact_session::socket(&p).as_os_str(),
            crate::adapted::socket(&p).as_os_str()
        );
        for dir in [p.clone(), std::path::absolute(&p).unwrap_or(p.clone())] {
            assert_eq!(
                exact_session::under(&alias, &dir),
                crate::adapted::under_session_root(&alias, &dir)
            );
        }
        count += 1;
    }
    for p in [&real, &app.join("file"), &root.join("absent")] {
        let file = p.join(".gitignore");
        for existing in [false, true] {
            if existing && p.is_dir() {
                fs::write(&file, b"local\n").unwrap();
            }
            let result = exact_session::ignore(p).map_err(|e| e.kind());
            let bytes = fs::read(&file).ok();
            if !existing && bytes.is_some() {
                fs::remove_file(&file).unwrap()
            }
            assert_eq!(
                crate::adapted::ignore_session_root(p).map_err(|e| e.kind()),
                result
            );
            assert_eq!(fs::read(&file).ok(), bytes);
            count += 1;
        }
    }
    for len in [65535, 65536, 65537, 131072, 131073] {
        let mut bytes = vec![b'a'; len];
        bytes[len - 2] = b'/';
        bytes[len - 1] = b'.';
        let p = crate::path(&bytes);
        for dir in [
            p.join(".exact/x"),
            p.join(".exactly"),
            p.join("./.exact/../y"),
        ] {
            assert_eq!(
                exact_session::under(p, &dir),
                crate::adapted::under_session_root(p, &dir),
                "{len}"
            );
        }
        assert_eq!(exact_session::socket(p), crate::adapted::socket(p), "{len}");
        assert_eq!(
            name(exact_session::destination(p)),
            name(crate::adapted::canonical_destination(p)),
            "{len}"
        );
        count += 1;
    }
    fs::remove_dir_all(&root).unwrap();
    println!("{count}");
}
