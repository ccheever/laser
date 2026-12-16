use contract_syntax::{expand_checked, inline, parse};
use std::collections::BTreeSet;

fn main() {
    let plain = "component App:\n  view:\n    Child()\ncomponent Child:\n  view:\n    column:\n      text \"hey\"\n";
    let host = "component App:\n  action focus:\n    count = 1\n  action run:\n    focus()\n  view:\n    text \"ok\"\n";
    let repeated = "component App:\n  view:\n    Child()\n    Child()\ncomponent Child:\n  view:\n    text \"one\"\n    text \"two\"\n";
    let missing = "component App:\n  view:\n    Unknown()\n";
    let recursive = "component App:\n  view:\n    App()\n";
    let state = "component App:\n  view:\n    Child()\ncomponent Child:\n  state n = 0\n  view:\n    text n\n";
    for (src, ops) in [(plain, &[8,9,10,11][..]), (host, &[9]), (repeated, &[8,10,11]), (missing, &[8]), (recursive, &[9]), (state, &[10])] {
        let f = parse(src).unwrap();
        let ambiguous = inline::calls::ambiguous(&f);
        for &op in ops {
            let (v, errors) = match op {
                10 => inline::expand_checked_for_verification(&f),
                11 => inline::expand_checked_selective(&f, true, &BTreeSet::from(["Child".into()])),
                _ => expand_checked(&f, op == 9),
            };
            let spans = v.instances.iter().filter(|i| i.span.is_some()).count();
            let status = if [missing,recursive,state].contains(&src) {4} else {0};
            if status==0 {assert!(errors.is_empty());}
            let hex=src.bytes().map(|c|format!("{c:02x}")).collect::<String>();
            println!("{hex} {op} {status} {} {} {spans} {} {} {}",ambiguous.len(),v.instances.len(),v.root.view.len(),v.unexpanded.len(),errors.len());
        }
    }
}
