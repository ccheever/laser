use crate::{authored as a, provenance as p, ses_bindings::ENTRIES, Ordering, SKIP};
use contract_syntax::Span;
use exact_core_engine::CoreEngine;
use exact_engine_api::Engine;
use exact_session::{authored as stock, Provenance};
use exact_session_host::{selection::Place, SourcePosition};
use std::path::Path;

fn verify(dir: &Path, engine: &CoreEngine) {
    let before = "component Hello\n  view\n    text \"One\"\n";
    let after = before.replace("One", "Three");
    let file = "app.contract";
    let path = dir.join(file);
    std::fs::write(&path, before).unwrap();
    let mut r = stock::Sources::read(dir).unwrap();
    let mut k = a::Sources::read(dir).unwrap();
    assert_eq!(r.text(file), k.text(file));
    assert_eq!(r.revision(), k.revision());
    assert_eq!(r.verify("x", file), k.verify("x", file));
    let place = Place {
        file: file.into(),
        start: 35,
        end: 38,
    };
    let mut id = r.identity(place, vec![], None).unwrap();
    assert_eq!(r.resolve(&id), k.resolve(&id));
    let mut s = Span::default();
    s.line = 3;
    s.col = 11;
    s.end_col = 14;
    let range = stock::Shift::range(before, s);
    assert_eq!(a::Shift::range(before, s), range);
    let shift = stock::Shift::new(file, before, &after, range);
    let moved =
        a::Shift::new(file, before, &after, range).with_graph(Some(("one".into(), "two".into())));
    assert_eq!(moved.advance_graph("one"), "two");
    let mut candidate = id.clone();
    shift.apply(&mut id).unwrap();
    moved.apply(&mut candidate).unwrap();
    assert!(id == candidate);
    shift.revert(&mut id).unwrap();
    moved.revert(&mut candidate).unwrap();
    assert!(id == candidate);
    std::fs::write(&path, &after).unwrap();
    assert_eq!(r.check_files_except(None), k.check_files_except(None));
    assert_eq!(
        r.check_files_except(Some(file)),
        k.check_files_except(Some(file))
    );
    r.accept(file, &after);
    k.accept(file, &after);
    assert_eq!(r.revision(), k.revision());
    assert_eq!(r.resolve(&id), k.resolve(&id));
    std::fs::remove_file(&path).unwrap();
    assert_eq!(r.check_files_except(None), k.check_files_except(None));
    let mut found = 0;
    for col in [None, Some(0), Some(5), Some(7), Some(10), Some(12)] {
        let q = SourcePosition {
            file: "badge.contract".into(),
            line: 5,
            col,
        };
        let expected = Provenance::mounted_at(engine, &q);
        found += usize::from(expected.is_some());
        assert_eq!(
            serde_json::to_value(expected).unwrap(),
            serde_json::to_value(p::mounted_at(engine, &q)).unwrap()
        );
    }
    assert!(found > 0);
    let mut calls = 0;
    for i in 0..8 {
        let expected = Provenance::enclosing_callers(engine, i);
        calls += usize::from(expected.is_some());
        assert_eq!(expected, p::enclosing_callers(engine, i));
    }
    assert!(calls > 0);
}

pub fn missing_calls() {
    let app = tempfile::tempdir().unwrap();
    let entry = app.path().join("app.contract");
    std::fs::write(
        &entry,
        "use WrapA from \"./a.contract\"\nuse WrapB from \"./b.contract\"\ncomponent App\n  view\n    column\n      WrapA()\n      WrapB()\n",
    )
    .unwrap();
    std::fs::write(
        app.path().join("a.contract"),
        "use Badge from \"./badge.contract\"\ncomponent WrapA\n  view\n    Badge(id=\"a\")\n",
    )
    .unwrap();
    std::fs::write(
        app.path().join("b.contract"),
        "use Badge from \"./badge.contract\"\ncomponent WrapB\n  view\n    Badge(id=\"b\")\n",
    )
    .unwrap();
    std::fs::write(
        app.path().join("badge.contract"),
        "component Badge\n  props\n    id: string\n  view\n    text id testId=id\n",
    )
    .unwrap();
    let mut engine = CoreEngine::from_app(&entry, 1).unwrap();
    engine.open("/").unwrap();
    let scratch = tempfile::tempdir().unwrap();
    let probe = || verify(scratch.path(), &engine);
    probe();
    if SKIP.load(Ordering::SeqCst) != 0 {
        return;
    }
    for (i, name) in ENTRIES.iter().enumerate() {
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .arg((i + 1).to_string())
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&out.stderr);
        assert!(
            err.contains(&format!("omitted {name}"))
                && err.contains("panicked at")
                && !out.status.success(),
            "missed {name}: {err}"
        );
        println!("{name}");
    }
    probe();
}
