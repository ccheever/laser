use exact_fs::*;
use exact_grants::GrantSet;
use std::{
    cell::Cell,
    fs::{self, File},
};

pub fn cases() {
    let dir = tempfile::tempdir().unwrap();
    let dest = tempfile::tempdir().unwrap();
    let dirs = AppDirectories::new(dest.path(), dest.path(), dest.path()).unwrap();
    let target = dest.path().join("target");
    let source = dir.path().join("source");
    let p = "app:/data/target";
    let g = GrantSet::parse("fs.read app:/\nfs.write app:/").unwrap();
    for (i, (size, cap, cancel)) in [
        (0, 0, 0),
        (1, 0, 0),
        (1, 1, 1),
        (3, 3, 0),
        (65535, 65535, 0),
        (65536, 65536, 2),
        (65537, u64::MAX, 0),
        (131073, 131073, 3),
    ]
    .into_iter()
    .enumerate()
    {
        fs::write(&source, vec![42; size]).unwrap();
        let calls = Cell::new(0);
        let got = read_bounded_file(File::open(&source).unwrap(), cap, &|| {
            calls.set(calls.get() + 1);
            calls.get() == cancel
        });
        let (code, n) = match got {
            Ok(v) => (0, v.len()),
            Err(e) if e.to_string() == RESULT_LIMIT => (12, 0),
            Err(e) if e.kind() == std::io::ErrorKind::Interrupted => (13, 0),
            Err(e) => panic!("{e}"),
        };
        println!("pub fn test_efs_read_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn efs_read_case(size: {size},cap: {cap},cancel: {cancel},calls: {},code: {code},progress: {n})",calls.get());
    }
    fs::remove_file(&source).unwrap();
    for (i, (a, b)) in [(false, false), (false, true), (true, false), (true, true)]
        .into_iter()
        .enumerate()
    {
        if a {
            fs::write(&target, b"previous").unwrap();
        }
        if b {
            fs::write(&source, b"new").unwrap();
        }
        let result = dirs.publish_file(&g, p, &source).unwrap();
        println!("pub fn test_efs_transfer_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn efs_transfer_case(target: {a},source: {b},exists: {result})");
        if target.exists() {
            fs::remove_file(&target).unwrap();
        }
    }
    for i in 0..6 {
        let staged = i >= 2;
        let mut failure = 99;
        let mut err = 0;
        let ok = match i {
            0 => run(
                &g,
                Some(&dirs),
                FsOp::AtomicWriteFile,
                p,
                None,
                Some(b"atomic-v1"),
            )
            .is_ok(),
            1 => dirs
                .prepare_atomic(&g, p)
                .unwrap()
                .write(b"target-v1")
                .is_ok(),
            _ => {
                let mut file = dirs.stage(&g, p).unwrap();
                file.write_all(if i == 2 { b"staged-v1" } else { b"partial" })
                    .unwrap();
                match i {
                    2 => file.publish().is_ok(),
                    3 => {
                        failure = 7;
                        err = 4;
                        file.publish_if(|| Err(FsError::PermissionDenied("cancelled".into())))
                            .is_ok()
                    }
                    4 => {
                        drop(file);
                        true
                    }
                    _ => {
                        fs::create_dir(&target).unwrap();
                        failure = 9;
                        err = 3;
                        let e = file.publish().unwrap_err();
                        assert!(matches!(e, FsError::IsDirectory(_)));
                        false
                    }
                }
            }
        };
        let published = target.is_file();
        assert!(!fs::read_dir(dest.path()).unwrap().any(|e| e
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with(".exact-")));
        println!("pub fn test_efs_atomic_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn efs_atomic_case(staged: {staged},abandon: {},fail_at: {failure},err: {err},published: {published},ok: {ok})",i==4);
        if published {
            fs::remove_file(&target).unwrap();
        }
        if target.is_dir() {
            fs::remove_dir(&target).unwrap();
        }
    }
    let text = b"secret-doc-bytes";
    fs::write(&target, text).unwrap();
    for cap in [16, 20, 36, 37, 100] {
        let ok = run_with_limits(
            &g,
            Some(&dirs),
            None,
            ResultLimits { bytes: cap },
            FsOp::ReadFile,
            p,
            None,
            None,
        )
        .is_ok();
        println!("pub fn test_efs_limit_{cap}() -> bool:\n\tfacets no_gc\n\treturn (efs_limit({cap})>={})=={ok}",text.len());
    }
    let db = dirs.prepare_atomic(&g, p).unwrap().extended("wal");
    db.write(b"extended").unwrap();
    let name = fs::read_dir(dest.path())
        .unwrap()
        .map(|e| e.unwrap().file_name())
        .find(|n| n != "target")
        .unwrap();
    println!("pub fn test_efs_extend() -> bool:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u8,64]=fixed_new()\n\tlet n=efs_extend(leaf: b\"target\",suffix: b\"wal\",edit dst: buf.as_mut_slice())\n\treturn n=={} and gr_eq(a: buf.as_slice().take(n),b: {})",name.len(),super::bytes(name.as_encoded_bytes()));
}
