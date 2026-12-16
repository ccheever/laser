// Added only to the instrumented reference. The linked reader, including
// its Markdown dependency, receives the source bytes independently.
fn next(seed: &mut u64) -> usize {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*seed >> 24) as usize
}
fn document(i: usize, seed: &mut u64) -> String {
    let parts = [
        "",
        "\n",
        "\r",
        "\r\n",
        "\n\n",
        "> ",
        "1. ",
        "- [ ] ",
        "- [x] ",
        "# ",
        "## ",
        "    ",
        "\t",
        "*",
        "**",
        "~~",
        "_",
        "__",
        "`",
        "```\n",
        "\\",
        "[]",
        "()",
        "[",
        "](",
        "](/p#q)",
        "](**)",
        "](<x>)",
        "](",
        "-->",
        "</script>",
        "&<>'\"",
        "é",
        "𐐀",
        "\u{301}",
        "\u{2028}",
        "\u{2029}",
        "\0",
        "abc",
        "xy",
        "[z](http://a)",
        "[z](tel:7)",
        "[z](javascript:x)",
        "~~a\nb~~",
        "**[b](https://a)**",
        "**_x_**",
        "\n> ",
        "\u{3000}",
    ];
    let mut text = String::new();
    if i == 0 {
        return text;
    }
    if i < 34 {
        text.push(char::from(i as u8 - 1));
    }
    let n = next(seed) % 8;
    for _ in 0..n {
        text.push_str(parts[next(seed) % parts.len()]);
    }
    if i % 3 == 0 {
        text.push('\n');
    }
    if i % 262144 == 1 {
        text.push_str(&"x".repeat(65535));
    }
    text.push_str(&format!("{:x}", next(seed)));
    if i % 8 == 0 {
        text = format!("[{text}](mailto:a@b)");
    }
    if i % 8 == 1 {
        text = format!("**{text}**");
    }
    text
}
fn compare_doc(s: &str, i: usize) {
    let site = i & 65535;
    match (super::stock_parse(s), parse(s)) {
        (Err(e), Err(f)) => assert_eq!(e, f, "{i} {s:?}"),
        (Ok(reference), Ok(got)) => {
            let mut first = Vec::new();
            let mut second = Vec::new();
            assert_eq!(
                reference.html(None, None),
                got.html(None, None),
                "html {i} {s:?}"
            );
            assert_eq!(
                reference.html(Some(site), Some(&mut first)),
                got.html(Some(site), Some(&mut second)),
                "keyed {i} {s:?}"
            );
            assert_eq!(first, second, "links {i} {s:?}");
            assert_eq!(reference.rows(site), got.rows(site), "rows {i} {s:?}");
            assert_eq!(reference.data(site), got.data(site), "data {i} {s:?}");
            let a = std::cell::Cell::new(0);
            let b = std::cell::Cell::new(0);
            let f = |n: &std::cell::Cell<usize>| {
                n.set(n.get() + 1);
                n.get() <= i % 3
            };
            assert_eq!(
                reference.links_allowed(|_| f(&a)),
                got.links_allowed(|_| f(&b)),
                "stop {i} {s:?}"
            );
            assert_eq!(a.get(), b.get(), "visit {i} {s:?}");
        }
        (a, b) => panic!("reader drift {i} {s:?} {:?} {:?}", a.err(), b.err()),
    }
}

#[test]
fn shapes_extra_generated() {
    let mut seed = 0x5eeda171_u64;
    let mut refusals = 0;
    let mut finite_seed = 0x5eeda17100000001_u64;
    let mut path_seed = 0xab51u64;
    let mut count = 0;
    let base = url::Url::parse("https://markup.invalid/").unwrap();
    for i in 0..1_000_000 {
        let s = document(i, &mut seed);
        let compare = |op, args: &[u32], fields: &[&str], want: &str| {
            assert_eq!(crate::shapes_bridge::emit(op,args,fields),want,"op {op} case {i}");
        };
        shape_plan_case(i as u32, compare);
        let raw = match i%5 {
            0 => serde_json::to_string(&s).unwrap(),
            1 => format!(r#"{{"z":{i},"a":[false,null],"z":{}}}"#,i+1),
            2 => format!("-{i}.75e-3"),
            3 => format!("[{i},]"),
            _ => format!("[{i},true,{{}}]"),
        };
        shape_values(i as u32,&raw,compare);
        let trial = std::panic::catch_unwind(|| compare_doc(&s, i));
        assert!(trial.is_ok(), "first difference {i} source {s:?}");
        let raw = [
            (i & 255) as u8,
            next(&mut seed) as u8,
            next(&mut seed) as u8,
            next(&mut seed) as u8,
        ];
        let b = &raw[..1 + i % 4];
        let mut out = [0; 64];
        let got = crate::shapes_bridge::validate_test(b, &mut out);
        match std::str::from_utf8(b) {
            Err(_) => {
                refusals += 1;
                assert_eq!(got, -2, "{i} {b:?}");
            }
            Ok(t) => {
                let expected = format!("j0\nfunction j0(){{{t}}}");
                assert_eq!(got, expected.len() as i64, "{i} {b:?}");
                assert_eq!(&out[..got as usize], expected.as_bytes());
            }
        }
        // Activation anchors come from the emitter, never the document.
        let key = [
            "compute()",
            "k",
            "x",
            "version()",
            "function region(",
            "xy",
            "k,k",
            "replaced\n",
        ][i % 8];
        let source = match i % 3 {
            0 => s.clone(),
            1 => format!("{key}{s}"),
            _ => format!("{key}{s}{key}"),
        };
        let value = ["", "value", s.as_str(), "δ"][i % 4];
        let expected = match crate::active::events::replace_once(&source, key, value) {
            Err(e) => format!("E{e}"),
            Ok(v) => format!("O{v}"),
        };
        assert_eq!(
            crate::shapes_bridge::emit(50, &[], &[&source, key, value]),
            expected,
            "hooks {i} {source:?}"
        );
        let scheme = crate::sanitize::admit_url_scheme(&s, crate::sanitize::UrlSink::Href, &[]);
        assert_eq!(
            crate::shapes_bridge::allowed(&s),
            scheme.is_ok(),
            "scheme {i} {s:?}"
        );
        let href = s.trim();
        if crate::shapes_bridge::emit(64, &[], &[href]) == "A" {
            let resolved = base.join(href).unwrap();
            assert_eq!(resolved.scheme(), "https", "local {i} {href:?}");
        }
        compare_kept(i, &s);
        compare_finite(i, &mut finite_seed);
        compare_path(i, &mut path_seed);
        count += 1;
    }
    std::fs::write(
        std::path::Path::new(env!("TMPDIR")).join("generated.tsv"),
        format!("{count}\t{refusals}\n"),
    )
    .unwrap();
}

fn compare_kept(i: usize, tail: &str) {
    let flat = i & 1 != 0;
    let scoped = i & 2 != 0;
    let enabled = i & 4 != 0;
    let compute = if scoped { COMPUTE_SCOPED.0 } else { COMPUTE.0 };
    let mut source = String::new();
    if i % 8 == 0 {
        source.push_str(tail);
    }
    let parts = [
        KEPT.0,
        SAME_INPUTS.0,
        compute,
        REGION,
        "compute,members){",
        SAME_INPUTS.0,
        "version()",
        compute,
        "scopeCovered(identity,old,version,members)",
        "members()",
    ];
    for (j, &part) in parts.iter().enumerate() {
        if j == (i / 8) % 14 {
            if i % 3 == 1 {
                continue;
            }
            if i % 3 == 2 {
                source.push_str(part)
            }
        }
        source.push_str(part);
        source.push(' ');
    }
    source.push_str(tail);
    let reference = match kept(enabled, flat, source.clone(), scoped) {
        Ok(s) => format!("O{s}"),
        Err(e) => format!("E{e}"),
    };
    assert_eq!(
        crate::shapes_bridge::emit(
            61,
            &[enabled as u32, flat as u32, scoped as u32],
            &[&source]
        ),
        reference,
        "activation {i} {source:?}"
    );
}

// Vary the quoted parameter independently of Markdown and its grammar.
fn compare_finite(i: usize, seed: &mut u64) {
    const EXTRA: &[char] = &[
        '<', '>', '-', '"', '\\', '@', '/', '\x7f', '\u{2028}', '\u{2029}', 'é', '😀', '\u{fffd}',
        '\u{2027}', '\u{80}', '!', ' ',
    ];
    let mut name = String::new();
    for _ in 0..next(seed) % 14 {
        let j = next(seed) % (32 + EXTRA.len());
        name.push(if j < 32 {
            char::from(j as u8)
        } else {
            EXTRA[j - 32]
        });
    }
    if i % 7 == 0 {
        name = format!("--{name}>");
    }
    let value = if i % 5 == 0 { "" } else { "v" };
    let expected = if name.starts_with('@') {
        format!("V{value}")
    } else {
        format!("Ffinite({value},{})", crate::resource::quote(&name))
    };
    let got = crate::shapes_bridge::emit(26, &[1, 1, 1], &[&name, value]);
    assert_eq!(got, expected, "finite {i} {name:?}");
}
