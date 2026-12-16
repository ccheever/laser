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
mod deep;
fn main() {
    for op in deep::limits() {
        assert_eq!(schema::output(&op), exact_cli::schema::output(&op));
        assert_eq!(catalog::row(&op)["output_schema"], exact_cli::schema::output(&op));
    }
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
    type Query = (Vec<String>, Option<String>, usize, usize);
    let queries: Vec<Query> = serde_json::from_str(include_str!("ops.json")).unwrap();
    for (args, target, _, _) in queries {
        let (op, request) = exact_cli::parse::parse(&g, &args, Path::new(".")).unwrap();
        let expected = (op.handler)(&request);
        let actual = catalog::operations(&request);
        assert_eq!(target, request.target);
        if request.target.is_none() {
            let value = expected.result["operations"].as_array().unwrap();
            assert_eq!(value.len(), g.ops.len());
            for (item, spec) in value.iter().zip(g.ops) {
                assert_eq!(&catalog::row(spec), item);
            }
        }
        assert_eq!(
            (expected.result, expected.text, expected.findings),
            (actual.result, actual.text, actual.findings),
            "{args:?}"
        );
        assert!(actual.artifacts.is_empty() && actual.next.is_empty());
        rows.push((op, catalog::operations, request));
    }
    let queries: Vec<Query> = serde_json::from_str(include_str!("explain.json")).unwrap();
    for (args, target, _, _) in queries {
        let (op, request) = exact_cli::parse::parse(&g, &args, Path::new(".")).unwrap();
        let expected = (op.handler)(&request);
        let actual = catalog::explain(&request);
        assert_eq!(target, request.target);
        assert_eq!(
            (expected.result, expected.text, expected.findings),
            (actual.result, actual.text, actual.findings),
            "{args:?}"
        );
        assert!(actual.artifacts.is_empty() && actual.next.is_empty());
        rows.push((op, catalog::explain, request));
    }
    if method == "check" {
        println!("{}", rows.len());
        return;
    }
    let kind = std::env::args().nth(2).unwrap();
    let mut count = 0;
    let mut bytes = 0;
    let start = Instant::now();
    if kind == "input" || kind == "output" {
        let f = match (method.as_str(), kind.as_str()) {
            ("rust", "input") => exact_cli::schema::input,
            ("rust", "output") => exact_cli::schema::output,
            (_, "input") => schema::input,
            _ => schema::output,
        };
        for _ in 0..10 {
            for op in g.ops {
                let value = black_box(f(black_box(op)));
                count += 1;
                bytes += value.as_object().unwrap().len();
            }
        }
        println!("{} {} {}", start.elapsed().as_nanos(), count, bytes);
        return;
    }
    let reps = match kind.as_str() {
        "version" => 1000,
        "ops" | "explain" => 2,
        _ => 10,
    };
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
