// Keep the public calls in one harness linked separately to stock and adapter.
// Compare the whole error (including its variant) and suppress unstable stat data.
use exact_fs::*;
use exact_grants::GrantSet;
use std::{
    fs,
    sync::Arc,
    time::{Duration, Instant},
};

pub fn run() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    let path = root.to_str().unwrap();
    let dirs = AppDirectories::new(root, root, root).unwrap();
    let all = GrantSet::parse(&format!(
        "fs.read app:/\nfs.write app:/\nfs.read doc:/dir\nfs.write doc:/dir\nfs.read {path}\nfs.write {path}"
    )).unwrap();
    let ro = GrantSet::parse("fs.read doc:/dir").unwrap();
    let file = "doc:/dir/f.txt";
    let sql = GrantSet::parse("sqlite.open app:/").unwrap();
    println!(
        "sqlite missing {:?}",
        resolve_sqlite(&sql, None, "app:/data/db")
    );
    fs::create_dir(root.join("stage")).unwrap();
    println!(
        "stage directory {:?}",
        dirs.stage(&all, "app:/data/stage").map(|_| ())
    );
    println!(
        "sqlite directory {:?}",
        resolve_sqlite(&sql, Some(&dirs), "app:/data/stage").map(|_| ())
    );
    fs::write(root.join("f.txt"), b"file").unwrap();
    let held = Arc::new(fs::File::open(root).unwrap());
    let calls = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let count = calls.clone();
    let docs = move |_: &str, _| {
        count.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        DocumentLease::directory(held.clone(), "f.txt".into(), Arc::new(()))
    };
    for target in ["app:/data/", "app:/tmp", "app:/data/out"] {
        let v = copy_document(&all, Some(&dirs), Some(&docs), file, target);
        println!(
            "D1 {target} {v:?} calls {}",
            calls.load(std::sync::atomic::Ordering::SeqCst)
        );
    }
    for g in [&all, &ro] {
        let ctx = FsContext {
            directories: Some(&dirs),
            documents: Some(&docs),
            ..FsContext::new(g)
        };
        let v = run_with_context(&ctx, FsOp::ReadDir, file, None, None);
        println!("D2 {v:?}");
    }
    let ctx = FsContext {
        directories: Some(&dirs),
        ..FsContext::new(&all)
    };
    for (from, to) in [
        ("app:/cache", "app:/cache"),
        ("app:/data/missing", "app:/tmp/"),
        ("app:/cache/f.txt", "app:/cache/"),
        ("app:/cache", "app:/data/copied"),
    ] {
        let v = run_with_context(&ctx, FsOp::CopyFile, from, Some(to), None);
        println!("D3 {from} {to} {v:?}");
    }
    let nat = root.join("nat");
    fs::create_dir(&nat).unwrap();
    fs::write(nat.join("x".repeat(147)), b"").unwrap();
    let limited = |op, p: &str, bytes| {
        run_with_limits(
            &all,
            Some(&dirs),
            None,
            ResultLimits { bytes },
            op,
            p,
            None,
            None,
        )
    };
    for bytes in [16, 17, 20, 21, 24, 25, 140, 147, 148, 149, 150, 151] {
        for p in [nat.to_str().unwrap(), "app:/data/nat"] {
            let v = limited(FsOp::ReadDir, p, bytes);
            println!("D4 {bytes} {:?}", v.map(|_| ()));
        }
    }
    std::os::unix::fs::symlink("abcdefghijklmn\"", root.join("escaped")).unwrap();
    for bytes in [16, 17, 18, 19] {
        println!(
            "charge text {bytes} {:?}",
            limited(FsOp::Readlink, "app:/data/escaped", bytes)
        );
    }
    // A one-byte transition in the JSON budget must be observable.
    for bytes in 60..=150 {
        let v = limited(FsOp::Stat, "app:/data/f.txt", bytes);
        println!("charge stat {bytes} {:?}", v.map(|_| ()));
    }
    let long = "0".repeat((1 << 20) + 1);
    let access = run_with_context(
        &ctx,
        FsOp::Access,
        "app:/data/f.txt",
        None,
        Some(long.as_bytes()),
    );
    println!("decimal window {access:?}");
    let padded = format!("{}SHA256", " ".repeat((1 << 20) + 1));
    let hash = run_with_context(
        &ctx,
        FsOp::Digest,
        "app:/data/f.txt",
        None,
        Some(padded.as_bytes()),
    );
    println!("argument window {hash:?}");
    let bad = format!("{}éz", "a".repeat((1 << 20) - 1));
    let message =
        exact_fs::fs_more::digest(fs::File::open(root.join("f.txt")).unwrap(), &bad).unwrap_err();
    println!(
        "digest window {} {}",
        message.len(),
        message.ends_with(&bad.to_ascii_uppercase())
    );
    let locks = LockTable::new();
    let ctx = FsContext {
        locks: Some(&locks),
        ..ctx
    };
    let acquire =
        |timeout: &[u8]| run_with_context(&ctx, FsOp::Flock, "app:/data/held", None, Some(timeout));
    acquire(b"0").unwrap();
    let start = Instant::now();
    let v = acquire(b"40");
    println!(
        "charge timeout {} {v:?}",
        start.elapsed() >= Duration::from_millis(40)
    );
}
