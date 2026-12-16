// Deterministic in-process differential for the private parser and the native ABI.
mod origins {
    include!("abi/origins.rs");
}
mod map {
    include!("abi/sourcemap.rs");
}
mod paths {
    include!("abi/policy.rs");
}
mod env {
    include!("abi/define.rs");
}

fn next(seed: &mut u64) -> usize {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*seed >> 32) as usize
}
fn main() {
    let mut seed = 0x54534255;
    let mut decoded = [0; 256];
    let mut names = [0; 256];
    let mut public = [0; 2048];
    let mut rendered = [0; 2048];
    let mut tmp = [0; 512];
    let mut mappings = [0; 512];
    let mut sources = [0; 128];
    let mut files = [0; 128];
    let mut rows = [0; 15];
    let lines = ["x\n", " \n", "y"];
    let inputs = ["app.ts", "node_modules/pkg/a"];
    let paths = inputs.concat();
    let ends = [6, paths.len() as u32];
    let chars = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/!?\t";
    let path_parts = [
        "",
        "a",
        ".",
        "..",
        "@org",
        "app.ts",
        "node_modules",
        "app.bundle.",
        "a?b#c",
        "é",
        "__exact_",
        ".git",
        "💡",
        "@",
        "a.ts",
        "x/",
        "*",
        "\0",
    ];
    let maps = [
        "",
        "A",
        "B",
        "AAAA",
        "ACAA",
        "ADAA",
        "AACA",
        "AAAAA",
        "AAAAAC",
        "AAAAC",
        "AA+/////HA",
        "AAAggggggI",
        "g",
        "!",
        "gggggggA",
        "C",
    ];
    for i in 0..1_000_000 {
        let mut text = String::new();
        for _ in 0..next(&mut seed) % 13 {
            text.push(chars[next(&mut seed) % chars.len()] as char);
        }
        let val = match i % 6 {
            0 => 0,
            1 => u32::MAX as i64 - 1,
            2 => i64::MIN,
            3 => i64::MAX,
            _ => (next(&mut seed) % 512) as i64,
        };
        let mut gold = [val; 5];
        let mut actual = gold;
        let expected = decode_segment(&text, &mut gold).unwrap_or(0) as u32;
        let got = origins::ffi::ts_decode(text.as_bytes(), &mut actual).unwrap();
        assert_eq!(
            (got, actual),
            (expected, gold),
            "segment {i} {text:?} {val}"
        );
        text.clear();
        for j in 0..next(&mut seed) % 8 {
            if j != 0 {
                text.push('/')
            }
            text.push_str(path_parts[next(&mut seed) % path_parts.len()]);
        }
        let bytes = text.as_bytes();
        let n = paths::ffi::ts_normalize(bytes, &mut decoded).unwrap();
        let path = Path::new(&text);
        assert_eq!(
            (n >= 0).then(|| Path::new(std::str::from_utf8(&decoded[..n as usize]).unwrap())),
            normalize_relative(path).as_deref(),
            "path {i} {text:?}"
        );
        let valid = path.extension().is_some_and(|ext| ext == "ts")
            && path.components().all(|c| matches!(c, Component::Normal(_)))
            && !matches!(text.as_str(), "app.contract.d.ts" | "__exact_check.ts");
        assert_eq!(
            paths::ffi::ts_normal(bytes, true).unwrap(),
            valid,
            "collected {i} {text:?}"
        );
        let n = paths::ffi::ts_types(bytes, &mut names).unwrap();
        assert_eq!(
            &names[..n as usize],
            types_package_name(&text).as_bytes(),
            "types {i} {text:?}"
        );
        assert_eq!(
            paths::ffi::ts_split(bytes).unwrap() as usize,
            split_package_specifier(&text).0.len(),
            "spec {i} {text:?}"
        );
        assert_eq!(
            paths::ffi::ts_strip(bytes).unwrap() as usize,
            strip_query_and_fragment(&text).len()
        );
        let col = next(&mut seed) % 50;
        assert_eq!(
            paths::ffi::ts_column(bytes, col as u32).unwrap(),
            byte_column(&text, col as u32),
            "col {i} {text:?}"
        );
        let key = if i % 3 == 0 {
            &text[..]
        } else {
            ["A", "_9", "process", "NODE_ENV", "0", "Key"][next(&mut seed) % 6]
        };
        let mut env = exact_js_ts_build::PublicEnv::new();
        let res = env.insert(key, &text);
        let got = env::ffi::ts_insert(&[], key.as_bytes(), bytes, &mut public).unwrap();
        assert_eq!(got >= 0, res.is_ok(), "key {i} {text:?}");
        if got >= 0 {
            let n = env::ffi::ts_define(&public[..got as usize], false, &mut rendered).unwrap();
            let gold = exact_js_ts_build::define_args(exact_js_ts_build::BuildMode::Release, &env);
            assert_eq!(
                &rendered[..n as usize],
                gold.join("\0").as_bytes(),
                "value {i} {text:?}"
            );
        }
        text.clear();
        for j in 0..next(&mut seed) % 7 {
            if j != 0 {
                text.push(if next(&mut seed) % 2 == 0 { ';' } else { ',' })
            }
            text.push_str(maps[next(&mut seed) % maps.len()]);
        }
        let extra = match next(&mut seed) % 13 {
            0 => ",\"version\":3",
            1 => ",\"other\":[{\"a\":null}]",
            2 => ",\"names\":null",
            3 => ",\"names\":[\"x\"]",
            4 => ",\"other\":1e500",
            _ => "",
        };
        let mut raw=format!("{{\"version\":3,\"sources\":[\"app.ts\",\"node_modules/pkg/a\"],\"mappings\":\"{text}\"{extra}}}");
        if i % 7 == 0 {
            raw.truncate(next(&mut seed) % raw.len());
        }
        let gold = decode_line_origins(&raw, &lines, &inputs);
        let ok = map::ffi::ts_map(
            raw.as_bytes(),
            b"x\n \ny",
            paths.as_bytes(),
            &ends,
            &mut tmp,
            &mut mappings,
            &mut sources,
            &mut files,
            &mut rows,
        )
        .unwrap();
        assert_eq!(ok, gold.is_ok(), "map {i} {raw:?}");
        if let Ok((origins, locs)) = gold {
            for j in 0..3 {
                let mut expected = [0; 4];
                expected[0] = (origins[j] == ModuleOrigin::NodeModules) as u32;
                if let Some(l) = &locs[j] {
                    expected[1] = if l.file == Path::new(inputs[0]) { 1 } else { 2 };
                    expected[2] = l.line;
                    expected[3] = l.col;
                }
                assert_eq!(
                    &rows[j * 5 + 1..j * 5 + 5],
                    &expected,
                    "map row {i} {raw:?}"
                );
            }
        }
        if i == 999999 {
            println!("{}", i + 1)
        }
    }
}
