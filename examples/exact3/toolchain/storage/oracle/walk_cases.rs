use super::Refusal;
use exact_toolchain::Result;
use std::{
    fs,
    os::unix::fs::{symlink, MetadataExt},
    path::Path,
};
include!("cache_reference.rs");
include!("walk.rs");

pub fn walk_pairs() -> usize {
    fn view<T>(r: Result<T>) -> std::result::Result<T, (&'static str, String, Option<String>)> {
        r.map_err(|e| (e.code, e.reason, e.remedy))
    }
    let dir = Path::new("stamp-cache");
    if dir.exists() {
        fs::remove_dir_all(dir).unwrap()
    }
    let mut count = 0;
    for i in 0..12 {
        if i > 0 {
            fs::create_dir_all(dir.join("bin/deep")).unwrap();
        }
        let marker = dir.join(".complete.json");
        match i {
            0 | 1 => {}
            2 => fs::create_dir(&marker).unwrap(),
            3 => symlink("bin", &marker).unwrap(),
            4 => fs::write(&marker, b"bad").unwrap(),
            5 => fs::File::create(&marker).unwrap().set_len(8388608).unwrap(),
            6 => symlink("x", dir.join("bin/link")).unwrap(),
            7 => fs::write(dir.join("bin/.complete.json"), b"nested").unwrap(),
            8 => fs::write(dir.join("bin/deep/lambda-λ"), b"anything").unwrap(),
            9 => symlink("bin", dir.join("symlink")).unwrap(),
            10 => fs::write(dir.join("bin/deep/ignored\n"), b"\0").unwrap(),
            _ => fs::write(&marker, br#"["h",19,{}]"#).unwrap(),
        }
        let mut a = BTreeMap::new();
        let mut b = BTreeMap::new();
        assert_eq!(
            view(stamps(dir, dir, &mut a)),
            view(cache_walk(dir, false, &mut b)),
            "stamps {i}"
        );
        assert_eq!(a, b);
        count += 1;
        let present = |m: Option<Complete>| m.map(|c| serde_json::to_vec(&c).unwrap());
        assert_eq!(
            view(read_marker(dir).map(present)),
            view(cache_read_marker(dir).map(present)),
            "read marker {i}"
        );
        count += 1;
        if i > 0 {
            fs::remove_dir_all(dir).unwrap()
        }
    }
    for k in [false, true] {
        fs::create_dir(dir).unwrap();
        for name in [
            ".old.stage",
            ".new.stage",
            "visible.stage",
            ".old.stage.other",
        ] {
            let p = dir.join(name);
            fs::create_dir(&p).unwrap();
            if name != ".new.stage" {
                fs::File::open(&p)
                    .unwrap()
                    .set_modified(std::time::UNIX_EPOCH)
                    .unwrap();
            }
        }
        if k {
            cache_walk(dir, true, &mut BTreeMap::new()).unwrap()
        } else {
            sweep(dir).unwrap()
        }
        let mut names: Vec<_> = fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        names.sort();
        if k {
            assert_eq!(names, stock_names());
            count += 1;
        } else {
            fs::write("swept.json", serde_json::to_vec(&names).unwrap()).unwrap();
        }
        fs::remove_dir_all(dir).unwrap();
    }
    count
}
fn stock_names() -> Vec<std::ffi::OsString> {
    serde_json::from_slice(&fs::read("swept.json").unwrap()).unwrap()
}

// Compare the real directory effect too. The exact 3600-second boundary
// is a fixed observation so scheduler delays cannot change that case.
pub fn audit_sweep() -> usize {
    use std::time::{Duration, SystemTime};
    let mut count = 0;
    for line in include_str!("regressions/cache.jsonl").lines() {
        let (name, age, readable, removed): (String, u64, bool, bool) =
            serde_json::from_str(line).unwrap();
        let stale = crate::xtc::xtc_cache_stale(name.as_bytes(), age, readable).unwrap();
        assert_eq!(stale, removed, "sweep vector {line}");
        if age == 3601 && readable {
            let dir = Path::new("audit-sweep");
            if dir.exists() {
                fs::remove_dir_all(dir).unwrap();
            }
            for overlay in [false, true] {
                let entry = dir.join(&name);
                fs::create_dir_all(&entry).unwrap();
                fs::File::open(&entry).unwrap()
                    .set_modified(SystemTime::now() - Duration::from_secs(age)).unwrap();
                if overlay {
                    cache_walk(dir, true, &mut BTreeMap::new()).unwrap();
                } else {
                    sweep(dir).unwrap();
                }
                assert_eq!(!entry.try_exists().unwrap(), removed, "sweep {overlay} {line}");
                fs::remove_dir_all(dir).unwrap();
            }
            count += 1;
        }
    }
    count
}
