use contract_syntax::{File, Span};
use serde_json::{json, Value};
use std::collections::BTreeSet;

fn coords(s: Span) -> [u32; 5] {
    [s.source_id, s.line, s.col, s.end_col, 0]
}

fn port(file: &File) -> Value {
    let mut decls = vec![];
    let mut names = ["", ""];
    for (i,d) in file.collections().iter().take(2).enumerate() {
        decls.push(u32::from(d.served.is_some()));
        decls.extend(coords(d.span));
        names[i] = &d.name;
    }
    let mut words = vec![];
    let mut data = String::new();
    if let Err(e) = contract_lower::check_collection_port(file) {
        data.push_str(e.id);
        data.push_str(&e.message);
        words.extend([0, e.id.len() as u32, e.id.len() as u32, data.len() as u32]);
        words.extend(coords(e.span));
    }
    json!(["port", decls, names[0], names[1], data, words])
}

fn main() {
    let mut inputs = BTreeSet::new();
    for row in std::fs::read_to_string("inputs").unwrap().lines() {
        let (_,s): (String,String) = serde_json::from_str(row).unwrap();
        inputs.insert(s);
    }
    let mut seed = 0xc077ec7u32;
    for i in 0..24 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let mut s = "\n".repeat((seed % 31) as usize);
        s.push_str("type T = {\n  id: string,\n}\n");
        for j in 0..2 {
            let from = if i & (1<<j) == 0 {"origin"} else {"from products()"};
            s.push_str(&format!("collection n{seed}x{j}: T key id {from}:\n  order (id)\n"));
        }
        s.push_str("component App\n  view\n    text \"Hello\"\n");
        contract_syntax::parse(&s).unwrap();
        inputs.insert(s);
    }
    let mut rows = BTreeSet::new();
    for source in inputs {
        if let Ok(file) = contract_syntax::parse(&source) {
            rows.insert(port(&file).to_string());
        }
    }
    for row in rows { println!("{row}"); }
}
