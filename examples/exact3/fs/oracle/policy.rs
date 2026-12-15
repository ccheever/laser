use super::{bytes, OPS};
use exact_fs::{self as fs, *};
use exact_grants::{Grant, GrantSet};
use std::io::{Error, ErrorKind::*};
use std::sync::Arc;

fn status(e: FsError) -> u32 {
    match e {
        FsError::Denied {
            capability: "fs.read",
        } => 1,
        FsError::Denied { .. } => 10,
        FsError::NotFound(_) => 2,
        FsError::IsDirectory(_) => 3,
        FsError::PermissionDenied(_) => 4,
        FsError::Locked(_) => 5,
        FsError::OutsideRoot(_) => 6,
        FsError::Unavailable(s) if s.starts_with("document ") => 103,
        FsError::Unavailable(_) => 7,
        FsError::InvalidArgument(s) if s.starts_with("document ") => 102,
        FsError::InvalidArgument(_) => 8,
        FsError::Io(_) => 9,
    }
}
fn test(label: &str, body: &str) {
    println!("pub fn test_efs_{label}() -> bool:\n\tfacets no_gc, fuel\n\t{body}");
}

pub fn cases() {
    for (i, p) in [
        "/",
        "////",
        "/./one///two/../end",
        "/..",
        "/a/../../b",
        "/a/./..",
        "a",
        "/a\0b",
        "/é/📸",
        "",
    ]
    .iter()
    .enumerate()
    {
        let (code, text) = match normalize(p) {
            Ok(t) => (0, t.display().to_string()),
            Err(e) => (status(e), "".to_string()),
        };
        test(&format!("norm_{i}"),&format!("var dst: FixedArray[u8,64]=fixed_new()\n\tlet n=efs_normalize(s: {},edit dst: dst.as_mut_slice())\n\treturn n=={} and gr_eq(a: dst.as_slice().take(as_u32(n)),b: {})",bytes(p.as_bytes()), ((code as u64)<<32)+text.len() as u64,bytes(text.as_bytes())));
    }
    for (i, role) in [
        "desktop",
        "documents",
        "downloads",
        "music",
        "pictures",
        "videos",
        "screenshots",
        "video",
        "Desktop",
        "home",
        "",
    ]
    .iter()
    .enumerate()
    {
        let path = format!("{role}:/file");
        test(
            &format!("known_{i}"),
            &format!(
                "return (efs_known({})!=0)=={}",
                bytes(path.as_bytes()),
                is_known_folder(&path)
            ),
        );
    }
    for (i, k) in [
        NotFound,
        IsADirectory,
        PermissionDenied,
        WouldBlock,
        Unsupported,
        InvalidInput,
        NotADirectory,
        DirectoryNotEmpty,
        AlreadyExists,
        Other,
    ]
    .into_iter()
    .enumerate()
    {
        let e = FsError::from_io("fs", Error::from(k));
        let doc = DocumentError::from(Error::from(k));
        test(&format!("io_{i}"),&format!("return efs_io_error({0})=={1} and efs_document_error(kind: {0},detail: b\"\")=={2}",i+1,status(e),doc.kind as u32));
    }
    let quota = DocumentError::from(Error::other(RESULT_LIMIT));
    test(
        "quota",
        &format!(
            "return efs_document_error(kind: 10,detail: {})=={}",
            bytes(RESULT_LIMIT.as_bytes()),
            quota.kind as u32
        ),
    );
    let dir = tempfile::tempdir().unwrap();
    let f = Arc::new(std::fs::File::open(dir.path()).unwrap());
    for (i, p) in [
        "", ".", "..", "a", "x/./y", "a/b", "a//b", "a/", "b\\a", "a\0b", "é",
    ]
    .iter()
    .enumerate()
    {
        let arg = bytes(p.as_bytes());
        let root = DocumentLease::root(p.to_string(), Arc::new(())).is_ok();
        let directory = DocumentLease::directory(f.clone(), p.to_string(), Arc::new(())).is_ok();
        let file = DocumentLease::selected_file_named(
            f.clone(),
            "chosen".into(),
            p.to_string(),
            Arc::new(()),
        )
        .is_ok();
        test(&format!("lease_{i}"),&format!("return efs_lease(target: 0,relative: {arg},name: b\"\")=={root} and efs_lease(target: 1,relative: {arg},name: b\"\")=={directory} and efs_lease(target: 2,relative: b\"chosen\",name: {arg})=={file}"));
    }
    let g = GrantSet::parse("fs.read doc:/1\nfs.write doc:/1").unwrap();
    for (i, kind) in [
        DocumentErrorKind::NotFound,
        DocumentErrorKind::PermissionDenied,
        DocumentErrorKind::InvalidPath,
        DocumentErrorKind::Unsupported,
        DocumentErrorKind::IsDirectory,
        DocumentErrorKind::NotDirectory,
        DocumentErrorKind::DirectoryNotEmpty,
        DocumentErrorKind::AlreadyExists,
        DocumentErrorKind::ResultLimit,
        DocumentErrorKind::Io,
    ]
    .into_iter()
    .enumerate()
    {
        let p = "doc:/1/chosen";
        let e = run_document(
            &g,
            Some(&move |_, _| Err(DocumentError::new(kind))),
            FsOp::ReadFile,
            p,
            None,
        )
        .unwrap_err();
        let text = e.to_string();
        test(&format!("guest_{i}"),&format!("var buf: FixedArray[u8,128]=fixed_new()\n\tlet n=efs_guest(kind: {i},path: {},edit dst: buf.as_mut_slice())\n\treturn n=={} and gr_eq(a: buf.as_slice().take(n),b: {})",bytes(p.as_bytes()),text.len(),bytes(text.as_bytes())));
    }
    let dirs = AppDirectories::new(dir.path(), dir.path(), dir.path()).unwrap();
    let roots = FsRoots {
        home: Some(dir.path().into()),
        bundle: Some(dir.path().into()),
        known_folder: None,
    };
    let none = GrantSet::none();
    let ctx = FsContext {
        directories: Some(&dirs),
        roots: Some(&roots),
        ..FsContext::new(&none)
    };
    for (i, (p, op, to)) in [
        ("app:/data/../cache/secret", 0, None),
        ("app:/data/./file", 1, None),
        ("app:/bad/file", 7, None),
        ("app:/data/x", 9, None),
        ("home:/a", 0, None),
        ("bundle:/assets/ver", 1, None),
        ("home:/a", 8, Some("bundle:/b")),
        ("home:/../file", 7, None),
        ("home:/a", 9, Some("/a")),
        ("doc:/1/chosen", 0, None),
        ("doc:/1/chosen", 9, Some("app:/data/copied")),
        ("doc:/1/chosen", 8, Some("doc:/1/b")),
        ("music:/x", 1, None),
        ("1", 18, None),
    ]
    .into_iter()
    .enumerate()
    {
        let e = run_with_context(&ctx, OPS[op], p, to, None).unwrap_err();
        test(&format!("dispatch_{i}"),&format!("return efs_dispatch(op: {op},path: {},to: {},has: {},context: 7,rights: 0,other: 0,limit: 16777216,direct: false)=={}",bytes(p.as_bytes()),bytes(to.unwrap_or("").as_bytes()),to.is_some(),status(e)));
    }
    for (i, op) in OPS.iter().enumerate() {
        let e = fs::admit_fs(&none, *op, "/".as_ref(), Some("/".as_ref())).unwrap_err();
        test(
            &format!("admit_{i}"),
            &format!(
                "return efs_admit(op: {i},rights: 0,other: 0,has: true)=={}",
                status(e)
            ),
        );
    }
    let g =
        GrantSet::parse("fs.read app:/data\nfs.write app:/\nsqlite.open app:/data\nfs.read doc:/1")
            .unwrap();
    let mut rows = Vec::new();
    for grant in g.iter() {
        let (mask, p) = match grant {
            Grant::FsRead(p) => (1, p),
            Grant::FsWrite(p) => (2, p),
            Grant::SqliteOpen(p) => (4, p),
            _ => unreachable!(),
        };
        rows.push(mask);
        let prefix = p.to_string();
        rows.extend((prefix.len() as u32).to_le_bytes());
        rows.extend(prefix.as_bytes());
    }
    for (i, path) in [
        "app:/data",
        "app:/data/a",
        "app:/data2/b",
        "app:/../data",
        "doc:/1/chosen",
        "doc:/11/a",
        "doc:/1//b",
        "bundle:/a",
    ]
    .iter()
    .enumerate()
    {
        use exact_grants::Operation::*;
        let path = path.to_string();
        let m = g.permits(&FsRead { path: path.clone() }) as u32
            + 2 * g.permits(&FsWrite { path: path.clone() }) as u32
            + 4 * g.permits(&SqliteOpen { path: path.clone() }) as u32;
        test(&format!("permit_{i}"),&format!("var buf: FixedArray[u8,64]=fixed_new()\n\treturn efs_permit(rows: {},s: {},edit tmp: buf.as_mut_slice())=={m}",bytes(&rows),bytes(path.as_bytes())));
    }
}

pub fn direct() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("input");
    for i in [8, 9, 17, 18] {
        let error = fs::perform(None, OPS[i], &path, None, None).unwrap_err();
        let msg = bytes(error.to_string().as_bytes());
        let code = status(error) + 100;
        test(&format!("direct_{i}"),&format!("var buf: FixedArray[u8,80]=fixed_new()\n\tlet n=efs_perform_message(op: {i},parent: true,edit dst: buf.as_mut_slice())\n\treturn efs_perform(op: {i},has: false,locks: false,leaf: true,parent: true)=={code} and gr_eq(a: buf.as_slice().take(n),b: {msg})"));
    }
    let table = LockTable::new();
    for i in 0..15 {
        let FsResult::Text(id) = fs::perform(Some(&table), OPS[17], &path, None, None).unwrap()
        else {
            panic!()
        };
        test(&format!("handle_{i}"),&format!("var buf: FixedArray[u8,20]=fixed_new()\n\tlet n=efs_handle(id: {},edit dst: buf.as_mut_slice())\n\treturn gr_eq(a: buf.as_slice().take(n),b: {})",i+1,bytes(id.as_bytes())));
        table.unlock(&id).unwrap();
    }
    for (i, key) in ["1234", "bad"].iter().enumerate() {
        let text = table.unlock(key).unwrap_err();
        test(&format!("unlockmsg_{i}"),&format!("var buf: FixedArray[u8,80]=fixed_new()\n\tlet n=efs_unlock_error(reason: {i},id: {},edit dst: buf.as_mut_slice())\n\treturn gr_eq(a: buf.as_slice().take(n),b: {})",bytes(key.as_bytes()),bytes(text.as_bytes())));
    }
    use DocumentErrorKind::*;
    for (i, kind) in [
        NotFound,
        PermissionDenied,
        InvalidPath,
        Unsupported,
        IsDirectory,
        NotDirectory,
        DirectoryNotEmpty,
        AlreadyExists,
        ResultLimit,
        Io,
    ]
    .iter()
    .enumerate()
    {
        let text = DocumentError::new(*kind).to_string();
        test(&format!("displaydoc_{i}"),&format!("var buf: FixedArray[u8,48]=fixed_new()\n\tlet n=efs_document_display(kind: {i},edit dst: buf.as_mut_slice())\n\treturn gr_eq(a: buf.as_slice().take(n),b: {})",bytes(text.as_bytes())));
    }
    let g = GrantSet::parse("fs.read doc:/1\nfs.write doc:/1").unwrap();
    let root = Arc::new(std::fs::File::open(dir.path()).unwrap());
    let docs =
        move |_: &str, _| DocumentLease::directory(root.clone(), "input".into(), Arc::new(()));
    for i in 10..=18 {
        let value = run_document(&g, Some(&docs), OPS[i], "doc:/1/entry", None);
        let text = match value {
            Ok(FsResult::Text(s)) if i == 10 => {
                let relative = std::path::Path::new(&s)
                    .strip_prefix(dir.path())
                    .unwrap()
                    .to_str()
                    .unwrap();
                test("located",&format!("var buf: FixedArray[u8,80]=fixed_new()\n\tlet n=efs_located(dev: 1,ino: 3,held_dev: 1,held_ino: 3,base: b\"/\",relative: b\"input\",edit dst: buf.as_mut_slice())\n\treturn gr_eq(a: buf.as_slice().take(n),b: {})",bytes(format!("/{relative}").as_bytes())));
                22
            }
            Err(FsError::Io(e)) if e == "document EIO: doc:/1/entry" => 109,
            other => panic!("{i}: {other:?}"),
        };
        test(&format!("doc_action_{i}"),&format!("return efs_document(op: {i},target: 1,path: b\"doc:/1/entry\",relative: b\"input\",name: b\"\")=={text}"));
    }
}

pub fn lease_table() {
    let g = GrantSet::parse("fs.read doc:/1\nfs.write doc:/1").unwrap();
    let dir = tempfile::tempdir().unwrap();
    let file = Arc::new(std::fs::File::open(dir.path()).unwrap());
    std::fs::write(dir.path().join("chosen"), b"abc").unwrap();
    for (i, (tag, path, relative, name, op)) in [
        (0, "doc:/1", "entry", "", 4),
        (0, "doc:/1", "entry", "", 7),
        (0, "doc:/1", "entry", "", 1),
        (2, "doc:/1/alias", "chosen", "alias", 0),
        (2, "doc:/1/alias", "chosen", "alias", 4),
        (2, "doc:/1/alias", "chosen", "alias", 5),
        (2, "doc:/1/alias", "chosen", "alias", 6),
        (2, "doc:/1/wrong", "chosen", "alias", 0),
        (2, "doc:/1/alias/sub", "chosen", "alias", 0),
        (1, "doc:/1/dir", "", "", 1),
        (1, "doc:/1/dir", "", "", 6),
        (1, "doc:/1/dir", "chosen", "", 6),
        (1, "doc:/1/dir/file", "chosen", "", 10),
        (1, "doc:/1/dir/file", "chosen", "", 6),
    ]
    .into_iter()
    .enumerate()
    {
        use std::sync::atomic::{AtomicU32, Ordering};
        let access = Arc::new(AtomicU32::new(0));
        let (mode, f) = (access.clone(), file.clone());
        let provider = move |_: &str, a: DocumentAccess| {
            mode.store(a as u32 + 1, Ordering::SeqCst);
            match tag {
                0 => DocumentLease::root(relative.into(), Arc::new(())),
                1 => DocumentLease::directory(f.clone(), relative.into(), Arc::new(())),
                _ => DocumentLease::selected_file_named(
                    f.clone(),
                    relative.into(),
                    name.into(),
                    Arc::new(()),
                ),
            }
        };
        let answer = run_document(&g, Some(&provider), OPS[op], path, None);
        let action = match answer {
            Ok(FsResult::Names(names)) => {
                assert_eq!(names, ["entry"]);
                20
            }
            Ok(FsResult::Stat(st)) => {
                assert!(st.is_directory && st.size == 0);
                21
            }
            Ok(FsResult::Text(p)) => {
                assert_eq!(std::path::Path::new(&p), dir.path().join("chosen"));
                22
            }
            Ok(FsResult::Bytes(data)) => {
                assert_eq!(data, b"abc");
                0
            }
            Ok(FsResult::Done) => {
                assert!(!dir.path().join("chosen").exists());
                0
            }
            Err(FsError::PermissionDenied(_)) => 101,
            Err(FsError::IsDirectory(_)) => 104,
            Err(FsError::Io(e)) if e.contains("ENOTDIR") => 105,
            Err(FsError::Io(e)) if e.contains("EEXIST") => 107,
            other => panic!("{i}: {other:?}"),
        };
        test(&format!("leased_{i}"),&format!("var layout: FixedArray[u32,4]=fixed_new()\n\tvar storage: FixedArray[u8,64]=fixed_new()\n\tif not efs_lease_store(target: {tag},relative: {},name: {},edit layout: layout.as_mut_slice(),edit storage: storage.as_mut_slice()): return false\n\treturn efs_provider(op: {op},copy: false)=={} and efs_lease_request(op: {op},path: {},layout: layout.as_slice(),storage: storage.as_slice(),limit: 16777216)=={action}",bytes(relative.as_bytes()),bytes(name.as_bytes()),access.load(Ordering::SeqCst),bytes(path.as_bytes())));
    }
}
