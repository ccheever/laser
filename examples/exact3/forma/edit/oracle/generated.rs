// The example root is the reference crate's lib.rs. The candidate uses
// the integrated Rust adapter against the production K static library.
static SKIP_ENTRY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn skip(i: usize) -> bool {
    SKIP_ENTRY.load(std::sync::atomic::Ordering::Relaxed) == i
}
// The entry, by its number, that answers without K's answer: with
// Rust's answer where Rust's body can be called with the entry's
// arguments, else with K's answers unchanged by the poison layer.
static CONTROL_ENTRY: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn control(i: usize) -> bool {
    CONTROL_ENTRY.load(std::sync::atomic::Ordering::Relaxed) == i
}
fn generated_op(r: u32, i: u32) -> Op {
    let word = |items: &[&str], shift: u32| items[((r >> shift) as usize) % items.len()].to_owned();
    let name = word(
        &[
            "ink",
            "ink",
            "bg",
            "gone",
            "ink.dark",
            "a..b",
            "-exact-label",
            "label",
            "",
        ],
        8,
    );
    let value = match i % 65536 {
        7 => "x".repeat(4096),
        8 => "x".repeat(4097),
        9 => "(".repeat(32),
        10 => "(".repeat(33),
        _ => word(
            &[
                "#abc",
                "1px",
                "2",
                "\r",
                "x // b",
                "x in 1..2",
                "a=",
                "x=y",
                "var(--x)",
                " ",
                "x\ny",
                "\"//\"",
                "#123456",
                "f((x))",
                "'a b'",
                "ink",
                "☃",
                "\0",
            ],
            2,
        ),
    };
    let when = match (r >> 16) % 6 {
        0 => vec![("tone".into(), "dark".into())],
        1 => vec![
            ("tone".into(), "dark".into()),
            ("tone".into(), "light".into()),
        ],
        2 => vec![("".into(), "x".into())],
        _ => vec![],
    };
    let comment = match (r >> 20) % 5 {
        0 => Some("// note".into()),
        1 => Some("oops".into()),
        2 => Some("//\n".into()),
        _ => None,
    };
    let param = word(&["Card.gap", "a.contract#Card.gap", "bad", "X.y"], 11);
    let respell = (r & 128 != 0).then(|| "Card.gap".to_owned());
    let before = (r & 64 != 0).then(|| word(&["bg", "ink", "dark", "."], 12));
    match i % 12 {
        0 => Op::SetToken {
            name,
            when,
            value,
            at: Some(if r & 512 == 0 { usize::MAX } else { 0 }),
            comment,
        },
        1 => Op::SetDial {
            name: word(&["zoom", "gone", "?"], 18),
            value,
        },
        2 => Op::RemoveToken { name },
        3 => Op::UnsetTokenWhen { name, when },
        4 => Op::AddToken {
            name,
            kind: (r & 4 != 0).then(|| "color".into()),
            value: value.clone(),
            meta: vec![word(
                &["a=b", "label=\"a b\"", "label=\"bad", "bad", "a=//", "a=\r"],
                14,
            )],
            whens: vec![(when, value, comment.clone())],
            comment,
            before,
        },
        5 => Op::RenameToken {
            from: name,
            to: word(&["a", "rgb", "fresh", "-exact-z", "bg", "a."], 16),
        },
        6 => Op::SetParam {
            name: param,
            when,
            value,
            respell,
        },
        7 => Op::UnsetParam {
            name: param,
            when,
            respell,
        },
        8 => Op::AddAxisValue {
            axis: "tone".into(),
            value: word(&["light", "night", "."], 6),
            before,
        },
        9 => Op::RemoveAxisValue {
            axis: "tone".into(),
            value: word(&["light", "night", "."], 6),
        },
        10 => Op::AddAxis {
            name,
            values: vec!["a".into(), word(&["a", "b", ""], 6)],
            under_dark: r & 1 == 1,
        },
        _ => Op::Restore {
            line: r % 8,
            remove: (r >> 5) % 4,
            lines: vec![value],
            newline: r & 1 == 0,
        },
    }
}

fn generated_source(r: u32, i: u32) -> String {
    let block = match (r >> 12) % 10 {
        0 => "dials\n  zoom: number = 1 in 0..2\ntheme\n  ink = #abc\n",
        1 => "axes\n  tone = light | dark\ntheme\n  ink = #123456\n    when tone=dark: #abc\n",
        2 => "theme\n  ink = #fff\n  bg = ink\nexports\n  ink\n",
        3 => "params\n  Card.gap = 2px // test\n\ntheme\n  ink = 3px\n",
        4 => "theme\n  label = #abc\n  -exact-label = #def\n",
        5 => "theme\n  ink = #123456  label=\"hi ☃\"\n  // closing\n",
        6 => "theme\n  ink = f((a, b))\n  ink = #def\n",
        7 => "",
        8 => "theme\n  ink = #fff\n\n  bg = #aaa\n",
        _ => "dials\n  zoom: number = 2\n",
    };
    let mut src = format!("forma p{i}\n\n{block}");
    if r & 1 != 0 {
        src = src.replace('\n', "\r\n");
    }
    if r & 2 != 0 {
        src.pop();
    }
    if r & 4 != 0 {
        let words = [
            "",
            "\n",
            " ",
            "\t",
            "  ",
            "\r",
            "\0",
            "\u{7f}",
            "©",
            "☃",
            "//",
            "when ",
            "#",
            "\"",
            "(",
            ")",
            "\\",
            "=",
            "a=b",
            "  x = y\n",
            "\n  when b=x: c\n",
            "foo(\"a\nb\")",
            ":",
            " | ",
            "\u{2003}",
        ];
        let a = (r as usize >> 3) % src.len();
        let b = (a + ((r >> 24) % 5) as usize).min(src.len());
        if src.is_char_boundary(a) && src.is_char_boundary(b) {
            src.replace_range(a..b, words[(r >> 15) as usize % words.len()]);
        }
    }
    src
}

fn main() {
    if std::env::args().nth(1).as_deref() == Some("guards") {
        return stock_rows::harvest();
    }
    use std::collections::BTreeMap;
    if std::env::args().nth(1).as_deref() == Some("huge") {
        return huge();
    }
    // `poison NAME CONTROL N`: compare only entry NAME, N inputs, with
    // every K answer to the adapter changed; entry CONTROL answers
    // without K's answer. Otherwise `N SKIP` compares every entry.
    let args: Vec<String> = std::env::args().collect();
    let focus: Option<String> = (args[1] == "poison").then(|| args[2].clone());
    let args = if focus.is_some() { &args[2..] } else { &args[..] };
    let n: u32 = args[if focus.is_some() { 2 } else { 1 }].parse().unwrap();
    if focus.is_some() {
        CONTROL_ENTRY.store(args[1].parse().unwrap(), std::sync::atomic::Ordering::Relaxed);
        std::panic::set_hook(Box::new(|_| {}));
    } else {
        SKIP_ENTRY.store(args[2].parse().unwrap(), std::sync::atomic::Ordering::Relaxed);
    }
    let focus = focus.as_deref();
    let v = Vocab::default();
    let mut totals = BTreeMap::<&str, u64>::new();
    let mut seed = 1773u32;
    let base = "forma p\ndials\n  zoom: number = 1 in 0..2\ntheme\n  ink = #fff\n  label = #abc\n";
    let rust_index = EditNames::parse(base, &v).unwrap();
    let k_index = candidate::EditNames::parse(base, &v);
    if k_index.is_err() {
        println!("DIFF parse {base:?}");
        std::process::exit(42)
    }
    let k_index = k_index.unwrap();
    let design = parse(base).unwrap();
    let roles = vec![
        ("label".to_string(), false),
        ("Highlight".into(), true),
        ("éclair".into(), false),
    ];
    let write = |s: &str| Op::SetToken {
        name: "ink".into(),
        when: vec![],
        value: s.into(),
        at: None,
        comment: None,
    };
    let add = |s: &str| Op::AddToken {
        name: s.into(),
        kind: None,
        value: "#fff".into(),
        meta: vec![],
        whens: vec![],
        comment: None,
        before: None,
    };
    let mut wire = [0u8; 84];
    wire[0] = 1;
    for j in [1, 2, 3, 5, 6, 7, 8, 9, 10, 11, 15] {
        wire[4 + 4 * j] = 72;
    }
    let mut words = [0; 64];
    let mut tmp = [0; 128];
    let mut err = [0; 256];
    for i in 0..n.max(1) {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let r = seed;
        let src = if i == 0 {
            base.to_owned()
        } else {
            generated_source(r, i)
        };
        let s = src.as_str();
        let op = if i == 0 {
            write("#abc")
        } else {
            generated_op(r, i)
        };
        macro_rules! same {
            ($name:literal,$a:expr,$b:expr) => {{
                if focus.map_or(true, |f| f == $name) {
                    let a = $a;
                    let b = poison::during(focus.is_some(), || $b);
                    if b.as_ref() != Some(&a) {
                        println!(
                            "DIFF {} i={i} seed={r} input={s:?} op={op:?} rust={a:?} k={b:?}",
                            $name
                        );
                        std::process::exit(42)
                    }
                    *totals.entry($name).or_default() += 1;
                }
            }};
        }
        // A name past a part, and past the 1024 bytes a refusal keeps,
        // reaches K in parts: odd iterations split fields finely.
        let part = if i % 2 == 1 { 1 + (r >> 9) as usize % 11 } else { u32::MAX as usize };
        candidate::PART.store(part, std::sync::atomic::Ordering::Relaxed);
        let val = format!("#{v:06x}", v = r & 0xffffff);
        let long = [
            "q".repeat(1100),
            format!("{}é", "q".repeat(970)),
            format!("-exact-{}", "é".repeat(600)),
            format!("dial:{}", "z".repeat(1030)),
            format!("token:{}", "z".repeat(1030)),
        ];
        let q = if i == 0 {
            "label"
        } else {
            match r as usize % 13 {
                8..=12 => long[r as usize % 13 - 8].as_str(),
                k => [
                    "ink",
                    "-exact-label",
                    "LABEL",
                    "Highlight",
                    "-exact-highlight",
                    "éCLAIR",
                    "",
                    "ink.dark",
                ][k],
            }
        };
        let tag = if i % 2 == 0 { "zoom" } else { "ink" };
        // Sizes on each side of 2^32: Rust's u32 conversion decides the
        // expected answer, K's refusal is the forma-edit diagnostic.
        let size = (1usize << 32) - 2 + (r % 4) as usize;
        same!(
            "fits",
            u32::try_from(size)
                .map(|_| ())
                .map_err(|_| vec![("forma-edit", 1, 1, "the edit exceeds the 32-bit storage limit".to_string())]),
            candidate::fits(&[100, size]).map_err(|e| e
                .into_iter()
                .map(|d| (d.id, d.line, d.col, d.message))
                .collect::<Vec<_>>())
        );
        same!(
            "role_key",
            edit::role_key(&roles, q),
            candidate::role_key(&roles, q)
        );
        same!(
            "token_index",
            edit::token_index(&design, &roles, q),
            candidate::token_index(&design, &roles, q)
        );
        let meta = format!(
            "{}{}{}",
            q,
            [" \"", "\\", "=", "\n", "//", "", ",", "\0"][(r >> 8) as usize % 8],
            r
        );
        same!(
            "meta_word",
            edit::meta_word("key", &meta),
            candidate::meta_word("key", &meta)
        );
        same!("valid", edit::valid(&op), candidate::valid(&op));
        let a = EditNames::parse(s, &v);
        let b = candidate::EditNames::parse(s, &v);
        same!("parse", a.as_ref().map(|_| ()).map_err(|e| e.clone()), candidate::EditNames::parse(s, &v).map(|_| ()));
        let lookup = if r & 16 != 0 { "dial:zoom" } else { q };
        let pair = match (&a, &b) {
            (Ok(a), Ok(b)) => (a, b),
            _ => (&rust_index, &k_index),
        };
        same!(
            "resolve",
            pair.0.resolve(lookup).map(|d| &d.name),
            pair.1.resolve(lookup).map(|d| &d.name)
        );
        let d = rust_index.resolve(tag).unwrap();
        let e = k_index.resolve(tag).unwrap();
        same!("is_dial", d.is_dial(), e.is_dial());
        same!("set", d.set(&val), e.set(&val));
        let many = [write(&val), op.clone()];
        same!("apply", apply(s, &op, &v), candidate::apply(s, &op, &v));
        same!(
            "apply_all",
            apply_all(s, &many, &v),
            candidate::apply_all(s, &many, &v)
        );
        same!(
            "apply_all_with",
            apply_all_with(s, &many, &v, &params::NONE),
            candidate::apply_all_with(s, &many, &v, &params::NONE)
        );
        same!(
            "stepped",
            edit::stepped(s, &many, &v),
            candidate::stepped(s, &many, &v)
        );
        same!(
            "stepped_all",
            edit::stepped_all(s, &many, &v),
            candidate::stepped_all(s, &many, &v)
        );
        let inverse = [Op::Restore {
            line: if i % 31 == 0 { 0 } else { 1 + r % 6 },
            remove: (r >> 17) % 4,
            lines: match i % 6 {
                0 => vec![],
                1 => vec!["".into()],
                2 => vec!["\r".into()],
                3 => vec!["a\nb".into()],
                _ => vec![val.clone()],
            },
            newline: r & 1 != 0,
        }];
        same!(
            "undo",
            undo(s, &inverse, &v),
            candidate::undo(s, &inverse, &v)
        );
        let mix = [add("new"), add("fresh"), write("#aaa"), write(&val)];
        same!(
            "batch_stepped",
            edit::batch::stepped(s, &mix[2..], &v),
            candidate::batch::stepped(s, &mix[2..], &v)
        );
        same!(
            "batch_added",
            edit::batch::added(s, &mix, &v),
            candidate::batch::added(s, &mix, &v)
        );
        same!(
            "batch_mixed",
            edit::batch::mixed(s, &mix, &v),
            candidate::batch::mixed(s, &mix, &v)
        );
        // The same batch entries with the generated operation inside, so
        // refusals and new `when` lines with no condition reach them.
        let wide = [add("new"), write("#aaa"), add("fresh"), write(&val), op.clone()];
        same!(
            "batch_stepped",
            edit::batch::stepped(s, &wide[3..], &v),
            candidate::batch::stepped(s, &wide[3..], &v)
        );
        same!(
            "batch_added",
            edit::batch::added(s, &[add("new"), add("fresh"), op.clone()], &v),
            candidate::batch::added(s, &[add("new"), add("fresh"), op.clone()], &v)
        );
        same!(
            "batch_mixed",
            edit::batch::mixed(s, &wide, &v),
            candidate::batch::mixed(s, &wide, &v)
        );
        // Every tag byte, plus an arbitrary four-byte field checked
        // against Rust UTF-8 acceptance before constructing an Op.
        wire[4] = r.to_le_bytes()[0];
        same!(
            "packet_tag",
            wire[4] <= 11,
            laser_forma::forma_edit_valid(&wire, 0, &mut words, &mut tmp, &mut err).unwrap()
                != u32::MAX
        );
        wire[4] = 0;
        wire[8] = 76;
        wire[76] = 4;
        wire[80..].copy_from_slice(&r.to_le_bytes());
        same!(
            "packet_utf8",
            std::str::from_utf8(&wire[80..]).is_ok(),
            laser_forma::forma_edit_valid(&wire, 0, &mut words, &mut tmp, &mut err).unwrap()
                != u32::MAX
        );
        wire[8] = 72;
    }
    if n == 0 || focus.is_some() {
        println!("control ok")
    } else {
        println!("{}", serde_json::to_string(&totals).unwrap())
    }
}

// Fields past 2^32 bytes, which reach K in parts (audit F4). Each entry
// gives Rust's answer. A design or an operation list past 2^32 bytes is
// the remainder: printed, not compared.
fn huge() {
    let v = Vocab::default();
    let big = "x".repeat((1usize << 32) + 3);
    // A role table is lent to K whole: a role spelling long enough to
    // match a 2^32-byte name does not fit one, and is the remainder.
    let roles = vec![("label".to_string(), false), ("Highlight".to_string(), true)];
    let base = "forma p\ndials\n  zoom: number = 1\ntheme\n  ink = #fff\n  label = #abc\n";
    let design = parse(base).unwrap();
    let rust_index = EditNames::parse(base, &v).unwrap();
    let k_index = candidate::EditNames::parse(base, &v).unwrap();
    let mut done = Vec::new();
    macro_rules! same {
        ($name:literal,$a:expr,$b:expr) => {{
            let a = $a;
            let b = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| $b)).ok();
            assert!(b.as_ref() == Some(&a), "DIFF huge {}", $name);
            done.push($name);
        }};
    }
    same!("role_key", edit::role_key(&roles, &big), candidate::role_key(&roles, &big));
    same!("token_index", edit::token_index(&design, &roles, &big), candidate::token_index(&design, &roles, &big));
    same!("resolve", rust_index.resolve(&big).map(|d| &d.name), k_index.resolve(&big).map(|d| &d.name));
    same!("set", rust_index.resolve("zoom").unwrap().set(&big), k_index.resolve("zoom").unwrap().set(&big));
    same!("meta_word", edit::meta_word("key", &big), candidate::meta_word("key", &big));
    drop(big);
    let quoted = "\"".repeat((1usize << 31) + 1);
    same!("meta_word_quoted", edit::meta_word("key", &quoted), candidate::meta_word("key", &quoted));
    drop(quoted);
    let long = "x".repeat(1usize << 32);
    let op = Op::SetDial { name: "zoom".into(), value: long };
    let remainder = (format!("{:?}", edit::valid(&op)), format!("{:?}", candidate::valid(&op)));
    println!("{}", serde_json::to_string(&serde_json::json!({"compared": done, "remainder_valid_4GiB_value": {"rust": remainder.0, "k": remainder.1}})).unwrap());
}
