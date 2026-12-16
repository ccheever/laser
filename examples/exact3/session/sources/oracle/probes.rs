use crate::{authored as a, provenance as p, ses_bindings::ENTRIES, Ordering, SKIP};
use contract_syntax::Span;
use exact_core_engine::CoreEngine;
use exact_session::{authored as stock, Provenance};
use exact_session_host::{selection::Place, SourcePosition};
use std::path::Path;

fn verify(dir: &Path, engine: &mut CoreEngine) {
    let design = tempfile::tempdir().unwrap();
    let app = design.path();
    std::fs::write(
        app.join("app.contract"),
        "component App\n  view\n    text \"Hello\"\n",
    )
    .unwrap();
    std::fs::write(app.join("app.json"), r#"{"forma":"z.forma"}"#).unwrap();
    std::fs::write(app.join("z.forma"), "forma theme\n").unwrap();
    let mut original = stock::Sources::read(app).unwrap();
    let mut linked = a::Sources::read(app).unwrap();
    assert_eq!(original.root(), linked.root());
    assert_eq!(original.app_design(), linked.app_design());
    assert!(original.app_design().unwrap().is_some());
    for name in ["a.contract", "zzz", "app.forma", "z.forma", "app.contract"] {
        original.accept(name, name);
        linked.accept(name, name);
        assert_eq!(original.app_design(), linked.app_design());
        assert_eq!(original.revision(), linked.revision());
        assert_eq!(original.text(name), linked.text(name));
    }
    std::fs::write(app.join("z.forma"), [255]).unwrap();
    let bad = stock::Sources::read(app).unwrap();
    let projected = a::Sources::read(app).unwrap();
    assert!(bad.app_design().is_err());
    assert_eq!(bad.app_design(), projected.app_design());
    let before = "component Hello\n  view\n    text \"One\"\n";
    let after = before.replace("One", "Three");
    let file = "app.contract";
    let path = dir.join(file);
    std::fs::write(&path, before).unwrap();
    let mut r = stock::Sources::read(dir).unwrap();
    let mut k = a::Sources::read(dir).unwrap();
    assert_eq!(r.text(file), k.text(file));
    assert_eq!(
        r.publication_contract_revision(),
        k.publication_contract_revision()
    );
    assert_eq!(r.local_imports(), k.local_imports());
    for query in [
        &path,
        &path.join("."),
        &dir.join("./app.contract"),
        &dir.join("unknown"),
    ] {
        assert_eq!(r.name_at(query), k.name_at(query));
    }
    assert_eq!(r.revision(), k.revision());
    assert_eq!(r.verify("x", file), k.verify("x", file));
    for found in crate::fixture::mounted() {
        let original = r.mounted_identity(&found);
        let selected = k.mounted_identity(&found);
        assert!(original == selected, "mounted {found:?}");
    }
    let place = Place {
        file: file.into(),
        start: 35,
        end: 38,
    };
    let compare = crate::private::Sources::read(dir).unwrap();
    assert_eq!(compare.slice(&place), k.slice(&place));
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
    let moved = moved.with_held(Some((id.clone(), Some(String::from("held")))));
    assert!(moved.held() == Some(&(id.clone(), Some(String::from("held")))));
    let reference = crate::private::Shift::new(file, before, &after, range)
        .with_graph(Some(("one".into(), "two".into())));
    for label in ["one", "other", ""] {
        assert_eq!(moved.advance_graph(label), reference.advance_graph(label));
    }
    let mut candidate = id.clone();
    shift.apply(&mut id).unwrap();
    moved.apply(&mut candidate).unwrap();
    assert!(id == candidate);
    shift.revert(&mut id).unwrap();
    moved.revert(&mut candidate).unwrap();
    assert!(id == candidate);
    assert!(moved.held().unwrap().0 == id);
    for graph in [
        None,
        Some(("".into(), "".into())),
        Some(("one".into(), "one".into())),
    ] {
        let candidate = a::Shift::new(file, before, &after, range).with_graph(graph.clone());
        let reference = crate::private::Shift::new(file, before, &after, range).with_graph(graph);
        assert!(candidate.held().is_none());
        for text in ["", "one", "two"] {
            assert_eq!(candidate.advance_graph(text), reference.advance_graph(text));
        }
    }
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
    let literal = "component App\n  view\n    text \"One\" testId=\"needle\"\n";
    r.accept(file, literal);
    k.accept(file, literal);
    id.anchor = Some(("needle".into(), "text".into()));
    let rebound = r.resolve(&id).unwrap();
    assert_eq!(Ok(rebound), k.resolve(&id));
    let use_text = "component App\n  view\n    Badge()\n";
    r.accept(file, use_text);
    k.accept(file, use_text);
    let at = use_text.find("Badge").unwrap();
    let mut same = r.identity(id.place.clone(), vec![], None).unwrap();
    let mut unique = 0;
    for end in at + 1..=use_text.len() {
        same.use_id = Some(0);
        same.call = Some(exact_session_host::selection::SourceIdentity {
            place: Place {
                file: file.into(),
                start: at as u32,
                end: end as u32,
            },
            revision: "old".into(),
            slice: Some(use_text[at..end].to_owned()),
        });
        let result = r.resolve(&same);
        unique += usize::from(result.is_ok());
        assert_eq!(result, k.resolve(&same));
    }
    assert_eq!(unique, 1);
    let dep = dir.join("sub");
    std::fs::create_dir_all(&dep).unwrap();
    let badge = dep.join("badge.contract");
    std::fs::write(&badge, "component Badge\n  view\n    text \"Hello\"\n").unwrap();
    std::fs::write(dep.join("package.json"), br#"{"name":"example"}"#).unwrap();
    std::fs::write(
        &path,
        "use Badge from \"./sub/badge.contract\"\ncomponent App\n  view\n    Badge()\n",
    )
    .unwrap();
    let badge = badge.canonicalize().unwrap();
    let r = stock::Sources::read(dir).unwrap();
    let k = a::Sources::read(dir).unwrap();
    assert_eq!(r.name_at(&badge), Some("example/badge.contract"));
    assert_eq!(r.name_at(&badge), k.name_at(&badge));
    assert_eq!(r.revision(), k.revision());
    let mut contracts = crate::private::Sources::read(dir).unwrap();
    let mut live = k;
    for (name, content) in [
        ("app.forma", "style"),
        ("x.contract", "extra"),
        ("app.contract", "again"),
        ("a.json", "[]"),
    ] {
        contracts.accept(name, content);
        live.accept(name, content);
        assert_eq!(contracts.contract_revision(), live.contract_revision());
        assert_eq!(
            contracts.publication_contract_revision(),
            live.publication_contract_revision()
        );
    }
    let root = dir.canonicalize().unwrap();
    let update = vec![(
        badge,
        "component Badge\n  view\n    text \"Changed\"\n".to_owned(),
    )];
    let expected =
        crate::private::Sources::read_contracts(&root, &update, |e| e.to_string()).unwrap();
    let observed = a::Sources::read_contracts(&root, &update, |e| e.to_string()).unwrap();
    assert_eq!(expected.revision(), observed.revision());
    assert_eq!(expected.local_imports(), observed.local_imports());
    use exact_core_engine::Declaration;
    use p::Provenance as Linked;
    for turn in [0, 1, u64::MAX] {
        assert_eq!(
            Provenance::detail(engine, turn),
            Linked::detail(engine, turn)
        );
        for kind in [
            Declaration::Slot,
            Declaration::Action,
            Declaration::Resource,
        ] {
            assert_eq!(
                Provenance::declared(engine, kind, "missing"),
                Linked::declared(engine, kind, "missing")
            );
        }
    }
    let source = exact_engine_api::Source {
        file: 0,
        start: 0,
        end: 1,
    };
    assert_eq!(
        Provenance::place(engine, source),
        Linked::place(engine, source)
    );
    let one = Provenance::development_locations(engine).unwrap();
    let two = Linked::development_locations(engine).unwrap();
    assert!(std::ptr::eq(one.0, two.0));
    assert_eq!(one.1.is_some(), two.1.is_some());
    assert_eq!(
        Provenance::plain_mounts(engine),
        Linked::plain_mounts(engine)
    );
    assert_eq!(
        Provenance::excluded(engine, "missing"),
        Linked::excluded(engine, "missing")
    );
    let scene = Provenance::scene(engine);
    let sites = scene.iter().map(|n| n.site).collect::<Vec<_>>();
    assert_eq!(
        serde_json::to_value(&scene).unwrap(),
        serde_json::to_value(Linked::scene(engine)).unwrap()
    );
    assert_eq!(
        serde_json::to_value(Provenance::mounted(engine, &sites)).unwrap(),
        serde_json::to_value(Linked::mounted(engine, &sites)).unwrap()
    );
    assert_eq!(
        serde_json::to_value(Provenance::selection_scene(engine)).unwrap(),
        serde_json::to_value(Linked::selection_scene(engine)).unwrap()
    );
    let mut resolved = 0;
    for site in sites.into_iter().chain(0..10) {
        for kind in [0, 2, 255] {
            let at = Provenance::located(engine, kind, site);
            resolved += usize::from(at.is_some());
            assert_eq!(at, Linked::located(engine, kind, site));
        }
    }
    assert!(resolved > 0);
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
    let (_app, mut engine) = crate::fixture::engine();
    let scratch = tempfile::tempdir().unwrap();
    let mut probe = || verify(scratch.path(), &mut engine);
    probe();
    if SKIP.load(Ordering::SeqCst) != 0 {
        return;
    }
    for (i, name) in ENTRIES.iter().enumerate() {
        for (delta, action) in [(0, "omitted"), (1000, "replaced")] {
            challenge(i, name, delta, action, false);
        }
        println!("{name}");
    }
    probe();
}

pub fn challenge(i: usize, name: &str, delta: usize, action: &str, stock: bool) {
    let mut command = std::process::Command::new(std::env::current_exe().unwrap());
    if stock {
        command.env("SES_ORACLE_STOCK", name);
    }
    let out = command.arg((i + 1 + delta).to_string()).output().unwrap();
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains(&format!("{action} {name}"))
            && err.contains("panicked at")
            && !out.status.success(),
        "missed {action} {name}: {err}"
    );
}
