// units::toml_files and the unit name rule of read_declarations through
// the published load steps (shared/unit_load.lsrk). The host lists the
// visible paths, stats each entry K names and reads the files K keeps; K
// chooses the entries and their order, refuses, keeps and names.
fn lo_load_text(list: &[u64], text: &[u8], i: usize) -> String {
    let w = list[i];
    String::from_utf8(text[(w >> 32) as usize..][..(w & 0xffff_ffff) as usize].to_vec()).unwrap()
}

fn lo_load_refusal(code: u32, file: &str) -> String {
    let mut dst = vec![0u8; 128];
    loop {
        let n = super::lo_port::ffi::lo_units_load_message(code, file.as_bytes(), &mut dst).unwrap();
        assert_ne!(n, u32::MAX, "load message {code} for {file}");
        if n as usize <= dst.len() {
            return String::from_utf8(dst[..n as usize].to_vec()).unwrap();
        }
        dst.resize(n as usize, 0);
    }
}

fn lo_load_unit_id(file: &str) -> Result<&str, String> {
    let w = super::lo_port::ffi::lo_units_load_unit(file.as_bytes()).unwrap();
    if w == 0xffff_ffff {
        return Err(lo_load_refusal(3, file));
    }
    Ok(&file[(w >> 32) as usize..][..(w & 0xffff_ffff) as usize])
}

fn lo_load_toml_files(
    root: &Path,
    directory: &str,
    visible: &BTreeSet<String>,
) -> Result<Vec<String>, String> {
    #[cfg(any(test, debug_assertions))]
    if std::env::var("LOOP_UNIT_BYPASS").as_deref() == Ok("load") {
        return Ok(Vec::new());
    }
    let mut words = vec![visible.len() as u64];
    let mut text = Vec::new();
    for path in visible {
        words.push((text.len() as u64) << 32 | path.len() as u64);
        text.extend_from_slice(path.as_bytes());
    }
    let mut list = vec![0u64; 64];
    let n = loop {
        let n = super::lo_port::ffi::lo_units_load_entries(&words, &text, directory.as_bytes(), &mut list)
            .unwrap();
        assert_eq!(n >> 63, 0, "the visible listing was refused at word {}", n & 0xffff_ffff);
        if n as usize <= list.len() {
            break n as usize;
        }
        list.resize(n as usize, 0);
    };
    // Stat in K's order and stop at the first error other than NotFound,
    // as toml_files does; K then checks the entries before it.
    let mut kinds = Vec::with_capacity(n);
    let mut failure = None;
    for i in 0..n {
        let file = lo_load_text(&list, &text, i);
        kinds.push(match std::fs::symlink_metadata(root.join(&file)) {
            Ok(m) if m.file_type().is_file() => 1u8,
            Ok(m) if m.file_type().is_dir() => 2,
            Ok(_) => 3,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => 0,
            Err(e) => {
                failure = Some(format!("{file}: {e}"));
                break;
            }
        });
    }
    let m = kinds.len();
    let mut keep = vec![0u32; m];
    let k = super::lo_port::ffi::lo_units_load_keep(&list[..m], &text, directory.as_bytes(), &kinds, &mut keep)
        .unwrap();
    if k >> 63 == 1 {
        let code = ((k >> 32) & 0x7fff_ffff) as u32;
        assert!(code == 1 || code == 2, "an entry span outside the listing: {k:#x}");
        return Err(lo_load_refusal(code, &lo_load_text(&list, &text, (k & 0xffff_ffff) as usize)));
    }
    if let Some(error) = failure {
        return Err(error);
    }
    Ok(keep[..k as usize].iter().map(|&i| lo_load_text(&list, &text, i as usize)).collect())
}

// The stock name rule, kept beside the port for the contract.
#[cfg(test)]
fn lo_stock_unit_id(file: &str) -> Result<&str, String> {
    file_unit(file)
        .filter(|n| *n != "all" && n.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
            && n.split('-').all(|part| !part.is_empty()
                && part.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())))
        .ok_or_else(|| format!("{file}: choose a unit name matching [a-z][a-z0-9]*(-[a-z0-9]+)* other than all"))
}

// The port against the stock listing on the real declarations and on a
// scratch tree of files, directories, a link and missing entries, then
// the name rule and the disappeared message.
#[cfg(test)]
fn lo_load_contract() {
    let real = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let (visible, _) = declaration_paths(&real, None).unwrap();
    for dir in ["loop/tables/units", "copied"] {
        let port = lo_load_toml_files(&real, dir, &visible);
        assert!(port.as_ref().is_ok_and(|files| dir != "loop/tables/units" || files.len() > 100), "{dir}: {port:?}");
        assert_eq!(port, lo_stock_toml_files(&real, dir, &visible), "{dir}");
    }
    let root = std::env::temp_dir().join(format!("lo-load-contract-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let units = root.join("loop/tables/units");
    std::fs::create_dir_all(units.join("a")).unwrap();
    std::fs::create_dir_all(root.join("copied/sub.toml")).unwrap();
    for file in ["loop/tables/units/a.toml", "loop/tables/units/b.toml", "loop/tables/units/z", "copied/x.toml"] {
        std::fs::write(root.join(file), "check = \"x\"\n").unwrap();
    }
    std::os::unix::fs::symlink("a.toml", units.join("l.toml")).unwrap();
    let listing = |paths: &[&str]| paths.iter().map(|p| p.to_string()).collect::<BTreeSet<String>>();
    let cases = [
        listing(&["loop/tables/units/a.toml", "loop/tables/units/a/b.toml", "loop/tables/units/b.toml", "loop/tables/units/z"]),
        listing(&["loop/tables/units", "loop/tables/units/a.toml", "loop/tables/units/gone.toml"]),
        listing(&["loop/tables/units/a/x", "loop/tables/units/b.toml"]),
        listing(&["loop/tables/units/l.toml", "loop/tables/units/a.toml"]),
        listing(&["loop/tables/units-old/q.toml", "loop/tables/units/b.toml", "copied/x.toml", "copied/sub.toml/y"]),
        listing(&["copied", "copied/x.toml", "copied/sub.toml/y", "copied/gone.toml"]),
        listing(&[]),
    ];
    for visible in &cases {
        for dir in ["loop/tables/units", "copied", "loop/tables/units/a"] {
            assert_eq!(lo_load_toml_files(&root, dir, visible), lo_stock_toml_files(&root, dir, visible), "{dir} {visible:?}");
        }
    }
    // A declaration root that is a file.
    std::fs::remove_dir_all(root.join("copied")).unwrap();
    std::fs::write(root.join("copied"), "").unwrap();
    let visible = listing(&["copied"]);
    let port = lo_load_toml_files(&root, "copied", &visible);
    assert_eq!(port, Err("copied: replace it with a declaration directory".to_string()));
    assert_eq!(port, lo_stock_toml_files(&root, "copied", &visible));
    let _ = std::fs::remove_dir_all(&root);
    let names = [
        "loop/tables/units/a.toml", "loop/tables/units/ab-c9-0.toml", "loop/tables/units/all.toml",
        "loop/tables/units/alll.toml", "loop/tables/units/A.toml", "loop/tables/units/9a.toml",
        "loop/tables/units/a-.toml", "loop/tables/units/-a.toml", "loop/tables/units/a--b.toml",
        "loop/tables/units/a_b.toml", "loop/tables/units/.toml", "loop/tables/units/a/b.toml",
        "loop/tables/units/a.tom", "copied/a.toml", "loop/tables/units/é.toml",
    ];
    let listed: Vec<String> = declaration_paths(&real, None).unwrap().0.into_iter().collect();
    for file in names.iter().copied().chain(listed.iter().map(String::as_str)) {
        assert_eq!(lo_load_unit_id(file), lo_stock_unit_id(file), "{file}");
    }
    assert_eq!(lo_load_refusal(4, "loop/tables/units/a.toml"), "loop/tables/units/a.toml: disappeared");
}
