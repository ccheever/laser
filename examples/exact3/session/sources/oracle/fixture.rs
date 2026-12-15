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
