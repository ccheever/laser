use super::*;
use std::io::Write;

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn emit(dst: &mut std::fs::File, kind: &str, tag: u64, args: &[&str], answer: Result<String,String>) {
    let mut input = vec![];
    for arg in args {
        input.extend_from_slice(&(arg.len() as u32).to_le_bytes());
        input.extend_from_slice(arg.as_bytes());
    }
    let (status, text) = match answer { Ok(s) => (0,s), Err(e) => (1,e) };
    writeln!(dst, "{kind}\t{tag}\t{}\t{status}\t{}", hex(&input), hex(text.as_bytes())).unwrap();
}

#[test]
fn web_expressions_harvest() {
    let mut file = std::fs::File::create(std::env::var("EXPR_VECTORS").unwrap()).unwrap();
    let dst = &mut file;
    let fixture = include_str!("number_rows_tests.rs").split_once("contract::compile(").unwrap().1
        .split_once(").unwrap()").unwrap().0;
    let source: String = serde_json::from_str(fixture).unwrap();
    let full = contract::compile(&source).unwrap();
    let empty = contract::compile("component App\n  view\n    text \"label\"\n").unwrap();
    for flags in 0..8 {
        let plan = Plan::new(if flags & 2 != 0 { &full } else { &empty });
        if flags & 1 != 0 { Helper::Parsed.require(&plan); }
        let tx = flags & 4 != 0;
        let (script, anchor) = if tx {
            (include_str!("mutation.js"), "row.decode(parsed)")
        } else {
            (include_str!("resource.js"), "value=resource.decode(parsed)")
        };
        let mut cases = vec![String::new(),anchor.to_owned(),format!("é{anchor}🙂"),anchor.repeat(2)];
        if flags & 3 == 3 {
            cases.extend([script.to_owned(),script.replace(anchor,""),script.replace(anchor,&anchor.repeat(2))]);
        }
        let mut seed = 38951u32;
        for _ in 0..4 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            cases.push(format!("{seed}{}{}", anchor.repeat((seed % 4) as usize), &anchor[..seed as usize % anchor.len()]));
        }
        for s in cases {
            emit(dst,"wire",flags,&[&s],crate::number_rows::wire(&plan,s.clone(),tx));
        }
    }
}
