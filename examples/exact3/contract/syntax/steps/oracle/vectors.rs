use contract_syntax::{is_launch, parse_source_partial_raw, same_launch, Step};
use std::collections::BTreeMap;

fn key(step: &Step) -> (usize, String, Option<String>) {
    let tag = Step::KINDS.iter().position(|k| *k == step.kind()).unwrap();
    let (name, method) = match step {
        Step::AnswerFetch { prefix, method, .. } => (prefix.clone(), method.clone()),
        Step::FailFetch { prefix, .. } => (prefix.clone(), None),
        Step::FailCall { source, .. } => (source.clone(), None),
        Step::Prefer { name, .. } => (name.clone(), None),
        _ => (String::new(), None),
    };
    (tag, name, method)
}

fn main() {
    let buf = std::fs::read("inputs.bin").unwrap();
    let mut b = &buf[..];
    let mut cases = BTreeMap::new();
    let mut add = |src: &str, sid| {
        if let Ok(file) = parse_source_partial_raw(src, sid) {
            for s in file
                .launch
                .into_iter()
                .chain(file.tests.into_iter().flat_map(|t| t.steps))
            {
                cases.insert(key(&s), s);
            }
        }
    };
    while !b.is_empty() {
        let n = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
        let sid = u32::from_le_bytes(b[12..16].try_into().unwrap());
        add(std::str::from_utf8(&b[16..16 + n]).unwrap(), sid);
        b = &b[16 + n..];
    }
    eprintln!("{} harvested selector keys", cases.len());
    for line in [
        "size 1200x800",
        "at \"/\"",
        "epoch now",
        "locale \"fr\"",
        "time-zone \"UTC\"",
        "before data",
        "fresh",
        "seed 0",
        "prefer x a",
        "prefer y b",
        "answer fetch \"a\" with 200",
        "answer fetch \"a\" method GET with 200",
        "answer fetch \"a\" method PUT with 200",
        "fail fetch \"a\"",
        "fail fetch \"b\"",
        "fail call \"a\" as unavailable times 1",
        "fail call \"b\" as unavailable times 1",
        "pass fetch \"a\"",
        "request GET \"/\"",
    ] {
        let file = parse_source_partial_raw(&format!("test \"t\"\n  {line}\n"), 0).unwrap();
        let s = file.tests[0].steps[0].clone();
        cases.insert(key(&s), s);
    }
    for ((tag, name, method), a) in &cases {
        let hex = |s: &str| s.bytes().map(|b| format!("{b:02x}")).collect::<String>();
        let bits: String = cases
            .values()
            .map(|b| if same_launch(a, b) { '1' } else { '0' })
            .collect();
        println!(
            "{tag} {} {} {} {} {bits}",
            hex(name),
            hex(method.as_deref().unwrap_or("")),
            method.is_some(),
            is_launch(a)
        );
    }
}
