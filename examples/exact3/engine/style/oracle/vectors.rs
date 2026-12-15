use exact_core_engine::{Compiled, CoreEngine};
use exact_engine_api::{Answered, Engine, Question};
use exact_style::StyleRead;
use exact_style_api::StyleOrigin;

fn main() {
    let dir = tempfile::tempdir().unwrap();
    let entry = dir.path().join("app.contract");
    let tests = include_str!("../src/core_tests.rs");
    let app = tests.split("r##\"").nth(1).unwrap().split("\"##").next().unwrap();
    std::fs::write(&entry, app).unwrap();
    let compiled = Compiled::new(&entry).unwrap();
    let mut engine = CoreEngine::compiled(&compiled, 1).unwrap();
    engine.open("/").unwrap();
    let Answered::Node(Some(child)) = engine.sync(Question::Find { test_id:"child".into() }).unwrap() else {panic!()};
    for property in ["opacity","text_color"] {
        let trace = engine.style_trace(child, property).unwrap();
        for (i,row) in trace.iter().enumerate() {
            let (source,expected) = match row.origin {
                StyleOrigin::Inherited{node,..} => (node,1),
                StyleOrigin::Authored{..} => (row.node,4),
                _ => unreachable!()
            };
            println!("pub fn test_es_{property}_{i}() -> bool:\n\treturn es_trace(source: {source}, node: {}, sites: 1, known: true, mapped: true, platform: false)=={expected}",row.node);
        }
    }
}
