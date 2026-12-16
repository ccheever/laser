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
    println!(
        "{}",
        serde_json::json!({"inputs":{"row":total,"coverage":total,"shared":total,"authorize":total},
        "boundary_documents":boundary_documents(),"misses":misses,"shared":shared,"authorization_errors":refused,"callbacks":callbacks})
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
