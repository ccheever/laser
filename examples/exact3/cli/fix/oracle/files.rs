// Both binaries link the identical harness. Only the replacement
// implementation differs. None of the borrowed paths leave the work dir.
#[cfg(typed)]
mod bridge {
    pub mod library {
        include!(env!("XCLI_BINDINGS"));
    }
}
#[cfg(typed)]
#[path = "host.rs"]
mod implementation;
#[cfg(not(typed))]
#[path = "stock.rs"]
mod implementation;
use implementation::{rehearse, rename, replace, Failure};
use serde_json::json;
use std::os::unix::{ffi::OsStrExt, fs::PermissionsExt};
use std::{fs, io, path::Path};
const OLD: &[u8] = b"colour = blue\n";
const NEW: &[u8] = b"colour = green\n";

fn case(
    root: &Path,
    name: &[u8],
    mode: u32,
    collisions: u32,
    finish: u32,
    old: &[u8],
    now: &[u8],
    bytes: &[u8],
) -> serde_json::Value {
    let path = root.join(std::ffi::OsStr::from_bytes(name));
    let pid = std::process::id();
    let taken = |i| {
        root.join(format!(
            ".{}.exact-fix.{pid}.{i}",
            String::from_utf8_lossy(name)
        ))
    };
    fs::create_dir(root).unwrap();
    fs::write(&path, now).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
    let meta = fs::symlink_metadata(&path).unwrap();
    let before = exact_diag::revision(old);
    for i in 0..collisions {
        fs::write(taken(i), b"busy").unwrap();
    }
    let mut sibling = String::new();
    let result = replace(&path, &meta, &before, bytes, |from, to| {
        let part = from.file_name().unwrap().to_str().unwrap();
        sibling = part.replace(&format!(".exact-fix.{pid}."), ".exact-fix.17.");
        assert_eq!(to, path);
        assert_eq!(fs::read(from).unwrap(), bytes);
        assert_eq!(
            fs::metadata(from).unwrap().permissions().mode() & 0o7777,
            mode
        );
        match finish {
            0 => rename(from, to),
            1 => rehearse(from, to),
            2 => Err(io::Error::other("injected")),
            _ => unreachable!(),
        }
    });
    let (status, detail) = match result {
        Ok(()) => (0, String::new()),
        Err(Failure::Io(e)) if e.kind() == io::ErrorKind::AlreadyExists => (3, e.to_string()),
        Err(Failure::Io(e)) => (1, e.to_string()),
        Err(Failure::Stale(actual)) => (2, actual),
    };
    let current = fs::read(&path).unwrap();
    let kept = fs::metadata(&path).unwrap().permissions().mode() & 0o7777;
    assert_eq!(
        current,
        if status == 0 && finish == 0 {
            bytes
        } else {
            now
        }
    );
    assert_eq!(kept, mode);
    for i in 0..collisions {
        assert_eq!(fs::read(taken(i)).unwrap(), b"busy");
    }
    assert_eq!(fs::read_dir(root).unwrap().count(), 1 + collisions as usize);
    fs::remove_dir_all(root).unwrap();
    json!([
        name, mode, collisions, finish, before, now, bytes, status, detail, sibling, current, kept
    ])
}
fn measure(finish: fn(&Path, &Path) -> io::Result<()>, dry: bool) {
    let dir = Path::new("bench-sibling");
    let path = dir.join("notes.txt");
    let before = exact_diag::revision(OLD);
    let mut ns = 0;
    fs::create_dir(dir).unwrap();
    let count = 16;
    for i in 0..count {
        let mode = if i % 2 == 0 { 0o400 } else { 0o640 };
        fs::write(&path, OLD).unwrap();
        fs::set_permissions(&path, fs::Permissions::from_mode(mode)).unwrap();
        let meta = fs::symlink_metadata(&path).unwrap();
        let start = std::time::Instant::now();
        replace(&path, &meta, &before, NEW, finish).unwrap();
        ns += start.elapsed().as_nanos();
        assert_eq!(fs::read(&path).unwrap(), if dry { OLD } else { NEW });
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o7777,
            mode
        );
        assert_eq!(fs::read_dir(dir).unwrap().count(), 1);
        fs::remove_file(&path).unwrap();
    }
    fs::remove_dir(dir).unwrap();
    println!("{ns} {count}");
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("rename") => return measure(rename, false),
        Some("rehearse") => return measure(rehearse, true),
        None => {}
        _ => unreachable!(),
    }
    let dir = Path::new("sibling");
    let mut cases = vec![];
    for mode in [0o400, 0o640, 0o555, 0o755] {
        for finish in 0..3 {
            cases.push(case(dir, b"notes.txt", mode, 1, finish, OLD, OLD, NEW));
        }
    }
    cases.push(case(dir, b"f", 0o644, 0, 0, OLD, b"colour = red\n", NEW));
    cases.push(case(dir, b"f", 0o644, 0, 1, OLD, b"colour = red\n", NEW));
    cases.push(case(dir, b"f", 0o444, 0, 0, b"", b"", b""));
    cases.push(case(
        dir,
        "é a".as_bytes(),
        0o600,
        2,
        1,
        b"123",
        b"123",
        b"",
    ));
    cases.push(case(dir, b"file", 0o600, 0, 0, b"\xff", b"\xff", b"a"));
    cases.push(case(dir, b"f", 0o600, 1000, 0, OLD, OLD, NEW));
    println!("{}", serde_json::to_string(&cases).unwrap());
}
