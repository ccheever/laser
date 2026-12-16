pub(super) fn locations() {
    use exact_schema::PropId;
    use serde_json::json;
    use std::{ffi::OsStr, fs, os::unix::ffi::OsStrExt, os::unix::fs::symlink};
    let cwd = Path::new("paths");
    if let Some(task) = std::env::args().nth(1) {
        use std::hint::black_box;
        if task == "paths" || task == "lookup" {
            let loops = if task == "paths" { 8192 } else { 256 };
            let start = std::time::Instant::now();
            for _ in 0..loops {
                if task == "paths" {
                    let f = black_box("paths/./a//./b///.");
                    assert_eq!(black_box(rel_display(cwd, f)), "a//./b");
                } else {
                    let key = black_box("field_sizing");
                    assert!(black_box(style_id_by_key(key)).is_some());
                    assert!(black_box(prop_id_by_key(black_box("TESTID"))).is_some());
                }
            }
            println!("{} {loops}", start.elapsed().as_nanos());
            return;
        }
        #[cfg(typed)]
        {
            let mut seed = 0x1433c8ef9ddf8bbau64;
            let mut next = || {
                seed = seed
                    .wrapping_mul(6364136223846793005)
                    .wrapping_add(1442695040888963407);
                (seed >> 32) as usize
            };
            let mut build = || {
                let mut v = Vec::new();
                for _ in 0..next() % 14 {
                    let parts: &[&[u8]] = &[
                        b"",
                        b".",
                        b"..",
                        b"x",
                        b".abc",
                        b"a",
                        b"//",
                        b"../",
                        b"\xff",
                        b"b/",
                        b"a/z",
                        b"\xf0\x90",
                        b"/",
                        b"...",
                        b".",
                        b"/.",
                    ];
                    v.extend_from_slice(parts[next() % parts.len()]);
                    if next() % 3 == 0 {
                        v.push(b'/')
                    }
                }
                v
            };
            let mut matched = 0;
            let mut invalid = 0;
            let mut dst = [0; 512];
            for i in 0..1000000 {
                let raw = build();
                let base = build();
                let file = Path::new(OsStr::from_bytes(&raw));
                let dir = Path::new(OsStr::from_bytes(&base));
                let n = k::xcli_admit_display(&raw, b"", &base, 0, &mut dst).unwrap();
                match file.strip_prefix(dir) {
                    Ok(s) => {
                        matched += 1;
                        if s.to_str().is_none() {
                            invalid += 1
                        }
                        let expected = s.to_string_lossy();
                        assert_eq!(
                            n,
                            expected.len() as i64,
                            "{i} {file:?} - {dir:?} = {expected:?}"
                        );
                        assert_eq!(
                            &dst[..n as usize],
                            expected.as_bytes(),
                            "{i} {file:?} - {dir:?}"
                        );
                    }
                    Err(_) => assert_eq!(n, -3, "{i} {file:?} - {dir:?}"),
                }
            }
            println!(
                "{}",
                json!({"cases":1000000,"relative":matched,"lossy":invalid})
            );
            return;
        }
    }
    fs::create_dir_all(cwd.join("long/directory")).unwrap();
    fs::write(cwd.join("long/directory/child"), "a").unwrap();
    symlink("paths/long/directory", "alias").unwrap();
    for dir in [
        "", ".", "app", "app/", "app/.", "/", "/app", "app/..", "./app", "paths", "alias",
        "missing",
    ] {
        for path in [
            "",
            ".",
            "..",
            "/",
            "///",
            "/./",
            "app",
            "app/.",
            "app//.",
            "app/.//a//./b//.",
            "app/file",
            "apple",
            "app/../x",
            "app/..",
            "./app/foo",
            "/app/./foo",
            "///app//../x/.",
            "././x",
            "dir/../x",
            "a/é",
            "exact:source",
            "alias/child",
            "paths/long/directory/child",
            "alias",
            "alias/absent",
        ] {
            let direct = Path::new(path)
                .strip_prefix(dir)
                .ok()
                .map(|s| s.to_string_lossy());
            println!(
                "{}",
                json!(["path", dir, path, direct, rel_display(Path::new(dir), path)])
            );
        }
    }
    fs::remove_file("alias").unwrap();
    fs::remove_dir_all(cwd).unwrap();
    let mut keys = BTreeSet::new();
    for id in StyleId::ALL {
        let name = id.name();
        for k in [
            name.to_string(),
            name.trim_start_matches('-').into(),
            name.replace('-', "_"),
            name.trim_start_matches('-').replace('-', "_"),
            name.to_uppercase(),
        ] {
            keys.insert((true, k));
        }
    }
    for id in PropId::ALL {
        for k in [
            id.name().to_string(),
            id.name().to_ascii_uppercase(),
            id.name().to_ascii_lowercase(),
        ] {
            keys.insert((false, k));
        }
    }
    for name in [
        "",
        "-",
        "--",
        "a_b",
        "😀",
        "TESTID",
        "unknown",
        "-exact-control-size",
        "exact_control_size",
        "field_sizing",
    ] {
        for style in [false, true] {
            keys.insert((style, name.to_string()));
        }
    }
    for (style, name) in keys {
        let wire = if style {
            style_id_by_key(&name).map(|v| v as u16)
        } else {
            prop_id_by_key(&name)
        };
        println!("{}", json!(["key", name, style, wire]));
    }
    for src in ["", "aαβ\n🚀\n", "a\r\nb", "line\nlast"] {
        for (line, col, last) in [
            (0, 0, 0),
            (1, 1, 1),
            (1, 3, 5),
            (1, 3, 1),
            (1, 1, 99),
            (2, 2, 3),
            (3, 1, 2),
            (4, 2, 2),
        ] {
            let file = Path::new("paths/app.contract");
            let span = contract_syntax::Span::at(line, col, last, 0);
            #[cfg(typed)]
            let range = single_span(cwd, src, file, span);
            #[cfg(not(typed))]
            let range = span_to_range(cwd, &[(file, src)].into(), file, span);
            println!("{}", json!(["span", src, line, col, last, range]));
        }
    }
}

#[cfg(typed)]
fn single_span(
    cwd: &Path,
    source: &str,
    file: &Path,
    span: contract_syntax::Span,
) -> Option<(String, Range)> {
    let mut bytes = [0; 16];
    let n = k::xcli_admit_span(
        source.as_bytes(),
        span.line,
        span.col,
        span.end_col,
        &mut bytes,
    )
    .unwrap();
    if n == 0 {
        return None;
    }
    assert_eq!(n, 16);
    let mut r = Reader(&bytes);
    let label = rel_display(cwd, &file.to_string_lossy());
    let range = Range {
        file: label.clone(),
        start: r.num(),
        end: r.num(),
        line: r.num(),
        column: r.num(),
    };
    Some((label, range))
}
