mod typed {
    use exact_diag::{
        Action, Applicability, Class, Diagnostic, FileEdit, Fix, HostFact, Range, Related,
        Replacement, Severity,
    };
    mod wire {
        include!(concat!(env!("PORT_DIR"), "/oracle/adapter/typed.rs"));
    }
    pub use wire::{encode, receive};
}
use reference::{EditError, PlannedFile};
include!("wire.rs");

fn generated() {
    use reference::{catalog, ids, Applicability, Diagnostic, FileEdit, Fix, Range, Replacement};
    let mut seed = 0x6a09_e667_f3bc_c909u64;
    let mut pick = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        usize::try_from(seed % u64::try_from(n).unwrap()).unwrap()
    };
    // FixtureFile requires 'static. Allocate a single backing string for all cases.
    let random: &'static [u8] = (0..131072)
        .map(|i| if i < 256 { i as u8 } else { pick(256) as u8 })
        .collect::<Vec<_>>()
        .leak();
    let mut t = vec![0; 32768];
    let mut b = vec![0; 65536];
    let mut dst = vec![0; 98304];
    let tokens = [
        "",
        " ",
        "\0",
        "\t",
        "\x0c",
        "\x7f",
        "\n",
        "\r\n",
        "\r",
        "\\",
        "\"",
        "'",
        "中",
        "🦀",
        "\u{10ffff}",
        "\u{3000}",
        "\u{0301}",
        "--",
        "/",
    ];
    let fixtures: &'static [_] = (0..1024)
        .map(|j| catalog::FixtureFile {
            path: if j % 2 == 0 { "command" } else { "a.txt" },
            bytes: &random[100 * j..100 * j + j % 100],
        })
        .collect::<Vec<_>>()
        .leak();
    let records: &'static [_] = (0..1024)
        .map(|j| {
            let message = format!(
                "{j}{}\r\n{}\r",
                tokens[j % tokens.len()],
                tokens[(j / 13) % tokens.len()]
            );
            if j % 5 == 0 {
                message
            } else {
                serde_json::to_string(&Diagnostic::new(ids::FIX_EDIT_INVALID, message)).unwrap()
            }
        })
        .collect::<Vec<_>>()
        .leak();
    let mut counts = [0usize; 23];
    for i in 0..1_000_000usize {
        let off = if i < 256 { i } else { pick(random.len() - 512) };
        let len = if i < 256 {
            1
        } else {
            [0, 1, 2, 3, 55, 56, 63, 64, 65, 127, 128, pick(512)][pick(12)]
        };
        let bytes: &'static [u8] = match i % 1024 {
            256 => b"\r\n",
            257 => b"x\r\n",
            258 => b"\r",
            259 => b"\n",
            _ => &random[off..off + len],
        };
        // A completed request must leave exactly the new requests
        // followed by the old tail, including binary path bytes.
        let mut pending = vec![1 + (i % 2) as u8];
        part(&mut pending, bytes);
        let issued = &bytes[..bytes.len() / 2];
        let tail = &bytes[bytes.len() / 2..];
        pending.extend(tail);
        let n = k::dg_queue(44, &pending, issued, &mut dst).unwrap();
        assert_eq!(n as usize, bytes.len(), "queue {i} {pending:?}");
        assert_eq!(&dst[..bytes.len()], bytes);
        let n = k::dg_queue(45, &[], bytes, &mut dst).unwrap();
        assert_eq!((n, dst[0]), (1, u8::from(!bytes.is_empty())));
        let mut text = i.to_string();
        for _ in 0..pick(16) {
            text.push_str(tokens[pick(tokens.len())]);
        }
        if i % 31 == 0 {
            text.clear();
        }
        if i % 4096 == 0 {
            text += "𐀀".repeat(256).as_str();
        }
        let start = [0, usize::MAX, 4294967296, pick(text.len() + 2), text.len()][pick(5)];
        let end = pick(text.len() + 2);
        let r = Range::in_text("file", &text, start, end);
        let mut got = [0; 4];
        assert!(k::dg_in_text(text.as_bytes(), start as u64, end as u64, &mut got).unwrap());
        assert_eq!(
            got,
            [r.start, r.end, r.line, r.column].map(|v| v as u64),
            "range {i} {text:?} {start}..{end}"
        );
        let hash = reference::revision(bytes);
        assert_eq!(k::dg_revision(bytes, &mut dst).unwrap(), 71);
        assert_eq!(&dst[..71], hash.as_bytes(), "revision {i} {bytes:?}");
        let argv = match pick(4) {
            0 => vec![],
            1 => vec![text.clone()],
            _ => vec![text.clone(), "".into(), tokens[pick(tokens.len())].into()],
        };
        let id = ids::FIX_EDIT_INVALID;
        let mut d = Diagnostic::new(id, &text);
        if pick(2) == 0 {
            d = d.range(r).lost(&text);
        }
        if pick(3) == 0 {
            d = d.fix(Fix::command(
                "run",
                Applicability::PossiblyWrong,
                argv.clone(),
            ));
        }
        for _ in 0..pick(4) {
            d = Diagnostic::new(id, "outer").consequence(d);
        }
        let valid = serde_json::to_string(&d).unwrap();
        let json = match pick(14) {
            0 => valid.replacen('{', "{\"extra\":[],", 1),
            1 => valid.replacen('{', "{\"id\":\"x\",", 1),
            2 => valid[..valid.len() - 1].to_owned(),
            3 => valid.replacen("\"message\":\"", r#""message":"\ud800"#, 1),
            4 => valid.replacen("\"message\":\"", r#""message":"\udbff\udfff"#, 1),
            5 => valid.replacen("\"error\"", "\"err\"", 1),
            6 => valid.replacen("\"message\":\"", "\"message\":\"\t", 1),
            7 => format!("\r\n {valid} \n"),
            8 => valid.replacen("\"message\":\"", r#""message":"\u0000\/\f"#, 1),
            _ => valid.clone(),
        };
        let want = serde_json::from_str::<Diagnostic>(&json)
            .map(|v| serde_json::to_vec(&v).unwrap())
            .unwrap_or_default();
        let n = k::dg_codec(json.as_bytes(), &mut t, &mut b, &mut dst).unwrap();
        assert!(
            n as usize == want.len() && dst.starts_with(&want),
            "codec {i} {json:?} {n}"
        );
        let frame = typed::encode(&d);
        let n = k::dg_typed(5, valid.as_bytes(), &[], &mut t, &mut b, &mut dst).unwrap();
        assert_eq!(n as usize, frame.len());
        assert_eq!(&dst[..n as usize], frame);
        assert_eq!(typed::receive::<Diagnostic>(&dst[..n as usize]), d);
        let n = k::dg_typed(3, &frame, &[], &mut t, &mut b, &mut dst).unwrap();
        assert_eq!(&dst[..n as usize], reference::render(&d).as_bytes());
        let mut run = |op, s: &[u8], aux: &[u8], expected: &[u8]| {
            let n = k::dg_run(op, s, aux, &mut t, &mut b, &mut dst).unwrap();
            let length = if op == 5 && expected.is_empty() {
                1u64 << 32
            } else {
                expected.len() as u64
            };
            if length != n || !dst.starts_with(expected) {
                panic!(
                    "case {i} op {op} {s:?} {aux:?} expected {length} {expected:?}, got {n} {:?}",
                    &dst[..(n as usize).min(expected.len() + 8).min(dst.len())]
                );
            }
        };
        run(5, json.as_bytes(), &[], &want);
        run(3, valid.as_bytes(), &[], reference::render(&d).as_bytes());
        run(
            2,
            &serde_json::to_vec(&argv).unwrap(),
            &[],
            reference::render_argv(&argv).as_bytes(),
        );
        let path = if i % 1024 == 256 {
            "p"
        } else if pick(2) == 0 {
            "command"
        } else {
            "a.txt"
        };
        let mut frame = vec![];
        part(&mut frame, path.as_bytes());
        part(&mut frame, bytes);
        run(
            17,
            &frame,
            &[],
            catalog::show_files(&[catalog::FixtureFile { path, bytes }]).as_bytes(),
        );
        let edit = FileEdit {
            file: "f".into(),
            revision: if pick(8) == 0 { "stale".into() } else { hash },
            replacements: (0..pick(4))
                .map(|_| Replacement {
                    start: if pick(8) == 0 { start } else { pick(len + 1) },
                    end: pick(len + 2),
                    text: text.clone(),
                })
                .collect(),
        };
        let files = if pick(4) == 0 {
            vec![&edit, &edit]
        } else {
            vec![&edit]
        };
        let args = serde_json::to_vec(&files).unwrap();
        let mut data = vec![];
        part(&mut data, b"f");
        run(12, &args, &[], &data);
        data.extend(bytes);
        run(
            13,
            &args,
            &data,
            &plan_wire(&reference::plan_file("f", bytes, &files).map(|p| vec![p])),
        );
        let mut reads = vec![];
        let plan = reference::plan_edits(&files, |name| {
            part(&mut reads, name.as_bytes());
            if pick(10) == 0 {
                reads.push(1);
                part(&mut reads, b"missing");
                Err("missing")
            } else {
                reads.push(0);
                part(&mut reads, bytes);
                Ok(bytes.to_vec())
            }
        });
        run(4, &args, &reads, &plan_wire(&plan));
        // Use the same wire format as the adapter with independent typed answers.
        let base = Diagnostic::new(id, &text);
        let input = serde_json::to_vec(&base).unwrap();
        run(
            23,
            &serde_json::to_vec(&(id.name, id.class, id.severity)).unwrap(),
            text.as_bytes(),
            &input,
        );
        let level = Applicability::PossiblyWrong;
        let args_title = serde_json::to_vec(&(&text, level)).unwrap();
        let cmd = Fix::command(&text, level, argv.clone());
        run(
            38,
            &args_title,
            &serde_json::to_vec(&argv).unwrap(),
            &serde_json::to_vec(&cmd).unwrap(),
        );
        run(
            39,
            &args_title,
            &args,
            &serde_json::to_vec(&Fix::edit(
                &text,
                level,
                files.iter().map(|f| (*f).clone()).collect(),
            ))
            .unwrap(),
        );
        macro_rules! builder {
            ($op:literal,$value:expr,$answer:expr) => {{
                run(
                    $op,
                    &input,
                    &serde_json::to_vec(&$value).unwrap(),
                    &serde_json::to_vec(&$answer).unwrap(),
                );
            }};
        }
        let range = Range::in_text("file", &text, start, end);
        builder!(30, range, base.clone().range(range.clone()));
        builder!(31, text, base.clone().lost(&text));
        builder!(32, text, base.clone().expected(&text));
        builder!(33, text, base.clone().actual(&text));
        builder!(
            34,
            reference::HostFact {
                host: "h".into(),
                fact: text.clone()
            },
            base.clone().host_fact("h", &text)
        );
        builder!(
            35,
            reference::Related {
                range: range.clone(),
                note: text.clone()
            },
            base.clone().related(range, &text)
        );
        builder!(36, cmd, base.clone().fix(cmd));
        builder!(37, d, base.consequence(d));
        // Pair disjoint static records and input slices to vary both sides of explain.
        let sample = &fixtures[i % fixtures.len()..][..1];
        let record = records[i / fixtures.len()].as_str();
        let entry = catalog::Entry {
            id,
            input: sample,
            record,
            layer: "test",
            rule: "rule",
            repaired: &[],
        };
        let mut tree = vec![];
        part(&mut tree, sample[0].path.as_bytes());
        part(&mut tree, sample[0].bytes);
        let mut archive = vec![];
        for v in [id.name.as_bytes(), &tree[..], record.as_bytes(), &[]] {
            part(&mut archive, v);
        }
        let meta = serde_json::to_vec(&(id.class, id.severity, id.title, "test", "rule")).unwrap();
        run(9, &archive, &meta, entry.explain().as_bytes());
        let key = if pick(4) == 0 {
            id.name.to_string()
        } else {
            format!("a.{i}")
        };
        let found = catalog::find(&key);
        let n = k::dg_run(20, key.as_bytes(), &[], &mut t, &mut b, &mut dst).unwrap();
        if let Some(entry) = found {
            let index = catalog::ENTRIES
                .iter()
                .position(|v| std::ptr::eq(v, entry))
                .unwrap()
                .to_string();
            assert!(
                n as usize == index.len() && dst.starts_with(index.as_bytes()),
                "lookup {i} {key:?}"
            );
        } else {
            assert_eq!(n, 1 << 32, "lookup {i} {key:?}");
        }
        for count in &mut counts {
            *count += 1;
        }
    }
    println!("{} queue comparisons matched", counts[0]);
    println!("{} typed transport comparisons matched", counts[0]);
    for (label, n) in [
        "Range::in_text",
        "revision",
        "dg_codec",
        "Entry::diagnostic",
        "render",
        "render_argv",
        "show_files",
        "edit requests",
        "plan_file",
        "plan_edits",
        "Diagnostic::new",
        "Fix::command",
        "Fix::edit",
        "range",
        "lost",
        "expected",
        "actual",
        "host_fact",
        "related",
        "fix",
        "consequence",
        "Entry::explain",
        "catalog::find",
    ]
    .into_iter()
    .zip(counts)
    {
        println!("{n} generated {label} comparisons matched");
    }
}
