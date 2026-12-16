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
mod adapter_probe {
    use exact_diag as api;
    include!("probe.rs");
}
include!("capture.rs");
use exact_diag::catalog::{Entry, FixtureFile, ENTRIES};
use exact_diag::{
    self as rust, ids, Applicability, Diagnostic, EditError, FileEdit, Fix, PlannedFile,
    Replacement,
};
fn send(op: u32, s: &[u8], aux: &[u8], want: &[u8]) {
    vector(format!(
        "dg_replay(op: {op}, s: {}, aux: {}, want: {})",
        blob(s),
        blob(aux),
        blob(want)
    ));
}
fn revision(bytes: &[u8]) -> String {
    let hash = rust::revision(bytes);
    send(1, bytes, b"", hash.as_bytes());
    hash
}
fn render_argv(argv: &[String]) -> String {
    let text = rust::render_argv(argv);
    send(2, &serde_json::to_vec(argv).unwrap(), b"", text.as_bytes());
    text
}
fn render(d: &Diagnostic) -> String {
    let text = rust::render(d);
    send(3, &serde_json::to_vec(d).unwrap(), b"", text.as_bytes());
    text
}
fn in_text(file: &str, text: &str, start: usize, end: usize) -> rust::Range {
    let r = rust::Range::in_text(file, text, start, end);
    vector(format!(
        "dg_range_case(s: {}, a: {start}, z: {end}, lo: {}, hi: {}, line: {}, col: {})",
        blob(text.as_bytes()),
        r.start,
        r.end,
        r.line,
        r.column
    ));
    r
}
include!("wire.rs");
fn pack(files: &[FixtureFile]) -> Vec<u8> {
    let mut out = vec![];
    for f in files {
        part(&mut out, f.path.as_bytes());
        part(&mut out, f.bytes);
    }
    out
}
fn plan_edits<E: std::fmt::Display>(
    files: &[&FileEdit],
    mut read: impl FnMut(&str) -> Result<Vec<u8>, E>,
) -> Result<Vec<PlannedFile>, Vec<EditError>> {
    let mut reads = vec![];
    let result = rust::plan_edits(files, |path| {
        let r = read(path);
        part(&mut reads, path.as_bytes());
        reads.push(r.is_err() as u8);
        match &r {
            Ok(bytes) => part(&mut reads, bytes),
            Err(e) => part(&mut reads, e.to_string().as_bytes()),
        }
        r
    });
    let out = plan_wire(&result);
    send(4, &serde_json::to_vec(files).unwrap(), &reads, &out);
    result
}
fn archive(entries: &[Entry]) -> Vec<u8> {
    let mut out = vec![];
    for e in entries {
        for v in [
            e.id.name.as_bytes(),
            &pack(e.input),
            e.record.as_bytes(),
            &pack(e.repaired),
        ] {
            part(&mut out, v)
        }
    }
    out
}
fn observed(entries: &[Entry], failures: &[String]) {
    send(7, &archive(entries), b"", failures.join("\n\n").as_bytes())
}
fn page(text: &str) {
    send(8, &archive(ENTRIES), b"", text.as_bytes());
}
fn extra() {
    let mut ids = String::new();
    for (i, e) in ENTRIES.iter().enumerate() {
        ids += &format!(
            "const DG_{}: u32={i}\n",
            e.id.name.to_ascii_uppercase().replace(['.', '-'], "_")
        );
        let d = e.diagnostic().unwrap();
        send(
            5,
            e.record.as_bytes(),
            b"",
            &serde_json::to_vec(&d).unwrap(),
        );
        send(
            9,
            &archive(std::slice::from_ref(e)),
            b"",
            e.explain().as_bytes(),
        );
    }
    ids += &format!("const DG_ID_BUDGET: u64={}\n", rust::catalog::ID_BUDGET);
    send(10, b"", b"", ids.as_bytes());
    send(11, b"", b"", rust::RECORD_SCHEMA.as_bytes());
    let mut x = 749u32;
    for len in [1, 55, 56, 63, 64, 65, 127, 128, 129, 255] {
        let bytes: Vec<u8> = (0..len)
            .map(|_| {
                x = x.wrapping_mul(1664525).wrapping_add(1013904223);
                (x >> 16) as u8
            })
            .collect();
        revision(&bytes);
        in_text(
            "f",
            "ab\né😀\n",
            usize::try_from(x % 12).unwrap(),
            usize::try_from((x >> 10) % 10).unwrap(),
        );
        let file = FileEdit {
            file: "e".into(),
            revision: rust::revision(&bytes),
            replacements: vec![Replacement {
                start: 0,
                end: 1,
                text: "".into(),
            }],
        };
        let other = FileEdit {
            file: "b".into(),
            revision: "bad".into(),
            replacements: vec![],
        };
        let _ = plan_edits(&[&file, &other], |_| Ok::<_, String>(bytes.clone()));
    }
    render_argv(&[
        "".into(),
        "a'b".into(),
        "a\nb".into(),
        "ok_+:/.=@%-,".into(),
    ]);
    let d = Diagnostic::new(rust::ids::CLI_UNKNOWN_VERB, "test")
        .host_fact("host", "fact")
        .related(in_text("f", "x", 0, 1), "note")
        .consequence(Diagnostic::new(rust::ids::CLI_UNKNOWN_VERB, "child"));
    render(&d);
    builders();
    let mut inventory = vec![];
    let mut schedule = vec![];
    for row in ENTRIES {
        part(&mut inventory, row.id.name.as_bytes());
        part(&mut schedule, row.id.name.as_bytes());
        for (kind, path) in [(2, "input"), (1, "record.json"), (2, "repaired")] {
            schedule.push(kind);
            part(&mut schedule, format!("{}/{path}", row.id.name).as_bytes());
        }
    }
    send(22, &inventory, b"", b"");
    send(24, b"", b"", &schedule);
    render_argv(&["09AZaz".into()]);
    render(
        &d.clone()
            .consequence(Diagnostic::new(rust::ids::CLI_UNKNOWN_VERB, "second")),
    );
    for pairs in [
        [(2, 3), (0, 1)],
        [(1, 1), (1, 2)],
        [(1, 1), (2, 2)],
        [(0, 1), (2, 2)],
    ] {
        let file = FileEdit {
            file: "f".into(),
            revision: rust::revision(b"abc"),
            replacements: pairs
                .into_iter()
                .map(|(start, end)| Replacement {
                    start,
                    end,
                    text: "x".into(),
                })
                .collect(),
        };
        let _ = plan_edits(&[&file], |_| Ok::<_, String>(b"abc".to_vec()));
    }
    for level in [
        Applicability::MachineApplicable,
        Applicability::PossiblyWrong,
        Applicability::None,
    ] {
        send(19, &[level as u8 + 1], b"", level.describe().as_bytes());
    }
    let large = usize::try_from(u32::MAX).unwrap() + 1;
    in_text("f", "é", large, usize::MAX);
    in_text("f", "é", 1, 2);
    // The same invalid ranges compete with read, revision and overlap errors.
    let mut file = FileEdit {
        file: "f".into(),
        revision: "bad".into(),
        replacements: [(0, 2), (1, 3), (1, 0), (3, 4), (large, usize::MAX)]
            .into_iter()
            .map(|(start, end)| Replacement {
                start,
                end,
                text: "x".into(),
            })
            .collect(),
    };
    let _ = plan_edits(&[&file], |_| Err("missing"));
    let _ = plan_edits(&[&file], |_| Ok::<_, String>(b"abc".to_vec()));
    file.revision = rust::revision(b"abc");
    let _ = plan_edits(&[&file], |_| Ok::<_, String>(b"abc".to_vec()));
    file.replacements.truncate(2);
    let _ = plan_edits(&[&file], |_| Ok::<_, String>(b"abc".to_vec()));
    reviewer();
    host_values();
    let data = archive(ENTRIES);
    send(15, &data, b"", ids.as_bytes());
    vector(format!("dg_runtime_sources(data: {})", blob(&data)));
    fixture_paths();
}

fn builders() {
    use rust::{ids, Applicability::*, Diagnostic, Fix};
    let mut d = Diagnostic::new(ids::CLI_MISSING_VERB, "α");
    let json = |d: &Diagnostic| serde_json::to_vec(d).unwrap();
    send(14, d.id.as_bytes(), "α".as_bytes(), &json(&d));
    let r = rust::Range::in_text("x", "1é", 1, 2);
    let range = serde_json::to_vec(&r).unwrap();
    let mut modify = |op: u32, field: Vec<u8>, next: fn(Diagnostic) -> Diagnostic| {
        let before = json(&d);
        d = next(d.clone());
        send(op, &before, &field, &json(&d));
    };
    modify(30, range, |d| {
        d.range(rust::Range::in_text("x", "1é", 1, 2))
    });
    modify(31, br#""a""#.to_vec(), |d| d.lost("a"));
    modify(32, br#""b""#.to_vec(), |d| d.expected("b"));
    modify(33, br#""c""#.to_vec(), |d| d.actual("c"));
    modify(34, br#"{"host":"h","fact":"f"}"#.to_vec(), |d| {
        d.host_fact("h", "f")
    });
    modify(
        35,
        serde_json::to_vec(&rust::Related {
            range: r,
            note: "z".into(),
        })
        .unwrap(),
        |d| d.related(rust::Range::in_text("x", "1é", 1, 2), "z"),
    );
    let cmd = Fix::command("go", PossiblyWrong, ["a", "b"]);
    let edit = Fix::edit("e", MachineApplicable, vec![]);
    modify(36, serde_json::to_vec(&cmd).unwrap(), |d| {
        d.fix(Fix::command("go", PossiblyWrong, ["a", "b"]))
    });
    modify(
        37,
        json(&Diagnostic::new(ids::CLI_MISSING_VERB, "x")),
        |d| d.consequence(Diagnostic::new(ids::CLI_MISSING_VERB, "x")),
    );
    send(
        38,
        br#"["go","possibly-wrong"]"#,
        br#"["a","b"]"#,
        &serde_json::to_vec(&cmd).unwrap(),
    );
    send(
        39,
        br#"["e","machine-applicable"]"#,
        b"[]",
        &serde_json::to_vec(&edit).unwrap(),
    );
    let mut bytes = vec![];
    part(&mut bytes, b"alias");
    bytes.extend(b"abc");
    let f = FileEdit {
        file: "other".into(),
        revision: rust::revision(b"abc"),
        replacements: vec![],
    };
    let p = rust::plan_file("alias", b"abc", &[&f]).unwrap();
    let mut out = vec![b'P'];
    for v in [
        p.file.as_bytes(),
        p.before.as_bytes(),
        p.after.as_bytes(),
        &p.bytes,
    ] {
        part(&mut out, v)
    }
    send(13, &serde_json::to_vec(&[f]).unwrap(), &bytes, &out);
    let files = [
        FixtureFile {
            path: "a",
            bytes: b"\xff\n",
        },
        FixtureFile {
            path: "z",
            bytes: b"b",
        },
    ];
    send(
        17,
        &pack(&files),
        b"",
        rust::catalog::show_files(&files).as_bytes(),
    );
    let sorted = pack(&files);
    let mut reversed = files;
    reversed.reverse();
    send(21, &pack(&reversed), b"", &sorted);
    let cmd = [FixtureFile {
        path: "command",
        bytes: b"a\xf0\x90\x80b \r\n",
    }];
    send(
        17,
        &pack(&cmd),
        b"",
        rust::catalog::show_files(&cmd).as_bytes(),
    );
    let custom = rust::Id {
        name: "example.other",
        class: rust::Class::Internal,
        severity: rust::Severity::Warning,
        title: "custom",
    };
    send(
        23,
        &serde_json::to_vec(&(custom.name, custom.class, custom.severity)).unwrap(),
        b"m",
        &json(&Diagnostic::new(custom, "m")),
    );
    let mut paths = vec![];
    let make = |name: &str| FileEdit {
        file: name.to_owned(),
        revision: rust::revision(b""),
        replacements: vec![],
    };
    let files = [make("z"), make("a"), make("z")];
    rust::plan_edits(&files.iter().collect::<Vec<_>>(), |path| {
        part(&mut paths, path.as_bytes());
        Ok::<_, String>(vec![])
    })
    .unwrap();
    send(12, &serde_json::to_vec(&files).unwrap(), b"", &paths);
    for (index, level) in [MachineApplicable, PossiblyWrong, None].iter().enumerate() {
        send(19, &[1 + index as u8], b"", level.describe().as_bytes());
    }
    send(18, custom.name.as_bytes(), b"", custom.doc().as_bytes());
    let id = ENTRIES.last().unwrap().id.name;
    let item = rust::catalog::find(id).unwrap();
    let index = ENTRIES.iter().position(|e| e.id == item.id).unwrap();
    send(20, id.as_bytes(), b"", index.to_string().as_bytes());
    let entry = Entry {
        id: custom,
        layer: "mine",
        rule: "custom rule",
        input: &[],
        record: "{invalid}  ",
        repaired: &[],
    };
    let metadata = serde_json::to_vec(&(
        custom.class,
        custom.severity,
        custom.title,
        entry.layer,
        entry.rule,
    ))
    .unwrap();
    send(
        9,
        &archive(std::slice::from_ref(&entry)),
        &metadata,
        entry.explain().as_bytes(),
    );
}

fn reviewer() {
    std::fs::write(
        std::env::var("PROBE_ANSWERS").unwrap(),
        adapter_probe::exercise(|_, _| {}),
    )
    .unwrap();
    let id = ids::FIX_EDIT_INVALID;
    let json = |d: &Diagnostic| serde_json::to_vec(d).unwrap();
    static INPUT: &[FixtureFile] = &[FixtureFile {
        path: "a.txt",
        bytes: b"hello\nworld\n",
    }];
    for msg in [
        "line1\r\nline2",
        "line1\nline2",
        "line1\rline2",
        "\r\n\r\n",
        "end\r",
    ] {
        let d = Diagnostic::new(id, msg);
        let entry = Entry {
            id,
            layer: "test",
            rule: "a rule",
            input: INPUT,
            record: String::from_utf8(json(&d)).unwrap().leak(),
            repaired: &[],
        };
        let metadata =
            serde_json::to_vec(&(id.class, id.severity, id.title, entry.layer, entry.rule))
                .unwrap();
        send(
            9,
            &archive(std::slice::from_ref(&entry)),
            &metadata,
            entry.explain().as_bytes(),
        );
    }
    for depth in [62, 63, 64, 70] {
        let mut d = Diagnostic::new(id, "root");
        for _ in 0..depth {
            d = Diagnostic::new(id, "outer").consequence(d);
        }
        let data = json(&d);
        let leaf = Diagnostic::new(id, "leaf");
        let child = json(&leaf);
        let rendered = rust::render(&d);
        let next = json(&d.consequence(leaf));
        for (op, aux, want) in [
            (3, &b""[..], rendered.as_bytes()),
            (37, &child[..], next.as_slice()),
        ] {
            vector(format!(
                "dg_deep(op: {op}, s: {}, aux: {}, want: {})",
                blob(&data),
                blob(aux),
                blob(want)
            ));
        }
        match serde_json::from_slice::<Diagnostic>(&data) {
            Ok(v) => send(5, &data, b"", &json(&v)),
            Err(_) => vector(format!("dg_refusal(op: 5, s: {}, aux: b\"\")", blob(&data))),
        }
    }
    let d = Diagnostic::new(id, "probe");
    let base = String::from_utf8(json(&d)).unwrap();
    for msg in [
        r"\t\u000b",
        r"\uDBFF\uDFFF",
        r"\uD800\uDC00",
        r"\uDBFF\uE000",
        r"\uD800\uDBFF",
    ] {
        let wire = base.replace("probe", msg);
        match serde_json::from_str::<Diagnostic>(&wire) {
            Ok(v) => send(5, wire.as_bytes(), b"", &json(&v)),
            Err(_) => vector(format!(
                "dg_refusal(op: 5, s: {}, aux: b\"\")",
                blob(wire.as_bytes())
            )),
        }
    }
    for bytes in [b"\xed\xa0\x80".as_slice(), b"\xed\x9f\xbf", b"\xed\xbf\xbf"] {
        let files = &[FixtureFile { path: "f", bytes }];
        send(
            17,
            &pack(files),
            b"",
            rust::catalog::show_files(files).as_bytes(),
        );
    }

    for bytes in [
        b"\r\n".as_slice(),
        b"\r",
        b"\n",
        b"a\r\n",
        b"\r\nb",
        b"\r\r\n",
    ] {
        let files = &[FixtureFile { path: "p", bytes }];
        send(
            17,
            &pack(files),
            b"",
            rust::catalog::show_files(files).as_bytes(),
        );
    }
    for msg in [r"\f", r"\u000c", r"\r"] {
        let wire = base.replace("probe", msg);
        let d = serde_json::from_str::<Diagnostic>(&wire).unwrap();
        send(5, wire.as_bytes(), b"", &json(&d));
    }
}

fn host_values() {
    use exact_diag::{Action, Class, HostFact, Range, Related, Severity};
    use typed::encode;
    let json = |d: &Diagnostic| serde_json::to_vec(d).unwrap();
    let id = ids::FIX_EDIT_INVALID;
    let d = Diagnostic::new(id, "a\n🦀\0\"");
    let range = Range {
        file: "é".into(),
        start: 0,
        end: usize::MAX,
        line: 1,
        column: 2,
    };
    let edit = FileEdit {
        file: "p".into(),
        revision: rust::revision(b"x"),
        replacements: vec![Replacement {
            start: 0,
            end: 1,
            text: "é".into(),
        }],
    };
    let levels = [
        Applicability::MachineApplicable,
        Applicability::PossiblyWrong,
        Applicability::None,
    ];
    let mut labels = Vec::new();
    for (index, level) in levels.into_iter().enumerate() {
        let mut bounds = (labels.len() as u32).to_le_bytes().to_vec();
        labels.extend(level.describe().as_bytes());
        bounds.extend((labels.len() as u32).to_le_bytes());
        send(83, &[index as u8 + 1], &[], &bounds);
        let title = encode(&("fix", level));
        let argv = ["a".to_owned(), "b".to_owned()];
        let cmd = Fix::command("fix", level, argv.clone());
        send(102, &title, &encode(&argv[..]), &encode(&cmd));
        let fix = Fix::edit("fix", level, vec![edit.clone()]);
        send(103, &title, &encode(&vec![edit.clone()]), &encode(&fix));
        let mut rich = d
            .clone()
            .range(range.clone())
            .lost("中")
            .expected("e")
            .actual("a")
            .related(range.clone(), "note")
            .host_fact("arm", "x")
            .fix(cmd)
            .fix(fix)
            .consequence(d.clone())
            .consequence(d.clone().consequence(d.clone()));
        for (class, severity) in [
            (Class::Finding, Severity::Warning),
            (Class::Environment, Severity::Error),
            (Class::Usage, Severity::Error),
            (Class::Internal, Severity::Error),
        ] {
            rich.class = class;
            rich.severity = severity;
            let bytes = encode(&rich);
            assert_eq!(typed::receive::<Diagnostic>(&bytes), rich);
            send(69, &json(&rich), &[], &bytes);
            send(67, &bytes, &[], rust::render(&rich).as_bytes());
            send(
                101,
                &encode(&d),
                &bytes,
                &encode(&d.clone().consequence(rich.clone())),
            );
        }
    }
    send(105, &[], &[], &labels);
    send(
        87,
        &encode(&(id.name, id.class, id.severity)),
        d.message.as_bytes(),
        &encode(&d),
    );
    send(
        94,
        &encode(&d),
        &encode(&range),
        &encode(&d.clone().range(range.clone())),
    );
    send(95, &encode(&d), &encode(""), &encode(&d.clone().lost("")));
    send(
        96,
        &encode(&d),
        &encode("e"),
        &encode(&d.clone().expected("e")),
    );
    send(
        97,
        &encode(&d),
        &encode("a"),
        &encode(&d.clone().actual("a")),
    );
    send(
        98,
        &encode(&d),
        &encode(&HostFact {
            host: "p".into(),
            fact: "b".into(),
        }),
        &encode(&d.clone().host_fact("p", "b")),
    );
    send(
        99,
        &encode(&d),
        &encode(&Related {
            range: range.clone(),
            note: "".into(),
        }),
        &encode(&d.clone().related(range, "")),
    );
    let f = Fix {
        title: "run".into(),
        applicability: levels[0],
        action: Action::Command { argv: vec![] },
    };
    send(100, &encode(&d), &encode(&f), &encode(&d.clone().fix(f)));
    let mut fields = serde_json::to_value(&d).unwrap();
    let seq = serde_json::Value::Array(
        [
            "id",
            "class",
            "severity",
            "message",
            "range",
            "lost",
            "expected",
            "actual",
            "related",
            "host_fact",
            "fixes",
            "doc",
            "consequences",
        ]
        .iter()
        .map(|key| fields[*key].take())
        .collect(),
    );
    for raw in [
        seq.clone(),
        serde_json::json!([]),
        serde_json::json!([null]),
        {
            let mut extra = seq;
            extra.as_array_mut().unwrap().push(serde_json::Value::Null);
            extra
        },
    ] {
        let s = serde_json::to_vec(&raw).unwrap();
        if let Ok(value) = serde_json::from_slice::<Diagnostic>(&s) {
            send(5, &s, &[], &json(&value));
        } else {
            vector(format!("dg_refusal(op: 5, s: {}, aux: b\"\")", blob(&s)));
        }
    }
    for depth in [62, 63, 64, 70] {
        let mut root = d.clone();
        for _ in 0..depth {
            root = d.clone().consequence(root);
        }
        let frame = encode(&root);
        assert_eq!(typed::receive::<Diagnostic>(&frame), root);
        vector(format!(
            "dg_deep(op: 67, s: {}, aux: b\"\", want: {})",
            blob(&frame),
            blob(rust::render(&root).as_bytes())
        ));
        let next = root.consequence(d.clone());
        vector(format!(
            "dg_deep(op: 101, s: {}, aux: {}, want: {})",
            blob(&frame),
            blob(&encode(&d)),
            blob(&encode(&next))
        ));
    }
    let mut chain = d.clone();
    for _ in 0..70 {
        chain = d.clone().consequence(chain);
    }
    let location = Range::in_text("x", "z", 0, 1);
    vector(format!(
        "dg_deep(op: 30, s: {}, aux: {}, want: {})",
        blob(&json(&chain)),
        blob(&serde_json::to_vec(&location).unwrap()),
        blob(&json(&chain.range(location)))
    ));
    for bytes in [
        b"".as_slice(),
        b"\x00",
        b"\x11",
        b"\x01",
        b"\x01\x01\0\0\0\xff",
        b"\x02\0\0\0\0\0\0\0",
        b"\x03\0\0\0",
        b"\x03\x01\0\0\0",
        b"\x03\0\0\0\0\0",
        b"\x04\0\0\0\0",
    ] {
        vector(format!(
            "dg_refusal(op: 66, s: {}, aux: b\"\")",
            blob(bytes)
        ));
    }
    for text in [vec![], vec![String::new()], vec!["é".to_string()]] {
        send(66, &encode(&text), &[], rust::render_argv(&text).as_bytes());
    }
}

// Build scripts order raw PathBufs before converting them for display.
fn fixture_paths() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt, path::PathBuf};
    fn frame(dst: &mut Vec<u8>, data: &[u8]) {
        dst.extend((data.len() as u32).to_le_bytes());
        dst.extend(data);
    }
    for names in [
        vec![&b"a/b.rs"[..], b"a.rs"],
        vec![b"src/lib.rs", b"src-old.txt"],
        vec![b"x/y", b"x-y", b"x.y", b"x0"],
        vec![b"x0", b"x.y", b"x-y", b"x/y"],
        vec![b"a/b-z", b"a/b/z", b"a/b/aa", b"a.b", b"a/b.z"],
        vec![b"ok.txt", b"bad\xff.txt"],
        vec![b"\xff", b"\xfe", b"\xef\xbf\xbd", b"\xf0\x90\x80", b"\xed\xa0\x80"],
        vec![b"z\\a", b"z/a", b"z-a", b"z", b"z0"],
        vec![b"b", b"a", b"c", b"aa", b"aa/b", b"ab", b"aa.a"],
    ] {
        let mut input = vec![];
        let mut rows = vec![];
        for (i, name) in names.iter().enumerate() {
            frame(&mut input, name);
            frame(&mut input, &[i as u8]);
            rows.push((PathBuf::from(OsStr::from_bytes(name)), i as u8));
        }
        rows.sort_by(|a, b| a.0.cmp(&b.0));
        let mut output = vec![];
        for (path, value) in rows {
            frame(&mut output, path.to_string_lossy().replace('\\', "/").as_bytes());
            frame(&mut output, &[value]);
        }
        send(21, &input, &[], &output);
    }
    send(25, b"\x00\x01\x04\0\0\0a\xff.x", b"sub\xfe", b"\x01\x09\0\0\0sub\xfe/a\xff.x");
}
