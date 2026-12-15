use super::bytes;
use exact_fs::*;
use exact_grants::GrantSet;
use std::path::Path;
use std::sync::Arc;

pub fn cases() {
    publication();
    arguments();
    copies();
    for (i, s) in [
        "+2147483647\n",
        "599999",
        "600000",
        "600001",
        "2047",
        "2048",
        "4095",
        "4096",
        "0",
        "4294967296",
        "-1",
    ]
    .into_iter()
    .enumerate()
    {
        let mode = s
            .trim()
            .parse::<u32>()
            .map(|n| n & 0o7777)
            .unwrap_or(u32::MAX);
        let timeout = s.trim().parse::<u64>().unwrap_or(0).min(600_000);
        println!("pub fn test_efs_numeric_{i}() -> bool:\n\tfacets no_gc, fuel\n\tlet data={}\n\treturn efs_mode(data)=={mode} and efs_timeout(data)=={timeout}",bytes(s.as_bytes()));
    }
    for c in [0u8, 1, 7, 8, 9, 10, 11, 12, 13, 14, 31, 32, 34, 92, 127] {
        let v = [c];
        let n = serde_json::to_vec(std::str::from_utf8(&v).unwrap())
            .unwrap()
            .len();
        println!("pub fn test_efs_control_{c}() -> bool:\n\tfacets no_gc, fuel\n\treturn efs_quote_size({})=={n}",bytes(&v));
    }
    for (i, (a, b)) in [
        ("/a/", "/a"),
        ("/a//b", "/a/b"),
        ("/a/./b", "/a/b"),
        ("/nonexistent_audit_a/", "/nonexistent_audit_a"),
        ("/a/b", "/a/./b//c"),
        ("/a/b", "/a/bb"),
        ("/a", "/ab"),
        ("/", "a"),
        (".", "a"),
        ("./a", "././a"),
        ("a/../b", "b"),
        ("", "/a"),
        ("../a", "../a/b"),
        ("//a", "/a/."),
        ("././", "\0/\0.a//\0"),
        ("././", "./x"),
        ("./", "x"),
        ("..", "../x"),
    ]
    .into_iter()
    .enumerate()
    {
        let expected = Path::new(b).starts_with(a);
        println!("pub fn test_efs_components_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn (efs_protect(refused: 0,role: 1,links: 1,spelt: {},real: b\"/other\",prefix: {},actual: b\"/different\")==2)=={expected}",
            bytes(b.as_bytes()),bytes(a.as_bytes()));
        if i < 4 {
            let mut roots = FsRoots {
                known_folder: Some(Arc::new(|_| Ok(std::path::PathBuf::from("/").into()))),
                ..Default::default()
            };
            let _guard = roots
                .guard_known_folders(&GrantSet::none(), &[("desktop", b.into())], &[a.into()])
                .unwrap();
            let err = roots.known_folder.as_ref().unwrap()("desktop")
                .err()
                .unwrap();
            assert_eq!(err.raw_os_error(), Some(13), "{a:?} {b:?}");
        }
    }
}

fn publication() {
    use std::os::unix::ffi::OsStrExt;
    for (i, s) in [
        b"/./a".as_slice(),
        b"/.//a",
        b"/././a",
        b"/./\xff",
        b"./a",
        b"a/../b",
        b"//a",
        b"/a/..",
        b".",
        b"./.",
        b"/.",
    ]
    .into_iter()
    .enumerate()
    {
        let path = Path::new(std::ffi::OsStr::from_bytes(s));
        let parent = path.parent();
        let kind = if parent.is_none() {
            1
        } else if path.file_name().and_then(|n| n.to_str()).is_none() {
            2
        } else {
            0
        };
        println!("pub fn test_efs_parent_{i}() -> bool:\n\tfacets no_gc, fuel\n\tlet path={}\n\tvar span: FixedArray[u32,3]=fixed_new()\n\tif efs_publish_source(path:,edit span: span.as_mut_slice())!={kind}: return false",bytes(s));
        if let Some(p) = parent {
            println!(
                "\tif not gr_eq(a: path.take(span[0]),b: {}): return false",
                bytes(p.as_os_str().as_bytes())
            );
        }
        println!("\treturn true");
    }
}
fn arguments() {
    for (i, s) in [
        b"\xff".as_slice(),
        b"  \xff  ",
        b"sha256\xff",
        b"\xe1\x80",
        b"\xef\xbb\xbf42",
        b" \xf0\x90\x80",
        b"\xc2A\xc0\xbf",
        b"\xed\xa0\x80",
        b"\xe0\xa0\x80\n",
        b"\xf4\x8f\xbf\xbf",
        b"\xf4\x90\x80\x80",
        b"",
        b"  ",
    ]
    .into_iter()
    .enumerate()
    {
        let expected = String::from_utf8_lossy(s);
        println!("pub fn test_efs_lossy_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar decoded: FixedArray[u8,48]=fixed_new()\n\tlet span=efs_argument(s: {},edit dst: decoded.as_mut_slice())\n\treturn span!=efs_MAX and gr_eq(a: decoded.as_slice().take(as_u32(span>>32)).tail(as_u32(span)),b: {})",bytes(s),bytes(expected.trim().as_bytes()));
    }
}
fn copies() {
    let dir = tempfile::tempdir().unwrap();
    let dirs = AppDirectories::new(dir.path(), dir.path(), dir.path()).unwrap();
    let provider = |_: &str, _| Err(DocumentError::new(DocumentErrorKind::NotFound));
    for (i, (from, to, ctx, read, write)) in [
        ("/tmp/a", "app:/data/b", 0, true, true),
        ("/tmp/a", "app:/data/b", 0, false, false),
        ("doc:/a/b", "/tmp/out", 0, false, false),
        ("doc:/a/b", "/tmp/out", 0, true, true),
        ("doc:/a/b", "/tmp/out", 9, true, true),
        ("doc:/a/b", "desktop:/x", 9, true, false),
        ("doc:/a/b", "app:/data/b", 1, true, true),
        ("doc:/a/b", "app:/data/b", 9, true, false),
        ("doc:/a/b", "app:/bogus/b", 9, true, false),
        ("doc:/a/b", "app:/data/b", 9, true, true),
    ]
    .into_iter()
    .enumerate()
    {
        let mut lines = Vec::new();
        if read {
            lines.push(format!("fs.read {from}"));
        }
        if write {
            lines.push(format!("fs.write {to}"));
        }
        let g = GrantSet::parse(&lines.join("\n")).unwrap();
        let e = copy_document(
            &g,
            if ctx & 1 != 0 { Some(&dirs) } else { None },
            if ctx & 8 != 0 { Some(&provider) } else { None },
            from,
            to,
        )
        .err()
        .unwrap();
        let code = match &e {
            FsError::Denied {
                capability: "fs.read",
            } => 1,
            FsError::Denied {
                capability: "fs.write",
            } => 10,
            FsError::InvalidArgument(_) => 102,
            FsError::OutsideRoot(_) => 6,
            FsError::Unavailable(s) if s.starts_with("document ") => 103,
            FsError::Unavailable(_) => 7,
            FsError::NotFound(_) => 0,
            _ => panic!("{i} {e:?}"),
        };

        println!("pub fn test_efs_directcopy_{i}() -> bool:\n\tfacets no_gc, fuel\n\tlet p={}\n\tlet t={}\n\tlet code=efs_dispatch(op: 9,path: p,to: t,has: true,context: {ctx},rights: {},other: {},limit: 100,direct: true)\n\tif code!={code}: return false",bytes(from.as_bytes()),bytes(to.as_bytes()),read as u32,2*write as u32);
        if matches!(code, 6 | 7 | 102 | 103) {
            println!("\tvar dst: FixedArray[u8,120]=fixed_new()");
            if code >= 100 {
                println!("\tlet n=efs_guest(kind: code-100,path: p,edit dst: dst.as_mut_slice())");
            } else {
                println!("\tlet n=efs_dispatch_error(route: 2,status: code,op: 9,context: {ctx},path: p,to: t,has: true,direct: true,edit dst: dst.as_mut_slice())");
            }
            println!(
                "\treturn gr_eq(a: dst.as_slice().take(n),b: {})",
                bytes(e.message().unwrap().as_bytes())
            );
        } else {
            println!("\treturn true");
        }
    }
}
