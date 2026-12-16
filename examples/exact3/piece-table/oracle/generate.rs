// Deterministic grammar, including production boundaries and semantic refusals.
fn generated() {
    use std::fmt::Write;
    let mut state = 0x81bf_e387_129f_45a1u64;
    let mut pick = |n: usize| {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        usize::try_from(state % u64::try_from(n).unwrap()).unwrap()
    };
    let tokens = [
        "",
        "/*",
        "*/",
        "//",
        "\n",
        "\r",
        "\r\n",
        "\t",
        "\x0b",
        "\x0c",
        "\0",
        "'x'",
        "'é'",
        "'life",
        "'\\x12'",
        "'\\u{10ffff}'",
        "'",
        "\\",
        "r#",
        "r###\"",
        "br##\"",
        "cr\"",
        "\"###",
        "\\\"",
        "🐢",
        "_",
        "0",
        "é",
        " ",
        "\"",
    ];
    let suffixes = [
        "rs", "swift", "c", "h", "js", "mjs", "ts", "java", "", "rs.", "txt",
    ];
    let stems = [
        "tests", "a_tests", "a.test.b", "", "x", "a.b", "é", "a_test", "..",
    ];
    let roots = ["", "tests", "src", "x/tests", "tests_/", "/", "é/🦀"];
    let mut nodes = vec![0u64; 4096];
    let mut pool = vec![0u8; 4096];
    let mut events = vec![0u32; 8192];
    let mut raw = vec![0u8; 4096];
    let mut dst = vec![0u8; 8192];
    let floats = [
        0.0f64,
        -0.0,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::from_bits(0x7ff8_0000_0000_9876),
        f64::from_bits(1),
    ];
    for x in floats {
        let bits = x.to_bits();
        let n = k::pt_typed(&[0, 1 << 32, 8, bits], b"x", &mut nodes, &mut dst).unwrap();
        assert_eq!(n, 0);
        assert_eq!(nodes[34], bits, "typed metadata changed input bits");
    }
    let mut counts = [0usize; 9];
    for i in 0..1_000_000 {
        let mut file = format!(
            "{i}/{}/{}.{}",
            roots[pick(roots.len())],
            stems[pick(stems.len())],
            suffixes[pick(suffixes.len())]
        );
        assert_eq!(
            k::pt_counted(file.as_bytes()).unwrap(),
            reference::is_counted(&file),
            "is_counted {i}: {file:?}"
        );
        counts[0] += 1;
        if pick(5) != 0 {
            file.push_str(".rs");
        }
        let mut text = String::new();
        for _ in 0..pick(30) {
            text += tokens[pick(tokens.len())];
        }
        if i % 4096 == 0 {
            text += &format!("r{}\"\n//\n\"{}", "#".repeat(255), "#".repeat(255));
        }
        assert_eq!(
            k::pt_lines(file.as_bytes(), text.as_bytes()).unwrap(),
            u64::try_from(reference::source_lines(&file, &text)).unwrap(),
            "source_lines {i}: {file:?} {text:?}"
        );
        counts[1] += 1;
        let path = format!("r{}/p{i}", pick(4));
        let row = match pick(18) {
            0 => format!("ceiling=-{}", i + 1),
            1 => format!("ceiling={i}\ngrow=[[-{},'decrease']]", i + 1),
            2 => {
                let why = [r"\r", r"\t", r"\u200A", r"\u200B", r"\u000E", " "][pick(6)];
                format!("ceiling={i}\ngrow=[[1,\"{why}\"]]")
            }
            3 => format!("ceiling={i}\ngrow=[[2,'🐢'],[2,'🐢']]"),
            4 => format!(
                "ceiling=9223372036854775807\ngrow=[[9223372036854775807,'a'],[{},'b{i}']]",
                pick(4)
            ),
            5 => format!("meta.value={i}"),
            6 => format!("grow=[[{i},'missing base']]"),
            7 => format!("ceiling={i}\ngrow=[]"),
            8 => format!("ceiling={i}\nmeta={{more=[1,{{x='é'}}],flag=true}}"),
            9 => format!("ceiling={i}\nlabel=\"\"\"\nline\r\n{i}\"\"\""),
            10 => format!("ceiling={i}\ngrow=[[{},'why'],[-1,'less']]", pick(4)),
            11 => format!("ceiling=0x{i:x}"),
            12 => format!(
                "ceiling={i}\nmeta={}0{}",
                "[".repeat(i % 12 + 1),
                "]".repeat(i % 12 + 1)
            ),
            13 => format!("ceiling={i}\ngrow=[[2,2001-02-03],[2,'2001-02-03']]"),
            14 => format!("ceiling={i}\ngrow=[[2,12:34:56.0700],[2,'12:34:56.07']]"),
            15 => format!("ceiling={i}\ngrow=[[2,2000-02-03 20:12:36Z],[2,2000-02-03T20:12:36z]]"),
            16 => {
                format!("ceiling={i}\ngrow=[[2,2000-02-03T20:12:36-05:30],[2,2000-02-03T20:12:36]]")
            }
            _ => format!("ceiling={i} # note"),
        };
        let old = format!(
            "[[piece]]\npath='{path}'\nceiling={}\ngrow=[[2,'a']]\n",
            pick(100)
        );
        let mut new = format!("[[piece]]\npath='{path}'\n{row}\n");
        match pick(9) {
            0 => new += &format!("[[piece]]\npath='{path}'"),
            1 => new += &format!("[[piece]]\npath='{path}/child'\nceiling=2"),
            2 => new += &format!("[[piece]]\npath={i}"),
            3 => new = new.replace('\n', "\r\n"),
            4 => new = format!("[[piece]]\npath='root{i}'\nceiling={i}\n"),
            5 => new += &format!("[[piece]]\npath='r{}'\nceiling={i}", pick(4)),
            _ => (),
        }
        let message = [
            "",
            "Ceiling-Reason: ok",
            "title\r\nCeiling-Reason:\u{3000}",
            "Ceiling-Reason:",
            " Ceiling-Reason: why",
            "Ceiling-Reason:\r",
            "Ceiling-Reason:\r\n",
            "Ceiling-Reason:\u{200a}",
            "Ceiling-Reason:\u{200b}",
        ][pick(9)];
        let retirement = if pick(2) == 0 { path.as_str() } else { "" };
        let query = format!("{path}/child/{i}.rs");
        let mut compare = |op: u32,
                           before: &str,
                           after: &str,
                           ret: &str,
                           files: &str,
                           want: Result<String, String>| {
            let status = k::pt_run(
                op,
                before.as_bytes(),
                after.as_bytes(),
                message.as_bytes(),
                ret.as_bytes(),
                files.as_bytes(),
                &mut nodes,
                &mut pool,
                &mut events,
                &mut raw,
                &mut dst,
            )
            .unwrap_or_else(|e| {
                panic!("{i} op {op} {before:?} {after:?} {message:?} {ret:?} {files:?}: {e:?}")
            });
            let err = want.is_err();
            let bytes = want.unwrap_or_else(|e| e);
            let expected = (u64::from(err) << 32) | u64::from(u32::try_from(bytes.len()).unwrap());
            if status != expected || !dst.starts_with(bytes.as_bytes()) {
                let n = usize::try_from(status & u64::from(u32::MAX))
                    .unwrap()
                    .min(dst.len());
                panic!("{i} op {op} {before:?} {after:?} {message:?} {ret:?} {files:?}: K {status} {:?}, Rust {expected} {bytes:?}",String::from_utf8_lossy(&dst[..n]));
            }
        };
        let probes = [
            "0x",
            "01",
            "1_",
            "0o9",
            "0b2",
            "9999999999999999999999999",
            "18446744073709551615",
            "1e999",
            "1.0e",
            "nan.",
            "2019-02-29",
            "9999-12-12T99:99",
            "[",
            "[false, 0o]",
            "{x=0x}",
            "'missing",
            "\"unterminated",
            "\"\\q\"",
            "\"\\uD800\"",
            "\"a\x01b\"",
            "trueX",
            "?",
            "\r",
            "",
            "1\nkey=2",
            "1\n[[piece]]\npath=",
            "1\n[broken",
            "1\n# \x03",
            "0.0",
            "-0.0",
            "inf",
            "-inf",
            "nan",
            "5e-324",
        ];
        let bad = probes[i % probes.len()];
        let pad = ["", " ", "\t", "\u{2009}", "\u{00a0}"][i % 5];
        let mut malformed = format!("[[piece]]\npath{pad}={pad}'{path}'\nkey={bad}\n");
        if i % 7 == 0 {
            malformed = malformed.replace('\n', "\r\n");
        }
        if i % 11 == 0 {
            malformed += "[[piece]]\npath='other'\n";
        }
        compare(
            1,
            "",
            &malformed,
            "",
            "",
            reference::validate(&malformed).map(|_| String::new()),
        );
        let mut typed: toml::Table = row.parse().unwrap();
        typed.insert(
            "float_metadata".to_owned(),
            toml::Value::Float(floats[i % floats.len()]),
        );
        let answer = reference::ceiling(typed.clone());
        assert_eq!(adapter::ceiling(typed), answer, "typed table {i} {row}");
        let single = answer
            .map(|n| n.map(|v| v.to_string()).unwrap_or_default())
            .map_err(str::to_owned);
        compare(0, "", &row, "", "", single);
        compare(
            1,
            "",
            &new,
            "",
            "",
            reference::validate(&new).map(|_| String::new()),
        );
        let map = reference::ceilings(&new)
            .map(|m| m.into_iter().map(|(k, v)| format!("{k}\0{v}\0")).collect());
        compare(2, "", &new, "", "", map);
        compare(
            3,
            &old,
            &new,
            "",
            "",
            reference::transition(&old, &new).map(|_| String::new()),
        );
        for retiring in [false, true] {
            let ret = if retiring { retirement } else { "" };
            let rev = if retiring {
                reference::revision_transition_retiring(
                    &old,
                    &new,
                    message,
                    &ret.split_terminator('\0').collect(),
                )
            } else {
                reference::revision_transition(&old, &new, message)
            };
            let expected = rev.map(|r| {
                let mut out = String::new();
                for error in &r.failures {
                    write!(out, "{error}\0").unwrap();
                }
                out.push('\x01');
                for (k, v) in &r.checked_ceilings {
                    write!(out, "{k}\0{v}\0").unwrap();
                }
                write!(out, "\x01{}\0", r.source_owner(&query).unwrap_or("\x01")).unwrap();
                out
            });
            compare(4, &old, &new, ret, &query, expected);
        }
        // Exercise a lookup even on iterations where the generated edit was refused.
        let known = reference::revision_transition("", &old, message).unwrap();
        let file = if i % 2 == 0 { &query } else { &file };
        let mut wire = String::new();
        for error in &known.failures {
            write!(wire, "{error}\0").unwrap();
        }
        wire.push('\x01');
        for (key, limit) in &known.checked_ceilings {
            write!(wire, "{key}\0{limit}\0").unwrap();
        }
        write!(wire, "\x01{}\0", known.source_owner(file).unwrap_or("\x01")).unwrap();
        compare(4, "", &old, "", file, Ok(wire));
        for n in &mut counts[2..] {
            *n += 1;
        }
    }
    println!("{} TOML diagnostic comparisons matched", counts[2]);
    println!("{} typed ceiling comparisons matched", counts[2]);
    for (label, n) in [
        "is_counted",
        "source_lines",
        "ceiling",
        "validate",
        "ceilings",
        "transition",
        "revision_transition",
        "revision_transition_retiring",
        "source_owner",
    ]
    .into_iter()
    .zip(counts)
    {
        println!("{n} generated {label} comparisons matched");
    }
}
