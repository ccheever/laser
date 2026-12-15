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
fn part(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend((bytes.len() as u32).to_le_bytes());
    out.extend(bytes)
}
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
    let mut out = vec![];
    match &result {
        Ok(plans) => {
            for p in plans {
                out.push(b'P');
                for v in [
                    p.file.as_bytes(),
                    p.before.as_bytes(),
                    p.after.as_bytes(),
                    &p.bytes,
                ] {
                    part(&mut out, v)
                }
            }
        }
        Err(errors) => {
            for e in errors {
                let (kind, file, detail) = match e {
                    EditError::Unreadable { file, error } => (b'U', file, vec![error.clone()]),
                    EditError::Stale {
                        file,
                        expected,
                        actual,
                    } => (b'S', file, vec![expected.clone(), actual.clone()]),
                    EditError::OutOfRange {
                        file,
                        start,
                        end,
                        len,
                    } => (
                        b'R',
                        file,
                        vec![start.to_string(), end.to_string(), len.to_string()],
                    ),
                    EditError::Overlap {
                        file,
                        first,
                        second,
                    } => (
                        b'O',
                        file,
                        [first.0, first.1, second.0, second.1]
                            .map(|v| v.to_string())
                            .to_vec(),
                    ),
                };
                out.push(kind);
                part(&mut out, file.as_bytes());
                for v in detail {
                    part(&mut out, v.as_bytes())
                }
            }
        }
    }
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
        in_text("f", "ab\né😀\n", x as usize % 12, (x >> 10) as usize % 10);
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
}
