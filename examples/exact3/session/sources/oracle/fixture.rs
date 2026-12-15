use exact_core_engine::CoreEngine;
use exact_engine_api::Engine;

pub fn engine() -> (tempfile::TempDir, CoreEngine) {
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
    (app, engine)
}

pub fn mounted() -> Vec<exact_session_host::selection::Found> {
    use exact_engine_api::{ComponentUseSource, Mounted, Site, Source};
    use exact_session_host::selection::Found;
    let mut cases = Vec::new();
    for keys in [false, true] {
        for target in ["app.contract", "missing", "exact:builtin"] {
            for (use_id, instance, caller) in [
                (None, None, None),
                (Some(0), None, None),
                (None, Some(0), Some("app.contract")),
                (Some(0), Some(1), None),
                (Some(7), Some(7), None),
                (Some(7), Some(7), Some("missing")),
                (Some(0), Some(0), Some("app.contract")),
                (Some(1), Some(1), Some("exact:foo")),
            ] {
                let source = Source {
                    file: 0,
                    start: 0,
                    end: 1,
                };
                let site = Site {
                    declaration: Some(2),
                    source,
                    tokens: vec![],
                    contract_revision: None,
                    instance: instance.map(|use_id| ComponentUseSource {
                        use_id,
                        source,
                        file: caller.map(str::to_owned),
                    }),
                };
                let node = Mounted {
                    site: 1,
                    use_id,
                    keys: keys.then(|| vec!["row".into()]),
                    node: None,
                    test_id: None,
                };
                cases.push(Found {
                    node,
                    site,
                    file: target.into(),
                    source_revision: "rev".into(),
                    identity: None,
                });
            }
        }
    }
    cases
}
