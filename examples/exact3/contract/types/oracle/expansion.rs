use contract_syntax::{expand_checked, inline, parse_source};
use std::collections::BTreeSet;

fn hex(data: &[u8]) -> String {
    data.iter().map(|c| format!("{c:02x}")).collect()
}

fn main() {
    let plain = "component App:\n  view:\n    Child()\ncomponent Child:\n  view:\n    column:\n      text \"hey\"\n";
    let host = "component App:\n  action focus:\n    count = 1\n  action run:\n    focus()\n  view:\n    text \"ok\"\n";
    let repeated = "component App:\n  view:\n    Child()\n    Child()\ncomponent Child:\n  view:\n    text \"one\"\n    text \"two\"\n";
    let missing = "component App:\n  view:\n    Unknown()\n";
    let recursive = "component App:\n  view:\n    App()\n";
    let mixed = "component App:\n  view:\n    Unknown()\n    text \"keep\"\n    App()\n";
    let child = "component App:\n  view:\n    Child()\n    Child()\ncomponent Child:\n  view:\n    Unknown()\n    text \"ok\"\n";
    let state = "component App:\n  view:\n    Child()\ncomponent Child:\n  state n = 0\n  view:\n    text n\n";
    for (src, ops) in [
        (plain, &[8, 9, 10, 11][..]), (host, &[9]), (repeated, &[8, 10, 11]),
        (missing, &[8]), (recursive, &[9]), (mixed, &[10]), (child, &[8]), (state, &[10]),
    ] {
        let f = parse_source(src, 47).unwrap();
        let ambiguous = inline::calls::ambiguous(&f);
        for &op in ops {
            let (v, errors) = match op {
                10 => inline::expand_checked_for_verification(&f),
                11 => inline::expand_checked_selective(&f, true, &BTreeSet::from(["Child".into()])),
                _ => expand_checked(&f, op == 9),
            };
            let spans = v.instances.iter().filter(|i| i.span.is_some()).count();
            // K still cannot lift state. Keep its unsupported case distinct from Rust errors.
            let status = if src == state { 4 } else { 0 };
            print!("{} {op} {status} {} {} {spans} {} {} {}", hex(src.as_bytes()),
                ambiguous.len(), v.instances.len(), v.root.view.len(), v.unexpanded.len(), errors.len());
            for e in errors {
                let s = e.span;
                print!(" {} {} {} {} {} {}", hex(e.id.as_bytes()), hex(e.message.as_bytes()),
                    s.line, s.col, s.end_col, s.source_id);
            }
            println!();
        }
    }
}
