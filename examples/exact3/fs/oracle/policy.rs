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
