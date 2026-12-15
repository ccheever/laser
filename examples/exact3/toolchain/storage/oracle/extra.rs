use super::*;
use std::collections::BTreeMap;
include!("reference.rs");

fn map(keys: &[&str]) -> BTreeMap<String, u8> {
    keys.iter().map(|s| (s.to_string(), 0)).collect()
}
fn encode(map: &BTreeMap<String, u8>) -> Vec<u8> {
    let mut b = vec![];
    for key in map.keys() {
        b.extend_from_slice(&(key.len() as u32).to_le_bytes());
        b.extend_from_slice(key.as_bytes());
    }
    b
}
pub fn emit() {
    for t in [
        -10000001i64,
        -10000000,
        -9999999,
        -1,
        0,
        1,
        9999999,
        10000000,
        10000001,
        116444736000000000,
        133000000000000000,
    ] {
        let (sec, ns) = timestamp(t);
        let mut out = [0; 2];
        assert!(xtc::xtc_cache_timestamp(t, &mut out).unwrap());
        assert_eq!(out, [sec, ns]);
        println!("{}", json!(["timestamp", t, sec, ns]));
    }
    let sets: &[&[&str]] = &[
        &[],
        &["a"],
        &["b"],
        &["a", "b"],
        &["a", "c"],
        &["c", "φ"],
        &[".", "a", "b", "c", "d"],
    ];
    for a in sets {
        for b in sets {
            let (a, b) = (map(a), map(b));
            let error = names(&a, &b).err().map(|e| (e.code, e.reason));
            let (ah, bh) = (encode(&a), encode(&b));
            let code = xtc::xtc_cache_names(&ah, &bh).unwrap();
            let actual = if code == 0 {
                None
            } else {
                let (bytes, what) = match code >> 32 {
                    1 => (&ah, "is extra"),
                    2 => (&bh, "is absent"),
                    _ => panic!(),
                };
                let p = code as u32 as usize;
                let n = u32::from_le_bytes(bytes[p..p + 4].try_into().unwrap()) as usize;
                let name = std::str::from_utf8(&bytes[p + 4..p + 4 + n]).unwrap();
                Some(("toolchain.manifest-mismatch", format!("{name} {what}")))
            };
            assert_eq!(actual, error);
            println!("{}", json!(["names", ah, bh, code, error]));
        }
    }
}

pub fn reference_record(origin: &Path, cache: &Path) -> Option<String> {
    record(origin, cache)
}

use std::{fs::File, io::Write, os::unix::ffi::OsStrExt};
pub fn compare_keep() -> usize {
    fn setup(app: &Path, mode: u8) {
        if app.exists() {
            fs::remove_dir_all(app).unwrap()
        }
        fs::create_dir_all(app).unwrap();
        fs::write(app.join("other"), b"unchanged").unwrap();
        let exact = app.join(".exact");
        if mode == 0 {
            return;
        }
        if mode == 1 {
            fs::write(&exact, b"file").unwrap();
            return;
        }
        if mode == 2 {
            fs::create_dir(app.join("dir")).unwrap();
            symlink("dir", exact).unwrap();
            return;
        }
        fs::create_dir(&exact).unwrap();
        let ignore = exact.join(".gitignore");
        match mode {
            3 => fs::write(ignore, b"").unwrap(),
            4 => fs::write(ignore, b"# existing\n").unwrap(),
            5 => symlink("../other", ignore).unwrap(),
            6 => fs::create_dir(ignore).unwrap(),
            7 => symlink("../other", app.join(RECORD)).unwrap(),
            8 => fs::create_dir(app.join(RECORD)).unwrap(),
            9 => fs::write(app.join(RECORD), b"stale").unwrap(),
            _ => {}
        }
    }
    fn snapshot(dir: &Path) -> Vec<(String, Vec<u8>)> {
        let mut files = vec![];
        for entry in fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let path = entry.path();
            let name = entry.file_name().into_string().unwrap();
            let t = entry.file_type().unwrap();
            if t.is_dir() {
                files.push((format!("{name}/"), vec![]));
                for (n, b) in snapshot(&path) {
                    files.push((format!("{name}/{n}"), b))
                }
            } else if t.is_symlink() {
                files.push((
                    format!("{name}@"),
                    fs::read_link(path).unwrap().as_os_str().as_bytes().to_vec(),
                ))
            } else {
                files.push((name, fs::read(path).unwrap()))
            }
        }
        files.sort();
        files
    }
    let mut count = 0;
    let (a, b) = (Path::new("stock-keep"), Path::new("k-keep"));
    for mode in 0..11 {
        for cache in [
            Path::new("cache\nλ"),
            Path::new(std::ffi::OsStr::from_bytes(b"x\xff")),
        ] {
            let origin = Path::new("https://origin/\t");
            setup(a, mode);
            setup(b, mode);
            keep(origin, cache, a);
            driver::keep(origin, cache, b);
            assert_eq!(snapshot(a), snapshot(b), "keep {mode}: {cache:?}");
            fs::remove_dir_all(a).unwrap();
            fs::remove_dir_all(b).unwrap();
            count += 1;
        }
    }
    count
}

pub fn records() {
    for origin in [
        "",
        "a",
        "π:",
        "/a/b",
        "x\r\n\t",
        "\0\u{0001}\u{001f}",
        "\\\"",
    ] {
        for cache in [b"cache".as_slice(), b"", b"raw\xff", b"\t\n\"\\"] {
            let a = Path::new(origin);
            let b = Path::new(std::ffi::OsStr::from_bytes(cache));
            let expected = record(a, b);
            assert_eq!(driver::record(a, b), expected);
            println!(
                "{}",
                json!([
                    "record",
                    origin.as_bytes(),
                    cache,
                    expected.map(String::into_bytes)
                ])
            );
        }
    }
}

use std::{
    fs::{DirBuilder, OpenOptions, Permissions},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt},
};
type Files = BTreeMap<String, (Vec<u8>, bool)>;
pub fn install_pairs() -> usize {
    fn view<T>(r: Result<T>) -> std::result::Result<T, (&'static str, String, Option<String>)> {
        r.map_err(|e| (e.code, e.reason, e.remedy))
    }
    fn snapshot(root: &Path) -> Vec<(String, u32, Vec<u8>)> {
        let mut entries = Vec::new();
        for item in fs::read_dir(root).unwrap() {
            let p = item.unwrap().path();
            let m = fs::symlink_metadata(&p).unwrap();
            let name = p.file_name().unwrap().to_str().unwrap().to_string();
            if m.is_dir() {
                entries.push((name.clone(), m.mode(), vec![]));
                for (n, mode, b) in snapshot(&p) {
                    entries.push((format!("{name}/{n}"), mode, b))
                }
            } else {
                entries.push((name, m.mode(), fs::read(&p).unwrap()))
            }
        }
        entries.sort();
        entries
    }
    let mut count = 0;
    for test in 0..15 {
        let a = Path::new("stock-install");
        let b = Path::new("k-install");
        for root in [a, b] {
            if root.exists() {
                fs::remove_dir_all(root).unwrap();
            }
            fs::create_dir(root).unwrap();
            for n in 0..test % 3 {
                fs::create_dir(root.join(format!(".abc.{}.{n}.stage", std::process::id())))
                    .unwrap();
            }
        }
        let stage_a = stage(a, "abc").unwrap();
        let stage_b = driver::install(0, b, b, "abc", &[], false, false, false)
            .unwrap()
            .1;
        assert_eq!(stage_a.file_name(), stage_b.file_name());
        count += 1;
        let plain = |p: &Path| p.join("manifest.json");
        for content in [b"{}".as_slice(), b"other"] {
            let r = write_private(&plain(&stage_a), content);
            let k = driver::install(3, &plain(&stage_b), b, "", content, false, false, false)
                .map(|_| ());
            assert_eq!(view(r), view(k));
            count += 1;
        }
        let files: Files = [
            ("bin/x".to_string(), (vec![1, 2, 3], true)),
            ("lib/y".to_string(), (vec![], false)),
        ]
        .into_iter()
        .collect();
        write_files(&stage_a, files.clone()).unwrap();
        for (key, (bytes, exec)) in files {
            driver::install(4, &stage_b.join(key), b, "", &bytes, false, false, exec).unwrap();
        }
        assert_eq!(snapshot(a), snapshot(b));
        count += 1;
        let dest = |p: &Path| {
            p.join(if test % 5 == 4 {
                "missing/cache"
            } else {
                "cache"
            })
        };
        for root in [a, b] {
            match test % 5 {
                1 => fs::create_dir(dest(root)).unwrap(),
                2 => {
                    fs::create_dir(dest(root)).unwrap();
                    fs::write(dest(root).join("won"), b"some").unwrap();
                }
                3 => fs::write(dest(root), b"file").unwrap(),
                _ => {}
            }
        }
        let expected = publish(&stage_a, &dest(a));
        let got = driver::install(1, &stage_b, &dest(b), "", &[], false, false, false).map(|x| x.0);
        assert_eq!(view(expected), view(got));
        assert_eq!(snapshot(a), snapshot(b));
        count += 1;
        for root in [a, b] {
            fs::remove_dir_all(root).unwrap();
        }
    }
    count
}
