use super::bytes;
use exact_fs::*;
use exact_grants::GrantSet;
use std::{fs, sync::Arc};
pub fn cases() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path();
    let mut roots = FsRoots {
        known_folder: Some(Arc::new(|role| {
            Ok(std::path::PathBuf::from("/base").join(role).into())
        })),
        ..FsRoots::default()
    };
    for (i, p) in [
        "music:/",
        "videos:/a/b",
        "pictures:/a//b/",
        "downloads:/..",
        "desktop:/./x",
        "videos:/../x",
        "music:/a\0b",
        "invalid:/",
    ]
    .iter()
    .enumerate()
    {
        let result = roots.resolve_known_folder(p);
        println!(
            "pub fn test_efs_resolve_{i}() -> bool:
\tfacets no_gc, fuel
\tvar dst: FixedArray[u8,80]=fixed_new()
\tlet n=efs_resolve(s: {},edit dst: dst.as_mut_slice())",
            bytes(p.as_bytes())
        );
        match result {
            Err(FsError::OutsideRoot(_)) => println!("\treturn (n>>56)==6"),
            Err(FsError::InvalidArgument(_)) => println!("\treturn (n>>56)==8"),
            Ok(path) => {
                let (role, _) = p.split_once(':').unwrap();
                let rel = path
                    .strip_prefix(format!("/base/{role}"))
                    .unwrap()
                    .as_os_str()
                    .as_encoded_bytes();
                println!("\treturn (n>>32)=={} and as_u32(n)=={} and gr_eq(a: dst.as_slice().take(as_u32(n)),b: {})",role.len(),rel.len(),bytes(rel));
            }
            Err(e) => panic!("{e}"),
        }
    }
    let settings = dir.join("settings");
    fs::write(&settings, b"x").unwrap();
    fs::hard_link(&settings, dir.join("alias")).unwrap();
    let _guard = roots
        .guard_known_folders(&GrantSet::none(), &[("desktop", settings)], &[])
        .unwrap();
    fs::remove_file(dir.join("alias")).unwrap();
    let refused = matches!(
        roots.resolve_known_folder("desktop:/"),
        Err(FsError::PermissionDenied(_))
    );
    println!("pub fn test_efs_guard() -> bool:
\tfacets no_gc, fuel
\tlet first=efs_protect(refused: 0,role: 1,links: 2,spelt: b\"\",real: b\"\",prefix: b\"a\",actual: b\"a\")
\tlet later=efs_protect(refused: first,role: 1,links: 1,spelt: b\"\",real: b\"\",prefix: b\"a\",actual: b\"a\")
\treturn (efs_guard_disposition(refused: later,role: b\"desktop\",held: false)==4)=={refused}");
    let dirs = AppDirectories::new(dir, dir, dir).unwrap();
    let g = GrantSet::parse("fs.read app:/\nfs.write app:/").unwrap();
    let p = "app:/data/out";
    for (i, (a, b)) in [(false, true), (true, false)].into_iter().enumerate() {
        let from = dir.join("from");
        let target = dir.join("out");
        if a {
            fs::create_dir(&target).unwrap()
        }
        if b {
            fs::create_dir(&from).unwrap()
        }
        let e = dirs.publish_file(&g, p, &from).unwrap_err().to_string();
        let event = if a { 1 } else { 3 };
        println!(
            "pub fn test_efs_refusal_{i}() -> bool:
\tfacets no_gc, fuel
\tvar dst: FixedArray[u8,80]=fixed_new()
\tlet n=efs_publish_message(event: {event},reason: 0,edit dst: dst.as_mut_slice())
\treturn n=={} and gr_eq(a: dst.as_slice().take(n),b: {})",
            e.len(),
            bytes(e.as_bytes())
        );
        if a {
            fs::remove_dir(&target).unwrap()
        }
        if b {
            fs::remove_dir(&from).unwrap()
        }
    }
    fs::create_dir(dir.join("list")).unwrap();
    let mut offsets = vec![0];
    let mut blob = String::new();
    for s in ["z", "é", "a\"", "bb", "a", "a\n"] {
        fs::write(dir.join("list").join(s), b"x").unwrap();
        blob.push_str(s);
        offsets.push(blob.len());
    }
    let FsResult::Names(names) =
        run(&g, Some(&dirs), FsOp::ReadDir, "app:/data/list", None, None).unwrap()
    else {
        panic!()
    };
    println!(
        "pub fn test_efs_sort() -> bool:
\tfacets no_gc, fuel
\tvar order: FixedArray[u32,6]=fixed_new()
\tvar starts: FixedArray[u32,7]=fixed_new()
\tlet blob={}",
        bytes(blob.as_bytes())
    );
    println!("\tvar packed: FixedArray[u8,64]=fixed_new()\n\tvar charge: u64=0");
    for (i, pair) in offsets.windows(2).enumerate() {
        println!("\tcharge=efs_append_name(edit starts: starts.as_mut_slice(),edit data: packed.as_mut_slice(),i: {i},used: charge,limit: 100,name: {})\n\tif starts[{}]!={}: return false",bytes(&blob.as_bytes()[pair[0]..pair[1]]),i+1,pair[1]);
    }
    println!("\tif not gr_eq(a: packed.as_slice().take(starts[6]),b: blob): return false");
    println!("\tif not efs_sort_names(edit order: order.as_mut_slice(),starts: starts.as_slice(),data: blob): return false");
    for (i, s) in names.iter().enumerate() {
        println!("\tif not gr_eq(a: blob.take(starts[order[{i}]+1]).tail(starts[order[{i}]]),b: {}): return false",bytes(s.as_bytes()));
    }
    println!("\treturn true");
    for cap in [16, 27, 28, 29, 30, 31, 32] {
        let ok = run_with_limits(
            &g,
            Some(&dirs),
            None,
            ResultLimits { bytes: cap },
            FsOp::ReadDir,
            "app:/data/list",
            None,
            None,
        )
        .is_ok();
        println!("pub fn test_efs_names_{cap}() -> bool:\n\tfacets no_gc, fuel\n\tvar used: u64=0");
        for s in &names {
            println!(
                "\tused=efs_name_budget(used:,limit: {cap},s: {})",
                bytes(s.as_bytes())
            );
        }
        println!("\treturn (used!=efs_MAX)=={ok}");
    }
    for i in 0..2 {
        let r = run(&g, Some(&dirs), FsOp::Remove, "app:/data/list", None, None);
        let ok = r.is_ok() && !dir.join("list").exists();
        println!("pub fn test_efs_tree_{i}() -> bool:\n\tfacets no_gc, fuel\n\treturn efs_tree_case(count: {},missing: {})=={ok}",names.len(),i!=0);
    }
}

pub fn publication() {
    use std::{os::unix::ffi::OsStrExt, path::Path};
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path();
    let d = AppDirectories::new(dir, dir, dir).unwrap();
    let g = GrantSet::parse("fs.write app:/data").unwrap();
    for (i, raw) in [b"/".as_slice(), b"/..", b"/\xff", b""]
        .into_iter()
        .enumerate()
    {
        let src = Path::new(std::ffi::OsStr::from_bytes(raw));
        let message = d
            .publish_file(&g, "app:/data/out", src)
            .unwrap_err()
            .to_string();
        println!("pub fn test_efs_source_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar span: FixedArray[u32,3]=fixed_new()\n\tvar buf: FixedArray[u8,80]=fixed_new()\n\tlet reason=efs_publish_source(path: {},edit span: span.as_mut_slice())\n\tlet n=efs_publish_diagnostic(action: 15+reason,edit dst: buf.as_mut_slice())\n\treturn gr_eq(a: buf.as_slice().take(n),b: {})",bytes(raw),bytes(message.as_bytes()));
    }
    for (i, raw) in ["/base//file", "one", "/dir/é/./", "/a/./b", "/x"]
        .iter()
        .enumerate()
    {
        let p = Path::new(raw);
        let name = p.file_name().unwrap().as_bytes();
        println!("pub fn test_efs_span_{i}() -> bool:\n\tfacets no_gc, fuel\n\tlet path={}\n\tvar span: FixedArray[u32,3]=fixed_new()\n\tif efs_publish_source(path:,edit span: span.as_mut_slice())!=0: return false\n\treturn gr_eq(a: path.take(span[2]).tail(span[1]),b: {}) and gr_eq(a: path.take(span[0]),b: {})",bytes(raw.as_bytes()),bytes(name),bytes(p.parent().unwrap().as_os_str().as_bytes()));
    }
}

pub fn guard_rows() {
    let temp = tempfile::tempdir().unwrap();
    let dir = temp.path().to_owned();
    let base = dir.clone();
    let mut roots = FsRoots {
        known_folder: Some(Arc::new(move |_| Ok(base.clone().into()))),
        ..FsRoots::default()
    };
    let guard = roots
        .guard_known_folders(&GrantSet::none(), &[], &[dir.join("a")])
        .unwrap();
    let rows = [
        ("videos", "b"),
        ("music", "a/settings"),
        ("videos", "b"),
        ("desktop", "ab"),
        ("pictures", "c"),
    ];
    let entries: Vec<_> = rows.iter().map(|(r, p)| (*r, dir.join(p))).collect();
    guard.protect(&GrantSet::none(), &entries, &[]);
    fs::write(dir.join("c"), b"ok").unwrap();
    fs::hard_link(dir.join("c"), dir.join("other")).unwrap();
    let refused: Vec<_> = ["music", "videos", "desktop", "pictures"]
        .iter()
        .map(|name| {
            matches!(
                roots.resolve_known_folder(&format!("{name}:/")),
                Err(FsError::PermissionDenied(_))
            )
        })
        .collect();
    println!("pub fn test_efs_rows() -> bool:\n\tfacets no_gc, fuel\n\tvar rows: FixedArray[u32,18]=fixed_new()\n\tvar text: FixedArray[u8,80]=fixed_new()");
    for (i, (role, path)) in rows.iter().enumerate() {
        let links = if *role == "pictures" { 2 } else { 1 };
        println!("\tlet at{i}=efs_guard_insert(edit rows: rows.as_mut_slice(),edit text: text.as_mut_slice(),role: b\"{role}\",path: b\"/{path}\")\n\tif not efs_guard_check(edit rows: rows.as_mut_slice(),at: at{i},links: {links},spelt: b\"/{path}\",real: b\"\",prefix: b\"/a\",actual: b\"/a\"): return false");
    }
    for (i, key) in ["music", "videos", "desktop", "pictures"]
        .iter()
        .enumerate()
    {
        println!("\tif (efs_guard_lookup(rows: rows.as_slice(),text: text.as_slice(),role: b\"{key}\")==4)!={}: return false",refused[i]);
    }
    println!("\treturn rows[0]==4");
}

pub fn unix_cases() {
    let dir = tempfile::tempdir().unwrap();
    let d = AppDirectories::new(dir.path(), dir.path(), dir.path()).unwrap();
    let g = GrantSet::parse("fs.write app:/").unwrap();
    for (i, p) in [
        "/native",
        "app:/unknown/test",
        "app:/tmp/../x",
        "app:/data/x\0",
    ]
    .iter()
    .enumerate()
    {
        let detail = d.prepare_atomic(&g, p).err().unwrap().to_string();
        println!("pub fn test_efs_unix_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8,80]=fixed_new()\n\tlet n=efs_app_error(path: {},edit dst: dst.as_mut_slice())\n\treturn gr_eq(a: dst.as_slice().take(n),b: {})",bytes(p.as_bytes()),bytes(detail.as_bytes()));
    }
}

pub fn native_cases() {
    let dir = tempfile::tempdir().unwrap();
    let base = dir.path().to_str().unwrap();
    for (i, p) in ["/../x", "relative"].iter().enumerate() {
        let detail = normalize(p).unwrap_err().to_string();
        let code = if i == 0 { 6 } else { 8 };
        println!("pub fn test_efs_path_error_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8,80]=fixed_new()\n\tlet n=efs_path_error(code: {code},path: {},edit dst: dst.as_mut_slice())\n\treturn gr_eq(a: dst.as_slice().take(n),b: {})",bytes(p.as_bytes()),bytes(detail.as_bytes()));
    }
    for (i, name) in ["file", "with space"].iter().enumerate() {
        let file = format!("{base}/{name}");
        fs::write(&file, b"x").unwrap();
        let g = GrantSet::parse(&format!("fs.read \"{file}\"")).unwrap();
        let detail = run(&g, None, FsOp::ReadFile, &file, None, None)
            .unwrap_err()
            .to_string()
            .replace(base, "/d");
        println!("pub fn test_efs_line_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8,768]=fixed_new()\n\tvar state: FixedArray[u32,2]=fixed_new()\n\tlet action=efs_link_step(edit state: state.as_mut_slice(),target: b\"\",rest: b\"\",notdir: true,regular: true,refused: false)\n\tlet path={}\n\tlet n=efs_line_error(action:,family: 1,path:,line: path,file: path,protected: false,edit dst: dst.as_mut_slice())\n\treturn action==4 and gr_eq(a: dst.as_slice().take(n),b: {})",bytes(format!("/d/{name}").as_bytes()),bytes(detail.as_bytes()));
    }
    let g = GrantSet::parse(&format!("fs.read {base}")).unwrap();
    for cap in [16, 17, 20, 21] {
        let ok = run_with_limits(
            &g,
            None,
            None,
            ResultLimits { bytes: cap },
            FsOp::ReadFile,
            &format!("{base}/file"),
            None,
            None,
        )
        .is_ok();
        println!("pub fn test_efs_finish_{cap}() -> bool:\n\tfacets no_gc, fuel\n\treturn (efs_finish(tag: 1,n: 1,limit: {cap})==0)=={ok}");
    }
}

pub fn routing() {
    use FsOp::*;
    let g = GrantSet::none();
    let roots = FsRoots {
        home: Some("/".into()),
        bundle: Some("/".into()),
        known_folder: None,
    };
    for (i, (op, p, to, configured)) in [
        (ReadFile, "music:/file", None, false),
        (CopyFile, "doc:/1/x", Some("doc:/1/y"), false),
        (ReadFile, "app:/data/f", None, false),
        (Unlock, "1", None, false),
        (ReadFile, "home:/f", None, false),
        (ReadFile, "bundle:/f", None, false),
        (WriteFile, "bundle:/f", None, true),
        (Rename, "home:/x", Some("bundle:/y"), true),
        (CopyFile, "home:/x", Some("/y"), false),
        (ReadFile, "home:/../file", None, true),
        (CopyFile, "/x", None, false),
    ]
    .into_iter()
    .enumerate()
    {
        let ctx = FsContext {
            roots: configured.then_some(&roots),
            ..FsContext::new(&g)
        };
        let detail = run_with_context(&ctx, op, p, to, None)
            .unwrap_err()
            .to_string();
        let context = if configured { 6 } else { 0 };
        println!("pub fn test_efs_routing_{i}() -> bool:\n\tfacets no_gc, fuel\n\tvar dst: FixedArray[u8,128]=fixed_new()\n\tlet path={}\n\tlet to={}\n\tlet has={}\n\tlet op: u32={}\n\tlet route=efs_route(op:,a: efs_namespace(path),b: efs_namespace(to),direct: false)\n\tlet status=efs_dispatch(op:,path:,to:,has:,context: {context},rights: 0,other: 0,limit: 100,direct: false)\n\tlet n=efs_dispatch_error(route:,status:,op:,context: {context},path:,to:,has:,direct: false,edit dst: dst.as_mut_slice())\n\treturn status!=0 and gr_eq(a: dst.as_slice().take(n),b: {})",bytes(p.as_bytes()),bytes(to.unwrap_or("").as_bytes()),to.is_some(),op as u32,bytes(detail.as_bytes()));
    }
}
