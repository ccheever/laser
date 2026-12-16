//! Identical real-disk scripts run with both libraries. Do not compare
//! unstable absolute temporary paths, inode numbers or timestamps.
mod audit_calls;
use exact_fs::*;
use exact_grants::GrantSet;
use std::io::Read;
fn main() {
    audit_calls::run();
    window_edges();
    let dir = tempfile::tempdir().unwrap();
    direct(dir.path());
    nested(dir.path());
    let root = dir.path().to_str().unwrap();
    let dirs = AppDirectories::new(root, root, root).unwrap();
    let grants = GrantSet::parse(&format!(
        "fs.read app:/\nfs.write app:/\nfs.read {root}\nfs.write {root}\nsqlite.open {root}"
    ))
    .unwrap();
    let ctx = FsContext {
        directories: Some(&dirs),
        ..FsContext::new(&grants)
    };
    same_file(dir.path(), &ctx);
    let tree = dir.path().join("tree");
    let deep = tree.join("x/".repeat(72));
    std::fs::create_dir_all(&deep).unwrap();
    for i in 0..300 {
        std::fs::write(deep.join(i.to_string()), b"x").unwrap();
    }
    run_with_context(&ctx, FsOp::Remove, "app:/data/tree", None, None).unwrap();
    println!("removed deep tree {}", !tree.exists());
    assert!(!tree.exists());
    for base in ["app:/cache", root] {
        let p = |s: &str| format!("{base}/{s}");
        let single =
            |op, s: &str, data: &[u8]| run_with_context(&ctx, op, &p(s), None, Some(data)).unwrap();
        let pair =
            |op, s: &str, to: &str| run_with_context(&ctx, op, &p(s), Some(&p(to)), None).unwrap();
        println!("{:?}", single(FsOp::Mkdir, "a/b", b""));
        println!("{:?}", single(FsOp::WriteFile, "a/b/é", b"hello"));
        println!("{:?}", single(FsOp::AppendFile, "a/b/é", b"!"));
        println!("{:?}", single(FsOp::ReadFile, "a/b/é", b""));
        println!("{:?}", single(FsOp::Access, "a/b/é", b"4"));
        println!("{:?}", pair(FsOp::CopyFile, "a/b/é", "a/b/x"));
        println!("{:?}", pair(FsOp::Rename, "a/b/x", "a/b/a"));
        println!("{:?}", single(FsOp::Symlink, "a/b/link", b"a"));
        println!("{:?}", single(FsOp::Readlink, "a/b/link", b""));
        println!("{:?}", single(FsOp::ReadDir, "a/b", b""));
        let FsResult::Stat(st) = single(FsOp::Lstat, "a/b/link", b"") else {
            panic!()
        };
        println!("{} {}", st.is_symlink, st.size);
        let mut bytes = Vec::new();
        open_read(&grants, Some(&dirs), None, &p("a/b/a"))
            .unwrap()
            .read_to_end(&mut bytes)
            .unwrap();
        println!("{bytes:?}");
        println!("{:?}", single(FsOp::Digest, "a/b/a", b" sha-384 "));
        println!("{:?}", single(FsOp::Remove, "a", b""));
        println!("{:?}", single(FsOp::Remove, "a", b""));
        assert!(!dir.path().join("a").exists());
    }
    let path = format!("{root}/a/../db");
    println!(
        "{}",
        resolve_sqlite(&grants, None, &path).unwrap() == dir.path().join("db")
    );
    let source = dir.path().join("transfer");
    for fail in [false, true] {
        if fail {
            std::fs::create_dir(&source).unwrap()
        } else {
            std::fs::write(&source, b"abc").unwrap()
        }
        println!("{:?}", dirs.publish_file(&grants, "app:/data/out", &source));
        println!("{:?}", dirs.publish_file(&grants, "app:/data/out", &source));
    }
    let src = dir.path().join("confined");
    std::fs::create_dir(&src).unwrap();
    let other = dir.path().join("elsewhere");
    std::fs::create_dir(&other).unwrap();
    std::os::unix::fs::symlink(&other, src.join("link")).unwrap();
    let restricted = GrantSet::parse(&format!(
        "fs.read {root}/confined\nfs.write {root}/confined"
    ))
    .unwrap();
    println!(
        "{}",
        run(
            &restricted,
            None,
            FsOp::WriteFile,
            &format!("{root}/confined/link/x"),
            None,
            None
        )
        .is_err()
    );
    assert!(!other.join("x").exists());
    host_edges(dir.path());
    granted_roots();
}

fn direct(dir: &std::path::Path) {
    use FsOp::*;
    let locks = LockTable::new();
    let run = |op, p: &str, to: Option<&str>, data: &[u8]| {
        let here = dir.join(p);
        let next = to.map(|s| dir.join(s));
        let result = perform(Some(&locks), op, &here, next.as_deref(), Some(data)).unwrap();
        match result {
            FsResult::Stat(st) => println!("{op:?} {} {} {}", st.is_file, st.is_symlink, st.size),
            FsResult::Text(s) if op == Realpath => {
                println!("{op:?} {}", s == dir.join("sub/data").display().to_string())
            }
            other => println!("{op:?} {other:?}"),
        }
    };
    run(Mkdir, "sub", None, b"");
    run(WriteFile, "sub/data", None, b"a");
    run(AppendFile, "sub/data", None, b"b");
    run(ReadFile, "sub/data", None, b"");
    run(AtomicWriteFile, "sub/data", None, b"bytes");
    run(Chmod, "sub/data", None, b"384");
    run(Access, "sub/data", None, b"4");
    run(Stat, "sub/data", None, b"");
    run(Digest, "sub/data", None, b"SHA-512");
    run(CopyFile, "sub/data", Some("sub/tmp"), b"");
    run(Rename, "sub/tmp", Some("sub/copy"), b"");
    run(Symlink, "sub/link", None, b" data ");
    run(Realpath, "sub/link", None, b"");
    run(Lstat, "sub/link", None, b"");
    run(Readlink, "sub/link", None, b"");
    run(ReadDir, "sub", None, b"");
    run(Flock, "sub/data", None, b"10");
    println!(
        "{:?}",
        perform(Some(&locks), Unlock, "1".as_ref(), None, None)
    );
    run(Remove, "sub", None, b"");
    assert!(!dir.join("sub").exists());
}

fn nested(dir: &std::path::Path) {
    use std::sync::Arc;
    let input = dir.join("nested");
    std::fs::write(&input, b"abc").unwrap();
    let g = GrantSet::parse("fs.read doc:/1").unwrap();
    let root = Arc::new(std::fs::File::open(dir).unwrap());
    let saved = input.clone();
    let docs = move |_: &str, _| {
        let read = || perform(None, FsOp::ReadFile, &saved, None, None);
        assert!(read().is_err());
        let child =
            GrantSet::parse(&format!("fs.read {}", saved.parent().unwrap().display())).unwrap();
        run_with_limits(
            &child,
            None,
            None,
            ResultLimits { bytes: 17 },
            FsOp::ReadFile,
            saved.to_str().unwrap(),
            None,
            None,
        )
        .unwrap();
        assert!(read().is_err());
        DocumentLease::directory(root.clone(), "nested".into(), Arc::new(()))
    };
    let r = run_with_limits(
        &g,
        None,
        Some(&docs),
        ResultLimits { bytes: 16 },
        FsOp::ReadFile,
        "doc:/1/entry",
        None,
        None,
    );
    println!("nested limit refused {}", r.is_err());
    assert!(r.is_err());
    println!(
        "restored {:?}",
        perform(None, FsOp::ReadFile, &input, None, None).unwrap()
    );
    std::fs::remove_file(input).unwrap();
}

fn host_edges(dir: &std::path::Path) {
    use std::sync::Arc;
    for e in [
        std::io::Error::from_raw_os_error(13),
        std::io::Error::other("custom"),
    ] {
        let copy = copy_io_error(&e);
        println!("copy {:?} {:?} {}", copy.kind(), copy.raw_os_error(), copy);
    }
    let file = Arc::new(std::fs::File::open(dir).unwrap());
    let docs =
        move |_: &str, _| DocumentLease::directory(file.clone(), "docfile".into(), Arc::new(()));
    let g = GrantSet::parse("fs.write doc:/1").unwrap();
    for payload in [b"old", b"new"] {
        let result = run_document(
            &g,
            Some(&docs),
            FsOp::AtomicWriteFile,
            "doc:/1/entry",
            Some(payload),
        );
        println!("doc atomic {result:?}");
        assert_eq!(std::fs::read(dir.join("docfile")).unwrap(), payload);
    }
    let link = dir.join("alias");
    std::os::unix::fs::symlink("elsewhere", &link).unwrap();
    let g = GrantSet::parse(&format!("fs.read {}", link.display())).unwrap();
    let name = link.join("docfile");
    let result = open_read(&g, None, None, name.to_str().unwrap()).unwrap_err();
    println!(
        "link owner refusal {}",
        matches!(result, FsError::PermissionDenied(_))
    );
    for (root, alias) in [
        (dir.join("confined"), link.clone()),
        (link.clone(), link.clone()),
        (dir.join("confined"), dir.join("docfile")),
        (dir.join("confined"), dir.join("missing")),
    ] {
        let mut roots = FsRoots {
            known_folder: Some(Arc::new(move |_| Ok(alias.clone().into()))),
            ..Default::default()
        };
        let _guard = roots
            .guard_known_folders(&GrantSet::none(), &[], &[root])
            .unwrap();
        let found = roots.known_folder.as_ref().unwrap()("desktop");
        println!(
            "guard alias {:?}",
            found.map(|f| f.path == dir.join("elsewhere")).map_err(|e| (
                e.kind(),
                e.raw_os_error(),
                e.to_string().replace(dir.to_str().unwrap(), "<root>")
            ))
        );
    }
}

fn window_edges() {
    let edge = 1usize << 20;
    for n in [edge - 1, edge, edge + 1] {
        let path = "/".repeat(n);
        println!("root {n} {:?}", normalize(&path).unwrap());
    }
    for (a, b) in [
        ("/x/", "/../z"),
        ("/x/", "/./.."),
        ("/", "/../.."),
        ("x/", "/.."),
    ] {
        let path = format!("{a}{}{b}", "é".repeat(edge / 2));
        match normalize(&path) {
            Ok(p) => println!("window {p:?}"),
            Err(e) => {
                let message = e.message().unwrap();
                println!("window error {}", message.strip_suffix(&path).unwrap());
            }
        }
    }
}

fn same_file(dir: &std::path::Path, ctx: &FsContext) {
    let source = dir.join("same");
    std::fs::write(&source, b"preserve").unwrap();
    std::fs::hard_link(&source, dir.join("alias-copy")).unwrap();
    for target in [
        "app:/data/same",
        "app:/cache/alias-copy",
        "app:/tmp/another",
    ] {
        let r = run_with_context(ctx, FsOp::CopyFile, "app:/data/same", Some(target), None);
        println!(
            "copy identity {target} {r:?} {:?}",
            std::fs::read(&source).unwrap()
        );
    }
    let alias = "/nonexistent_audit_a/";
    let mut roots = FsRoots {
        known_folder: Some(std::sync::Arc::new(|_| {
            Ok(std::path::PathBuf::from("/").into())
        })),
        ..Default::default()
    };
    let _guard = roots
        .guard_known_folders(
            &GrantSet::none(),
            &[("desktop", "/nonexistent_audit_a".into())],
            &[alias.into()],
        )
        .unwrap();
    let resolver = roots.known_folder.as_ref().unwrap();
    for role in ["music", "desktop"] {
        println!(
            "guard {role} {:?}",
            resolver(role).err().and_then(|e| e.raw_os_error())
        );
    }
}

// Every operation on a path that normalizes to the root itself, as the
// operand and as the destination, under a native grant, home:/ and app:/.
fn granted_roots() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().join("g");
    std::fs::create_dir_all(root.join("d")).unwrap();
    std::fs::write(root.join("f"), b"x").unwrap();
    let root = root.to_str().unwrap().to_string();
    let grants = GrantSet::parse(&format!(
        "fs.read {root}\nfs.write {root}\nfs.read home:/g\nfs.write home:/g\nfs.read app:/\nfs.write app:/"
    ))
    .unwrap();
    let dirs = AppDirectories::new(&root, &root, &root).unwrap();
    let roots = FsRoots {
        home: Some(dir.path().to_path_buf()),
        ..FsRoots::default()
    };
    let ctx = FsContext {
        directories: Some(&dirs),
        roots: Some(&roots),
        ..FsContext::new(&grants)
    };
    use FsOp::*;
    let ops = [
        (ReadFile, &b""[..]), (WriteFile, b"y"), (AppendFile, b"y"), (AtomicWriteFile, b"y"),
        (ReadDir, b""), (Mkdir, b""), (Remove, b""), (Stat, b""), (Realpath, b""),
        (Lstat, b""), (Readlink, b""), (Access, b"r"), (Chmod, b"448"), (Symlink, b"t"),
        (Digest, b"sha256"), (Flock, b"0"), (Unlock, b"1"),
    ];
    let show = |r: Result<FsResult, FsError>| match r {
        Ok(FsResult::Stat(st)) => format!("stat {} {}", st.is_directory, st.is_file),
        Ok(FsResult::Text(s)) => format!("text {}", s.replace(&root, "ROOT")),
        Ok(other) => format!("{other:?}"),
        Err(e) => format!("{e:?}").replace(&root, "ROOT"),
    };
    let mut count = 0;
    for base in [root.as_str(), "home:/g", "app:/data"] {
        for tail in ["", "/", "/.", "/d/..", "/./d/../"] {
            let p = format!("{base}{tail}");
            for (op, data) in ops {
                let r = run_with_context(&ctx, op, &p, None, Some(data));
                println!("root {op:?} {} {}", p.replace(&root, "ROOT"), show(r));
                count += 1;
            }
            for op in [Rename, CopyFile] {
                let f = format!("{base}/f");
                let r = run_with_context(&ctx, op, &p, Some(&f), None);
                println!("root {op:?} {} -> f {}", p.replace(&root, "ROOT"), show(r));
                let r = run_with_context(&ctx, op, &f, Some(&p), None);
                println!("root {op:?} f -> {} {}", p.replace(&root, "ROOT"), show(r));
                count += 2;
            }
        }
    }
    println!("root cases {count}");
}
