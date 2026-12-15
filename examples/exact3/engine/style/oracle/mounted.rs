use exact_core_engine::CoreEngine;
use exact_engine_api::{Answered, Engine, Event, Question, Verdict};
use exact_style::StyleRead;
use std::fs;
fn find(e: &mut CoreEngine, id: &str) -> u32 {
    let Answered::Node(Some(n)) = e.sync(Question::Find { test_id: id.into() }).unwrap() else {
        panic!("{id}")
    };
    n
}
fn main() {
    let dir = tempfile::tempdir().unwrap();
    for ext in ["contract", "forma"] {
        fs::copy(
            format!(
                "{}/../../session/tests/style_origins/selection.{ext}",
                env!("CARGO_MANIFEST_DIR")
            ),
            dir.path().join(format!("app.{ext}")),
        )
        .unwrap();
    }
    fs::write(
        dir.path().join("app.json"),
        r#"{"name":"Selection","app":{"id":"dev.exact.selection","name":"Selection"}}"#,
    )
    .unwrap();
    let mut e = CoreEngine::from_app(&dir.path().join("app.contract"), 1).unwrap();
    e.open("/").unwrap();
    for revision in 0..2 {
        for (id, row) in [
            ("conditional", "opacity"),
            ("folded", "opacity"),
            ("mode", "row_gap"),
        ] {
            let n = find(&mut e, id);
            let trace = e.style_trace(n, row).unwrap();
            assert!(trace[0].selection.is_some());
            println!("{}", serde_json::to_string(&trace).unwrap());
        }
        if revision == 0 {
            let n = find(&mut e, "flip");
            assert_eq!(e.post(Event::Press { node: n }), Verdict::Queued);
            assert_eq!(e.run(), Verdict::Accepted);
        }
    }
}
