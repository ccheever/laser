use exact_cli::{operation, parse::parse, table, VERSION};
use serde_json::json;
use std::{fs, path::Path};
#[path = "../../parse/oracle/encode.rs"]
mod encode;
fn part(out: &mut Vec<u8>, v: &[u8]) {
    out.extend(u32::try_from(v.len()).unwrap().to_le_bytes());
    out.extend(v);
}
fn files(input: &[exact_diag::catalog::FixtureFile]) -> Vec<u8> {
    let mut tree = vec![];
    for item in input {
        part(&mut tree, item.path.as_bytes());
        part(&mut tree, item.bytes);
    }
    tree
}
fn main() {
    let g = exact_cli::grammar();
    let mut lines = vec![
        vec!["version"],
        vec!["--version"],
        vec!["help"],
        vec!["--help"],
    ];
    for op in g.ops {
        lines.push(vec!["help", op.verb])
    }
    for word in [
        "hepl", "unknown", "éxample", "", "a\nb", "run web", "versio",
    ] {
        lines.push(vec!["help", word]);
    }
    lines.push(vec!["ops"]);
    for op in g.ops {
        lines.push(vec!["ops", op.verb]);
    }
    for word in [
        "hepl", "unknown", "éxample", "", "a\nb", "run web", "versio",
    ] {
        lines.push(vec!["ops", word]);
    }
    let mut archive = vec![];
    lines.push(vec!["explain"]);
    for entry in exact_diag::catalog::ENTRIES {
        lines.push(vec!["explain", entry.id.name]);
        part(&mut archive, entry.id.name.as_bytes());
        part(&mut archive, &files(entry.input));
        part(&mut archive, entry.record.as_bytes());
        part(&mut archive, &files(entry.repaired));
    }
    for word in [
        "cli.unknown-ver",
        "unknown",
        "éxample",
        "",
        "a\nb",
        "explain.unknown",
        "cli.unknown_flaG",
    ] {
        lines.push(vec!["explain", word]);
    }
    fs::write("archive.bin", archive).unwrap();
    let mut explain = vec![];
    let mut answers = vec![];
    let mut ops = vec![];
    let mut payload = vec![];
    let mut data = vec![];
    for line in lines {
        let args: Vec<String> = line.into_iter().map(String::from).collect();
        let (op, request) = parse(&g, &args, Path::new(".")).unwrap();
        assert!(std::ptr::eq(op, operation(op.verb).unwrap()));
        let outcome = (op.handler)(&request);
        let mut result = encode::Answer(vec![]);
        if outcome.findings.is_empty() {
            result.0.extend(0u32.to_le_bytes());
            let raw = serde_json::to_vec(&outcome.result).unwrap();
            result.0.extend((raw.len() as u32).to_le_bytes());
            result.0.extend(raw);
            result.0.extend((outcome.text.len() as u32).to_le_bytes());
            result.0.extend(outcome.text.as_bytes());
        } else {
            assert!(outcome.result.is_null() && outcome.text.is_empty());
            result.0.extend(1u32.to_le_bytes());
            result
                .0
                .extend((outcome.findings.len() as u32).to_le_bytes());
            for finding in &outcome.findings {
                result.diag(finding)
            }
        }
        assert!(outcome.next.is_empty() && outcome.artifacts.is_empty());
        if op.verb == "explain" {
            explain.push(json!([args, request.target, answers.len(), result.0.len()]));
            answers.extend(result.0);
        } else if op.verb == "ops" {
            ops.push(json!([args, request.target, payload.len(), result.0.len()]));
            payload.extend(result.0);
        } else {
            data.push(json!([op.verb, args, request.target, result.0]));
        }
    }
    fs::write("ops.json", serde_json::to_vec(&ops).unwrap()).unwrap();
    fs::write("ops.bin", payload).unwrap();
    fs::write("explain.json", serde_json::to_vec(&explain).unwrap()).unwrap();
    fs::write("explain.bin", answers).unwrap();
    fs::write(
        "cases.jsonl",
        data.iter()
            .map(|item| format!("{item}\n"))
            .collect::<String>(),
    )
    .unwrap();
    fs::write(
        "meta.json",
        serde_json::to_vec(&json!([
            VERSION,
            exact_op::ENVELOPE_VERSION,
            table::OPERATIONS.len(),
            exact_diag::ids::ALL.len()
        ]))
        .unwrap(),
    )
    .unwrap();
}
