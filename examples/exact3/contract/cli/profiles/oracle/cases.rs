// Fixture-only observation points. Inputs are the real syntax rows, state
// expressions, design bytes and hosts. Answers come from the stock CLI.
use contract::{CompileError, Manifest};
use contract_syntax::{Span, Step};
mod controls;
#[path = "case_view.rs"]
mod view;
mod snapshot {
    use super::*;
    use contract::snapshot::admits;
    include!("refusal.rs");
    pub mod values;
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|x| format!("{x:02x}")).collect()
}
fn capture(dir: &std::path::Path, name: &str, view: &str, design: &str) {
    let manifest: serde_json::Value =
        serde_json::from_slice(&std::fs::read(dir.join("app.json")).unwrap()).unwrap();
    let hosts = manifest["host"]
        .as_object()
        .unwrap()
        .keys()
        .cloned()
        .collect::<Vec<_>>()
        .join("|");
    let (result, warnings) = contract::compile_path_all_warned(&dir.join("app.contract"), false);
    result.unwrap();
    let mut lines = vec![];
    for w in warnings {
        if matches!(w.id.as_str(), "forma-unreachable" | "forma-contrast") {
            lines.push(format!("{}\0{}", w.id, w.message))
        }
    }
    let v = view::View::file(&contract_syntax::parse(view).unwrap(), 2);
    let spans = v
        .spans
        .iter()
        .flat_map(|s| (s.line as u32).to_le_bytes())
        .collect::<Vec<_>>();
    println!(
        "C\t{name}\t{}\t{}\t{}\t{}\t{}",
        hex(&v.data),
        hex(&spans),
        hex(hosts.as_bytes()),
        hex(design.as_bytes()),
        hex(lines.join("\n").as_bytes())
    );
}
fn wakelock(src: &str) {
    let f = contract_syntax::parse(src).unwrap();
    let v = view::View::file(&f, 2);
    let result = match contract::compile(src) {
        Ok(_) => include_str!("props.txt").to_owned(),
        Err(e) => format!("{}\0{}", e.id, e.message),
    };
    println!("W\t{}\t{}", hex(&v.data), hex(result.as_bytes()));
}
fn script_answer(src: &str) -> String {
    match contract::tests(src) {
        Ok(t) => {
            assert_eq!(t.len(), 1);
            let mut text = t[0].name.clone();
            for step in &t[0].steps {
                let Step::ExpectWakelock { held, span } = step else {
                    panic!()
                };
                text.push_str(&format!("\0{}\0{}", span.line, held));
            }
            text
        }
        Err(e) => format!("{}\0{}", e.id, e.message),
    }
}
fn script(src: &str) {
    let answer = script_answer(src);
    println!("S\t{}\t{}", hex(src.as_bytes()), hex(answer.as_bytes()));
}
include!("case_inputs.rs");
