use crate as bridge;
use exact_cli::{spec, table};
use std::{hint::black_box, path::Path, time::Instant};
#[path = "../../oracle/adapter/pack.rs"]
mod pack;
mod library {
    include!(concat!(env!("XCLI_BUILD"), "/abi/manual.rs"));
}
#[path = "adapter/parse.rs"]
mod parser;
fn main() {
    let g = exact_cli::grammar();
    let h = parser::Grammar {
        ops: g.ops,
        hosts: g.hosts,
        global_flags: g.global_flags,
    };
    let raw = pack::Loan::table(g.ops).0 .0;
    let args = include_str!("cases.jsonl")
        .lines()
        .filter_map(|s| {
            let (label, args, _, _): (String, Vec<String>, Vec<u8>, Vec<u8>) =
                serde_json::from_str(s).unwrap();
            (label == "real").then_some(args)
        })
        .collect::<Vec<_>>();
    let path = Path::new(".");
    let method = std::env::args().nth(1).unwrap();
    let call = |a: &[String]| match method.as_str() {
        "rust" => exact_cli::parse::parse(black_box(&g), a, path),
        "prepared" => parser::prepared(black_box(&h), black_box(&raw), a, path),
        "project" => parser::parse(black_box(&h), a, path),
        _ => panic!(),
    };
    for a in &args {
        match (call(a), exact_cli::parse::parse(&g, a, path)) {
            (Ok((op, r)), Ok((v, t))) => {
                assert!(std::ptr::eq(op, v));
                assert_eq!(
                    (r.verb, r.host, r.target, r.flags, r.args, r.argv, r.cwd),
                    (t.verb, t.host, t.target, t.flags, t.args, t.argv, t.cwd)
                )
            }
            (Err(a), Err(b)) => assert_eq!(a, b),
            _ => panic!("mismatch {a:?}"),
        }
    }
    let start = Instant::now();
    let mut passed = 0;
    for _ in 0..5 {
        for a in &args {
            passed += black_box(call(black_box(a))).is_ok() as usize;
        }
    }
    println!(
        "{} {} {}",
        start.elapsed().as_nanos(),
        args.len() * 5,
        passed
    )
}
