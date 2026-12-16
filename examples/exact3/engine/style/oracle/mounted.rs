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
    tokens(dir.path());
    schemes(dir.path());
}

// The same token on a light and a dark node (session test
// mode_selection_uses_the_nodes_effective_colour_scheme): the winner
// follows each node's colour scheme.
fn schemes(dir: &std::path::Path) {
    let app = dir.join("schemes");
    fs::create_dir_all(&app).unwrap();
    fs::write(app.join("app.contract"), "component App\n  view\n    column -exact-mode=\"tone=hard\"\n      text \"light\" color-scheme=\"light\" color=\"ink\" testId=\"light\"\n      text \"dark\" color-scheme=\"dark\" color=\"ink\" testId=\"dark\"\n").unwrap();
    fs::write(app.join("app.forma"), "forma selection\n\naxes\n  tone = soft | hard under scheme=dark\n\ntheme\n  ink = #111111\n    when tone=hard: light-dark(#111111, #222222)\n").unwrap();
    let mut e = CoreEngine::from_app(&app.join("app.contract"), 1).unwrap();
    e.open("/").unwrap();
    for id in ["light", "dark"] {
        let n = find(&mut e, id);
        let trace = e.style_trace(n, "text_color").unwrap();
        println!("{}", serde_json::to_string(&trace).unwrap());
    }
}

// A token trace over the development table, and over the same table with
// the token's link records (kind 6) removed, which Rust refuses because
// the token has no source range. Results and refusals print as JSON.
fn tokens(dir: &std::path::Path) {
    let app = dir.join("tokens");
    fs::create_dir_all(&app).unwrap();
    fs::write(app.join("app.contract"), "style Shared\n  opacity=0.7\n\ncomponent App\n  view\n    column direction=\"rtl\"\n      text \"shared\" class=Shared color=\"ink\" testId=\"child\"\n").unwrap();
    fs::write(app.join("app.forma"), "forma origins\n\ndials\n  accent: color = #123456\n\ntheme\n  base = accent\n  ink = base\n").unwrap();
    let mut e = CoreEngine::from_app(&app.join("app.contract"), 1).unwrap();
    e.open("/").unwrap();
    let n = find(&mut e, "child");
    let (plan, map) = contract::compile_path_mapped(&app.join("app.contract")).unwrap();
    let table = map.development_table(&plan.encode(), &app).unwrap();
    for bytes in [table.clone(), without_kind(&table, 6)] {
        match e.style_trace_from(n, "text_color", &bytes) {
            Ok(trace) => println!("{}", serde_json::to_string(&trace).unwrap()),
            Err(why) => println!("{}", serde_json::to_string(&why).unwrap()),
        }
    }
}

// Development table v1: magic and plan digest, records of kind, id, path
// and six u32 positions, an optional revision record (kind 9) and SHA-256.
fn without_kind(table: &[u8], kind: u8) -> Vec<u8> {
    use sha2::{Digest, Sha256};
    assert_eq!(&table[..4], b"XST\x01");
    let body = &table[..table.len() - 32];
    let mut out = body[..36].to_vec();
    let mut at = 36;
    let mut removed = 0;
    while at < body.len() {
        if body[at] == 9 {
            out.extend_from_slice(&body[at..]);
            break;
        }
        let len = u32::from_le_bytes(body[at + 9..at + 13].try_into().unwrap()) as usize;
        let end = at + 13 + len + 24;
        if body[at] == kind {
            removed += 1;
        } else {
            out.extend_from_slice(&body[at..end]);
        }
        at = end;
    }
    assert!(removed > 0, "no records of kind {kind}");
    let digest = Sha256::digest(&out);
    out.extend_from_slice(&digest);
    out
}
