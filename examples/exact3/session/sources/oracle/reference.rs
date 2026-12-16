use contract_syntax::Span;
use exact_session::authored::{Shift, Sources};
use exact_session_host::{
    revision_of,
    selection::{Identity, Place, SourceIdentity},
};
use serde_json::json;

fn movements() {
    for (line, col, end) in [
        (0, 0, 1),
        (1, 0, u32::MAX),
        (2, 0, 1),
        (2, u32::MAX, 1),
        (2, 1, u32::MAX - 1),
        (u32::MAX, u32::MAX, 0),
    ] {
        let mut span = Span::default();
        span.line = line;
        span.col = col;
        span.end_col = end;
        let s = "a\nb";
        println!("{}", json!(["range", s, line, col, end, Shift::range(s, span)]));
    }
    for s in ["", "a\nbé\n", "☃\r\nα\nxyz", "x", "line\n\nend"] {
        for line in [1, 2, 3, 7] {
            let mut span = Span::default();
            span.line = line;
            span.col = 2;
            span.end_col = 6;
            println!(
                "{}",
                json!([
                    "range",
                    s,
                    line,
                    span.col,
                    span.end_col,
                    Shift::range(s, span)
                ])
            );
        }
    }
    for (a, b, first, last) in [
        ("abcdef", "abXYZcdef", 2, 2),
        ("abcde", "ae", 1, 4),
        ("abcde", "aλbcde", 1, 1),
        ("abcde", "aPQe", 1, 4),
        ("abcde", "aXYZe", 1, 4),
        ("xx", "", 0, 2),
        ("", "new", 0, 0),
        ("abc", "abc", 1, 2),
    ] {
        let shift = Shift::new("x", a, b, [first, last]);
        let before = revision_of(&[], a.as_bytes());
        let after = revision_of(&[], b.as_bytes());
        for reverse in [false, true] {
            for mode in 0..8 {
                let current = if reverse { &after } else { &before };
                let pair = |slot| {
                    let (p, q) = match mode {
                        0 => (0, 7),
                        1 => (last, last + 2),
                        2 => (0, 1),
                        3 => (first, last),
                        4 if slot == 1 => (first, first + 1),
                        5 if slot == 2 => (first, first + 1),
                        _ => (4, 7),
                    };
                    let file = if mode == 6 && slot != 2 { "y" } else { "x" };
                    let rev = if mode == 7 && slot != 1 {
                        "old"
                    } else {
                        current
                    };
                    (
                        Place {
                            file: file.into(),
                            start: p,
                            end: q,
                        },
                        rev.to_owned(),
                    )
                };
                let caller = |i| {
                    let (place, revision) = pair(i);
                    SourceIdentity {
                        place,
                        revision,
                        slice: Some("unique".into()),
                    }
                };
                let (place, revision) = pair(0);
                let mut id = Identity {
                    place,
                    revision,
                    use_id: Some(1),
                    call: Some(caller(1)),
                    enclosing: Some(vec![caller(2)]),
                    keys: vec![],
                    anchor: None,
                };
                let old = id.clone();
                let result = if reverse {
                    shift.revert(&mut id)
                } else {
                    shift.apply(&mut id)
                };
                println!(
                    "{}",
                    json!([
                        "shift",
                        a,
                        b,
                        first,
                        last,
                        reverse,
                        before,
                        after,
                        old,
                        id,
                        result.err()
                    ])
                );
            }
        }
    }
}
fn graphs() {
    let fixture =
        include_str!("../../contract/cli/tests/fixtures/standard_modules/clipboard.contract");
    let app = tempfile::tempdir().unwrap();
    let entry = app.path().join("app.contract");
    std::fs::write(&entry, fixture).unwrap();
    let graph = contract::source_graph(&entry);
    assert!(graph.errors.is_empty());
    let pin = graph
        .sources
        .iter()
        .find(|s| matches!(s.origin, contract::Origin::Pinned(_)))
        .unwrap();
    assert!(!pin.path.starts_with(app.path()));
    let mut snapshot = Sources::read(app.path()).unwrap();
    println!(
        "{}",
        json!([
            "pin",
            fixture,
            snapshot.text("app.contract"),
            snapshot.name_at(&pin.path),
            snapshot.revision(),
            snapshot.publication_contract_revision().unwrap()
        ])
    );
    for found in fixture::mounted() {
        let result = snapshot.mounted_identity(&found);
        println!("{}", json!(["identity", fixture, found, result.err()]));
    }
    for text in [fixture.as_bytes(), b"changed", b"\xff", b""] {
        std::fs::write(&entry, text).unwrap();
        for edited in [None, Some("app.contract"), Some("other")] {
            println!(
                "{}",
                json!([
                    "check",
                    fixture,
                    text,
                    edited,
                    snapshot.check_files_except(edited).err()
                ])
            );
        }
    }
    for (name, text) in [
        ("app.forma", "forma palette"),
        ("z.contract", "node"),
        ("a.contract", "😀\n"),
        ("nested/data.json", "[1]"),
        ("z.contract", "second"),
        ("nested/test.forma", ""),
        ("app.contract", "updated\n"),
        ("a.contract", ""),
    ] {
        let prev = snapshot.revision().to_owned();
        snapshot.accept(name, text);
        println!(
            "{}",
            json!([
                "accept",
                name,
                text,
                snapshot.revision(),
                snapshot.publication_contract_revision().unwrap(),
                snapshot.text(name),
                snapshot.verify(&prev, name).err()
            ])
        );
    }
}
mod fixture;
mod manifest;
fn readers() {
    use exact_session::Provenance;
    use exact_session_host::SourcePosition;
    let (_app, mut engine) = fixture::engine();
    for (file, line, col) in [
        ("", 0, 0),
        ("a:b", 1, 9),
        ("é/☃.contract", 4294967295, 4294967295),
    ] {
        let place = exact_core_engine::Place {
            file: file.to_owned(),
            line,
            col,
        };
        println!(
            "{}",
            json!(["position", file, line, col, place.to_string()])
        );
    }
    for id in 0..10 {
        if let Some(place) = engine.located(0, id) {
            println!(
                "{}",
                json!([
                    "position",
                    place.file,
                    place.line,
                    place.col,
                    Provenance::located(&mut engine, 0, id)
                ])
            );
        }
    }
    let mut resolved = 0;
    for col in [
        None,
        Some(0),
        Some(5),
        Some(7),
        Some(10),
        Some(12),
        Some(120),
    ] {
        let q = SourcePosition {
            file: "badge.contract".into(),
            line: 5,
            col,
        };
        let got = Provenance::mounted_at(&engine, &q);
        let host = engine.mounted_at(&q.file, q.line, col.unwrap_or(5));
        resolved += usize::from(got.is_some());
        println!("{}", json!(["mounted", col, host.is_some(), got.is_some()]));
    }
    assert!(resolved > 0);
    let mut callers = 0;
    for i in 0..8 {
        let raw = engine.enclosing_callers(i);
        let result = Provenance::enclosing_callers(&engine, i);
        if let Some(paths) = raw {
            let paths: Vec<_> = paths
                .map(|(path, bounds)| (path.as_os_str().as_encoded_bytes().to_vec(), bounds))
                .collect();
            println!("{}", json!(["callers", paths, result]));
            callers += 1;
        } else {
            assert!(result.is_none());
        }
    }
    assert!(callers > 0);
}
fn main() {
    readers();
    for input in manifest::cases() {
        println!("{}", json!(["manifest", input, manifest::expected(input)]));
    }
    movements();
    graphs();
}
