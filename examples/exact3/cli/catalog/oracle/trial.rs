use crate as bridge;
use exact_cli::{spec, table, VERSION};
use std::{hint::black_box, path::Path, time::Instant};
#[path = "../../oracle/adapter/pack.rs"]
mod pack;
mod library {
    include!(concat!(env!("XCLI_BUILD"), "/abi/manual.rs"));
}
#[path = "../../parse/oracle/adapter/parse.rs"]
mod parse;
mod catalog {
    include!(concat!(env!("XCLI_BUILD"), "/catalog.rs"));
}
#[path = "adapter/schema.rs"]
mod schema;
fn main() {
    let g = exact_cli::grammar();
    let method = std::env::args().nth(1).unwrap_or("check".into());
    for op in g.ops {
        assert_eq!(schema::input(op), exact_cli::schema::input(op));
        assert_eq!(schema::output(op), exact_cli::schema::output(op));
    }
    let mut rows = vec![];
    for s in include_str!("cases.jsonl").lines() {
        let (verb, args, _, _): (String, Vec<String>, Option<String>, Vec<u8>) =
            serde_json::from_str(s).unwrap();
        let (op, request) = exact_cli::parse::parse(&g, &args, Path::new(".")).unwrap();
        let handler: exact_op::Handler = match verb.as_str() {
            "help" => catalog::help,
            "version" => catalog::version,
            _ => unreachable!(),
        };
        let expected = (op.handler)(&request);
        let actual = handler(&request);
        assert_eq!(
            (expected.result, expected.text, expected.findings),
            (actual.result, actual.text, actual.findings),
            "{args:?}"
        );
        assert!(actual.artifacts.is_empty() && actual.next.is_empty());
        rows.push((op, handler, request));
    }
    if method == "check" {
        println!("{}", rows.len());
        return;
    }
    let kind = std::env::args().nth(2).unwrap();
    let mut count = 0;
    let mut bytes = 0;
    let start = Instant::now();
    let reps = if kind == "version" { 1000 } else { 10 };
    for _ in 0..reps {
        for (op, handler, request) in &rows {
            if op.verb != kind {
                continue;
            }
            let f = if method == "rust" {
                op.handler
            } else {
                *handler
            };
            let out = black_box(f(black_box(request)));
            count += 1;
            bytes += out.text.len();
        }
    }
    println!("{} {} {}", start.elapsed().as_nanos(), count, bytes);
}
