fn generate(n: usize) {
    let own = owners::Owners::parse(DOC).unwrap();
    let stock = original();
    let new = DOC.replace("one", "three");
    let merged = owners::Owners::parse(&new).unwrap();
    let other = stock_owners::Owners::parse(&new).unwrap();
    let mut seed = 0x771b4de3u32;
    let (mut misses, mut shared, mut refused, mut callbacks) = (0, 0, 0, 0);
    let mut total = 0;
    for i in 0..n {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = seed as usize;
        let suffix = char::from_u32((x % 256) as u32).unwrap();
        let prefix = ["leaf", "leaf/n", "leafy", "", "leaf/nested", "a/é"][x % 6];
        let path = if i % 32768 == 0 {
            "z".repeat(65536)
        } else {
            format!("{prefix}/{seed}{suffix}")
        };
        let expect = stock.row(&path).map(|r| (&*r.path, &*r.owner, r.prose));
        let got = own.row(&path).map(|r| (r.path, r.owner, r.prose));
        assert_eq!(got, expect, "row {path:?}");
        misses += usize::from(expect.is_err());
        let keys = [&*path, "leaf", prefix, "unowned", &*path];
        assert_eq!(
            own.coverage(keys),
            stock.coverage(keys),
            "coverage {keys:?}"
        );
        let file = match (x / 256) % 7 {
            0 => format!("loop/tables/units/{seed}.toml"),
            1 => format!("loop/tables/units/{seed}/a.toml"),
            2 => "owners.toml".into(),
            3 => format!("copied/{seed}.toml"),
            4 => format!("copied/{path}.toml"),
            _ => path.clone(),
        };
        let yes = stock.shared_file(&file);
        assert_eq!(own.shared_file(&file), yes, "shared {file:?}");
        shared += usize::from(yes);
        let eol = if x & 1 != 0 { "\r\n" } else { "\n" };
        let label = if i % 4096 == 0 {
            "s".repeat(4096)
        } else {
            seed.to_string()
        };
        let unit =
            format!("check='c{label}'{eol}package='p'{eol}paths=['leaf/']{eol}budget_ms={seed}");
        let kind = x / 1792 % 18;
        let (file, before, after) = match kind {
            0..=7 => {
                let text = match kind {
                    0 => format!("check='''x{eol}{label}'''{eol}paths=['leaf/n/']"),
                    1 => format!("check='a'{eol}package='missing'"),
                    2 => format!("check='a'{eol}readings_ms=[1,2,3,4,{seed}]"),
                    3 => format!("check='a'{eol}paths=['unowned/{label}']"),
                    4 => String::new(),
                    5 => format!("check='{label}'{eol}measured_ms={seed}"),
                    6 => format!("check={seed}"),
                    _ => unit.clone(),
                };
                ("loop/tables/units/z.toml".to_owned(), unit, text)
            }
            8..=11 => {
                let old = format!("[[owner]]{eol}path='leaf/{seed}'{eol}owner='z'{eol}");
                let after = match kind {
                    8 => old.replace("'z'", "'w'"),
                    9 => old.clone() + "# separator\n",
                    10 => format!("{old}[[owner]]{eol}path='leaf/n'{eol}owner='w'"),
                    _ => old.clone() + "unknown=true",
                };
                ("owners.toml".into(), old, after)
            }
            12..=14 => {
                let old =
                    format!("[[copy]]{eol}path='leaf/{seed}'{eol}row={{a=[[1,2],[3,4]]}}{eol}");
                let next = match kind {
                    12 => old.replace("3,4", "4,3"),
                    13 => old.replace("[1,2]", "[1, 2]"),
                    _ => format!("{old}# {suffix}\n"),
                };
                ("copied/a.toml".into(), old, next)
            }
            _ => (file, String::new(), format!("'{suffix}'")),
        };
        let read = |s: &str, flag: usize| {
            if x / 65536 % 17 == flag {
                Err(format!("read {seed}"))
            } else {
                Ok(s.to_owned())
            }
        };
        let submitted = if x & 2 == 0 { &after } else { &before };
        let has = x & 4 == 0;
        macro_rules! invoke {
            ($main:expr,$next:expr) => {{
                let log = std::cell::RefCell::new(Vec::new());
                let result = $main.authorize(
                    &file,
                    [read(&before, 0), read(&after, 1)],
                    has.then_some(&$next),
                    || {
                        log.borrow_mut().push(("submission".into(), false));
                        read(submitted, 2)
                    },
                    |name, old| {
                        log.borrow_mut().push((name.to_owned(), old));
                        (name == "p").then(|| {
                            if old {
                                "leaf/".to_owned()
                            } else {
                                "leaf/n//".to_owned()
                            }
                        })
                    },
                );
                (result, log.into_inner())
            }};
        }
        let expected = invoke!(stock, other);
        let actual = invoke!(own, merged);
        assert_eq!(actual,expected,"seed {seed} file {file:?} before {before:?} after {after:?} submitted {submitted:?} merged {has}");
        callbacks += expected.1.len();
        refused += usize::from(expected.0.iter().any(Result::is_err));
        total += 1;
    }
    let stats = piece_cases(n);
    println!(
        "{}",
        serde_json::json!({"inputs":{"row":total,"coverage":total,"shared":total,"authorize":total,"revision":stats[0],"observations":stats[1],"ceiling_rows":stats[2]}, "revision_errors":stats[3],"unreadable":stats[4],"ceiling_errors":stats[5],
        "wide_lookup_bytes":wide_hit(),"window_cases":window_cases(),"boundary_documents":boundary_documents(),"misses":misses,"shared":shared,"authorization_errors":refused,"callbacks":callbacks})
    );
}

fn boundary_documents() -> usize {
    let mut cases = Vec::new();
    for code in 0..=255 {
        let c = char::from(code as u8);
        cases.push(format!("[[owner]]\nowner='o{c}'\npath='leaf'"));
    }
    for row in [
        "[]",
        "[0]",
        "['leaf']",
        "['leaf','xx']",
        "['leaf','xy',true]",
        "['leaf','xy',true,1]",
        "['leaf',0]",
        "['leaf','x',1]",
    ] {
        cases.push(format!("owner=[{row}]"));
        cases.push(format!("owner=[]\nshared=[{row}]"));
    }
    for depth in [1, 2, 47, 48, 79, 80, 81, 128] {
        cases.push(format!("owner={}0{}", "[".repeat(depth), "]".repeat(depth)));
    }
    for length in [0, 1, 1023, 1024, 1025, 65535, 65536] {
        cases.push(format!(
            "[[owner]]\nowner='{}'\npath='leaf'",
            "z".repeat(length)
        ));
    }
    for input in &cases {
        let stock = stock_owners::Owners::parse(input);
        let got = owners::Owners::parse(input);
        assert_eq!(got.as_ref().err(), stock.as_ref().err(), "parse {input:?}");
        if let Ok(actual) = got {
            let expected = stock.unwrap();
            assert_eq!(
                actual.row("leaf").map(|o| o.owner),
                expected.row("leaf").map(|o| o.owner.as_str()),
                "parse {input:?}"
            );
        }
    }
    cases.len()
}

fn piece_cases(n: usize) -> [usize; 6] {
    let mut seed = 0xb3a47e6du32;
    let mut counts = [0usize; 6];
    for i in 0..n {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let x = seed as usize;
        let file = [
            "leaf/a.rs",
            "leaf/a.js",
            "leaf/tests/c.rs",
            "leaf/other.swift",
            "leaf/test.java",
            "leaf/extra.rs",
        ][x % 6];
        let mut bytes = match x / 6 % 8 {
            0 => format!("/* {seed}\n/* */ */ fn f() {{}}\n").into_bytes(),
            1 => format!("r##\"\n//{seed}\n\"##;\n").into_bytes(),
            2 => vec![x as u8, 10, 13, 10, 0],
            3 => format!("// {seed}\r\n\nlet c='é';\n").into_bytes(),
            4 => Vec::new(),
            5 => format!("//{seed}\n\nlet s=\"x\";\n/*\n*/\n").into_bytes(),
            6 => format!("let s='\\u{{{seed}}}';\n\t \r\n{seed}").into_bytes(),
            _ => vec![255, x as u8],
        };
        if i % 16384 == 0 {
            bytes = b"/*\n//\n*/\nlet s=42;\n".repeat(4096);
        }
        if i % 16384 == 501 {
            bytes = format!("// {}\nneutral", "a".repeat(1024)).into_bytes();
        }
        if i % 16384 == 502 {
            bytes = format!("{}/* hidden\nstill hidden */", " ".repeat(126)).into_bytes();
        }
        if i % 16384 == 503 {
            bytes = format!("{}é\nend", " ".repeat(126)).into_bytes();
        }
        if i % 16384 == 504 {
            bytes = format!("{}r###\"abc\n//raw\"###", " ".repeat(125)).into_bytes();
        }
        if i < 256 {
            bytes = vec![i as u8, 10, b'/'];
        }
        let mut observation = [file.len() as u64, u64::MAX, 0, 0];
        let mut state = [0; 7];
        let mut target = pieces::k::lo_policy_read(
            0,
            0,
            &[],
            file.as_bytes(),
            &[0],
            &[0],
            &mut observation,
            &mut state,
        )
        .unwrap();
        while target != u32::MAX {
            assert_eq!(target, 0);
            let start = state[1] as usize;
            let end = (start + 127).min(bytes.len());
            target = pieces::k::lo_policy_read(
                if end < bytes.len() { 3 } else { 1 },
                0,
                &bytes[start..end],
                file.as_bytes(),
                &[0],
                &[0],
                &mut observation,
                &mut state,
            )
            .unwrap();
            assert!(
                target == u32::MAX || state[1] > start as u64,
                "no progress {seed}"
            );
        }
        let lines = std::str::from_utf8(&bytes)
            .map(|s| exact_piece_table::source_lines(file, s) as u64)
            .unwrap_or(u64::MAX);
        assert_eq!(&observation[2..], &[lines, 2], "read {file:?} {bytes:?}");
        counts[1] += 1;
        counts[4] += usize::from(lines == u64::MAX);
        let before = format!("[[piece]]\npath='leaf'\nceiling={}\n", seed % 23 + 2);
        let after = match x / 48 % 13 {
            0 => String::new(),
            1 => format!("piece=[{{path='leaf',ceiling={seed}}}]"),
            2 => format!("{before}[[piece]]\npath='leaf'\nceiling=1"),
            3 => format!("{before}grow=[[1,'''a\nb'''],[-1,'trim']]"),
            4 => format!("{before}[[piece]]\npath=\"a\\u0000\\u0002{seed}\"\nceiling=2"),
            5 => format!("{before}grow=[[{},'reason']]", -(seed as i64)),
            _ => format!("[[piece]]\r\npath='leaf'\r\nceiling={}\r\n", seed % 4),
        };
        let expected = stock_pieces::ceilings(&after);
        assert_eq!(pieces::ceilings(&after), expected, "ceilings {after:?}");
        counts[2] += 1;
        counts[5] += usize::from(expected.is_err());
        let kind = x / 624 % 9;
        let data = if kind == 1 {
            Err(format!("failed {seed}"))
        } else {
            Ok(bytes)
        };
        let mut map = tree::Inputs::new();
        if kind != 0 {
            let link = match kind {
                2 => Some(("missing".into(), "missing".into())),
                3 => Some(("other".into(), "other".into())),
                _ => None,
            };
            map.insert(
                file.to_owned(),
                tree::Input {
                    link,
                    data: data.clone(),
                },
            );
        }
        if kind == 3 {
            map.insert(
                "other".into(),
                tree::Input {
                    link: None,
                    data: Ok(b"a\nb\nc\n".to_vec()),
                },
            );
        }
        let changed = if x & 1 != 0 {
            vec![file.to_owned()]
        } else {
            Vec::new()
        };
        let msg = if x & 2 != 0 {
            "Ceiling-Reason: fix fixture."
        } else {
            ""
        };
        let expected =
            stock_pieces::check_transition_with_changed(&before, &after, msg, &map, &changed);
        let actual = pieces::check_transition_with_changed(&before, &after, msg, &map, &changed);
        assert_eq!(actual,expected,"revision seed={seed} {before:?} {after:?} {msg:?} {changed:?} {file:?} kind={kind} {data:?}");
        counts[0] += 1;
        counts[3] += usize::from(expected.is_err());
    }
    counts
}

fn window_cases() -> usize {
    let own = owners::Owners::parse(DOC).unwrap();
    let stock = original();
    let mut count = 0;
    for n in [65535, 65536, 65537, 131071, 131072, 131073] {
        for prefix in ["leaf/n/", "leaf/", "leafy/", ""] {
            let path = format!("{prefix}{}é文", "z".repeat(n - prefix.len()));
            assert_eq!(
                own.row(&path).map(|o| (o.path, o.owner, o.prose)),
                stock.row(&path).map(|o| (&*o.path, &*o.owner, o.prose))
            );
            let names = ["none", &*path, "leaf", &*path, "other"];
            assert_eq!(own.coverage(names), stock.coverage(names));
            count += 1;
        }
    }
    for message in [String::new(), "x".into(), "é".repeat(131073)] {
        let map = inputs(Err(message.clone()));
        assert_eq!(
            pieces::check_transition_with_changed(&PIECE.replace("1", "2"), PIECE, "", &map, &[]),
            stock_read_error(&message)
        );
        count += 1;
    }
    count
}

// A successful match only needs the prefix. Both supported 64-bit hosts
// supply demand-zero pages for the tail. Never format a giant miss here.
fn wide_hit() -> usize {
    let own = owners::Owners::parse(DOC).unwrap();
    let stock = original();
    let mut zeros = vec![0u8; u32::MAX as usize + 17];
    zeros[..7].copy_from_slice(b"leaf/n/");
    let path = std::str::from_utf8(&zeros).unwrap();
    let expect = stock.row(path).unwrap();
    let got = own.row(path).unwrap();
    assert_eq!(
        (got.path, got.owner, got.prose),
        (&*expect.path, &*expect.owner, expect.prose)
    );
    assert_eq!(own.coverage([path]), stock.coverage([path]));
    path.len()
}
