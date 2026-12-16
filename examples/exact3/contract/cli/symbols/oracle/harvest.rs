#[path = "adapter/pack.rs"]
mod pack;
use contract_syntax::Node;
use pack::Pack;
use std::path::Path;

fn main() {
    let tests = std::fs::read_to_string(std::env::args_os().nth(1).unwrap()).unwrap();
    let case = tests.split_once("fn elements_report_").unwrap().1;
    let literal = case
        .split_once("let source = ")
        .unwrap()
        .1
        .split_once(";\n")
        .unwrap()
        .0;
    let source: String = serde_json::from_str(literal).unwrap();
    let mut inputs = vec![source, "component App\n  view\n    text \"Hello\"\n".into()];
    let mut seed = 719u32;
    for _ in 0..8 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        inputs.push(format!(
            "component App\n  view\n    input aria-label=\"Élan {seed}\" testId=\"field\"\n"
        ));
    }
    let path = Path::new("app.contract");
    for src in inputs {
        std::fs::write(path, &src).unwrap();
        let answer = contract::editor_symbols_json(path, None).unwrap();
        let expected = answer
            .split_once("],\"elements\":[")
            .unwrap()
            .1
            .split_once("],\"references\":[")
            .unwrap()
            .0;
        let file = contract_syntax::parse(&src).unwrap();
        let mut data = Pack::default();
        data.word(1);
        let mut count = 0;
        data.word(1);
        for c in &file.components {
            for node in Node::walk(&c.view) {
                if let Node::Element {
                    tag, attrs, span, ..
                } = node
                {
                    data.element(tag, *span, Some(&c.name), "app.contract", attrs);
                    count += 1;
                }
            }
        }
        data.rows[4..8].copy_from_slice(&u32::to_le_bytes(count));
        let packet = data.finish();
        println!("{}", serde_json::json!(["symbol_elements", packet, expected]));
    }
}
