// Access the unchanged private Unix module in an oracle-only executable.
// The adapter binary has neither this module nor the fallback implementation.
#[cfg(not(adapter))]
include!(env!("EFS_MODULES"));
#[cfg(adapter)]
use exact_fs::*;
use std::fs as disk;
#[cfg(not(adapter))]
fn fallback_cases() {
    use implementation::*;
    let g = exact_grants::GrantSet::default();
    let d = AppDirectories;
    let path = std::path::Path::new("");
    let file = disk::File::open(".").unwrap();
    let mut i = 0;
    let mut record = |doc: bool, msg: String| {
        let status = if doc { 5 } else { 7 };
        println!("pub fn test_efs_fallback_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar buf: FixedArray[u8,80]=fixed_new()\n\tif efs_fallback(item: 18,edit detail: buf.as_mut_slice())!=0: return false\n\tlet e=efs_fallback(item: {i},edit detail: buf.as_mut_slice())\n\treturn e=={status} and gr_eq(a: buf.as_slice().take({}),b: b{msg:?})",msg.len());
        i += 1;
    };
    macro_rules! fail {
        ($op:expr) => {
            match $op {
                Err(FsError::Unavailable(s)) => record(false, s),
                _ => panic!("expected unavailable"),
            }
        };
    }
    fail!(AppDirectories::new("", "", ""));
    fail!(AppDirectories::snapshot("", "", ""));
    fail!(d.run(&g, None, FsOp::ReadFile, "", None, None));
    fail!(d.copy_in::<()>(&g, "", || panic!("source")));
    fail!(d.prepare_atomic(&g, ""));
    fail!(d.open_file(&g, ""));
    fail!(d.read_capped(&g, "", 0));
    fail!(d.read_bounded(&g, "", 0, &|| panic!("poll")));
    fail!(d.stage(&g, ""));
    fail!(d.publish_file(&g, "", path));
    fail!(Staged.write_all(b""));
    fail!(Staged.publish_if(|| panic!("admit")));
    fail!(Staged.publish());
    fail!(AtomicTarget.extended("suffix").write(b""));
    fail!(resolve_sqlite(&g, None, ""));
    fail!(atomic_native(path, b""));
    for e in [
        document(&file, "", FsOp::ReadDir, None).unwrap_err(),
        document_file(&file, "").unwrap_err(),
    ] {
        assert_eq!(e.kind(), std::io::ErrorKind::Unsupported);
        record(true, e.to_string());
    }
}

fn main() {
    #[cfg(not(adapter))]
    fallback_cases();
    let root = tempfile::tempdir().unwrap();
    let path = root.path();
    disk::write(path.join("source"), b"second").unwrap();
    use FsOp::*;
    for (i, (op, part, source)) in [
        (Mkdir, "a/b", 0),
        (Mkdir, "a/b", 0),
        (WriteFile, "a/f", 0),
        (WriteFile, "a/f", 0),
        (CopyFile, "copy", 1),
        (CopyFile, "copy", 1),
        (CopyFile, "bad", 2),
        (AtomicWriteFile, "atom", 0),
        (AtomicWriteFile, "atom", 0),
    ]
    .into_iter()
    .enumerate()
    {
        let src = match source {
            1 => Some(disk::File::open(path.join("source")).unwrap()),
            2 => Some(disk::File::open(path).unwrap()),
            _ => None,
        };
        let dir = disk::File::open(path).unwrap();
        let data = if i % 2 == 0 {
            b"same".as_slice()
        } else {
            b"new".as_slice()
        };
        let existed = path.join(part).exists();
        #[cfg(not(adapter))]
        let result = app_fs::create_below(
            op,
            app_fs::Below {
                root: dir,
                parts: part.split('/').map(str::to_owned).collect(),
                name: "music",
            },
            src,
            data,
        );
        #[cfg(adapter)]
        let result = if op == Mkdir {
            let at = path.to_owned();
            let roots = FsRoots {
                known_folder: Some(std::sync::Arc::new(move |_| Ok(at.clone().into()))),
                ..Default::default()
            };
            let g = exact_grants::GrantSet::none();
            roots.create_known(
                &FsContext::new(&g),
                op,
                &format!("music:/{part}"),
                None,
                data,
            )
        } else {
            exact_fs::private_create(op, dir, part, src, data)
        };
        let ok = match result {
            Ok(FsResult::Done) => true,
            Err(FsError::Io(_)) => false,
            other => panic!("{other:?}"),
        };
        let to = path.join(part);
        let changed = if op == Mkdir {
            to.is_dir()
        } else {
            to.is_file()
        };
        let payload = disk::read(&to).unwrap_or_default();
        let clean = disk::read_dir(path).unwrap().all(|e| {
            !e.unwrap()
                .file_name()
                .to_string_lossy()
                .starts_with(".exact-")
        });
        assert!(clean);
        let kind = if source == 2 { 2 } else { source };
        println!("pub fn test_efs_create_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn efs_create_case(path: b\"{part}\",op: {},count: {},exists: {existed},kind: {kind},ok: {ok},present: {changed},bytes: {})",op as u32,part.split('/').count(),payload.len());
        println!("// Published bytes {payload:?}");
    }
}
