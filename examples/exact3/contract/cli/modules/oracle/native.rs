#![allow(dead_code)]
use contract::CompileError;
use contract_syntax::{Span, TypeExpr as T};
use std::hint::black_box;
use std::time::Instant;
mod cycles;
mod module_events;
mod modules;
mod output;
mod shape_schema;
mod store;
use store::Doc;

fn capture(source: &str) -> Result<exact_plan::Plan, CompileError> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    source.hash(&mut h);
    let mut input = contract_syntax::parse(source).unwrap();
    let mut expected = input.clone();
    modules::desugar(&mut expected, &[]).unwrap();
    let mut doc = Doc::default();
    let root = doc.input(&input, &[]);
    let (result, id, status) = doc.run(0, root);
    assert_eq!(status, 0);
    result.write_file(id, &mut input);
    assert_eq!(input, expected);
    let answer = contract::compile(source);
    let refusal = answer
        .as_ref()
        .err()
        .map(|e| format!("{} {}:{} {}", e.id, e.span.line, e.span.col, e.message));
    println!(
        "{}\t{:016x}\t{}",
        source.len(),
        h.finish(),
        refusal.as_deref().unwrap_or("ok").replace('\n', "\\n")
    );
    answer
}

fn pair(t: &T, k: bool, count: usize) -> (u128, usize) {
    let start = Instant::now();
    let mut size = 0;
    for _ in 0..count {
        let s = if k {
            let mut d = Doc::default();
            let id = d.ty(black_box(t));
            let (result, value, status) = d.run(3, id);
            assert_eq!(status, 0);
            result.string(value)
        } else {
            modules::written(black_box(t))
        };
        size += black_box(s).len();
    }
    (start.elapsed().as_nanos(), size)
}
fn bench() {
    let s = Span::default();
    let t = T::Option(
        Box::new(T::List(
            Box::new(T::Enum(
                vec!["ok".into(), "new\nline".into(), "β".into()],
                s,
            )),
            s,
        )),
        s,
    );
    let mut doc = Doc::default();
    let id = doc.ty(&t);
    let (result, value, status) = doc.run(3, id);
    let expected = modules::written(&t);
    assert_eq!(status, 0);
    assert_eq!(result.string(value), expected);
    let backing = result.cells.len() * 8
        + result.rows.len() * 4
        + result.edges.len() * 4
        + result.bytes.len();
    println!(
        "written option-list-enum 10000 calls per arm, output bytes {}, K output backing bytes {}, Rust final String capacity {}",
        expected.len(),
        backing,
        expected.capacity()
    );
    println!("sample rust_ns k_ns");
    for i in 0..7 {
        let first = pair(&t, i % 2 == 1, 10000);
        let second = pair(&t, i % 2 == 0, 10000);
        assert_eq!(first.1, second.1);
        let (r, k) = if i % 2 == 0 {
            (first, second)
        } else {
            (second, first)
        };
        println!("{i} {} {}", r.0, k.0)
    }
}
fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("bench") => bench(),
        Some("cycles") => cycles::run(),
        Some("probe") => adapter_probe(),
        _ => panic!(),
    }
}

fn adapter_probe() {
    let file = contract_syntax::parse("component Root\n  view\n    text \"example\"\n").unwrap();
    for op in [0, 1] {
        let mut d = Doc::default();
        let id = d.input(&file, &[]);
        let (r, x, s) = d.run(op, id);
        assert_eq!(s, 0);
        let mut after = file.clone();
        r.write_file(x, &mut after);
        assert_eq!(file, after);
    }
    let ty = T::Named("word".into(), Span::default());
    let mut d = Doc::default();
    let t = d.ty(&ty);
    let (r, x, s) = d.run(3, t);
    assert_eq!(s, 0);
    assert_eq!(r.string(x), modules::written(&ty));
    for op in [0, 1, 3] {
        assert!(cli_k::calls(op) > 0, "no K call for op {op}");
    }
    cli_k::check_written(|| {
        let mut d = Doc::default();
        let id = d.ty(&T::Named("word".into(), Span::default()));
        let (out, x, status) = d.run(3, id);
        assert_eq!(status, 0);
        out.string(x)
    });
    println!("adapter calls ok");
}
