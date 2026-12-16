// Stock and mixed arms return the same ordered CLI observations.
// One file and one fresh generation per call. Parse is outside the clock.
use contract_syntax::{parse, Expr, File, Node, Span};
use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");

#[allow(dead_code)]
mod fixture;
type Row = (Span, Option<String>, u32, bool);

fn stock(file: &File) -> Vec<Row> {
    let checked = shipping_types::check_all(file, false, |_| false, None).unwrap();
    let root = &checked.expanded.root;
    let shapes = &checked.types.shapes;
    let scope = checked
        .types
        .component_scope(root, &checked.types.components[0]);
    root.states
        .iter()
        .chain(&root.derives)
        .chain(&root.provides)
        .map(|b| &b.expr)
        .chain(Node::walk(&root.view).flat_map(Node::exprs))
        .flat_map(Expr::walk)
        .map(|e| {
            (
                e.span(),
                shipping_types::infer(e, &scope, shapes)
                    .ok()
                    .map(|t| t.to_string()),
                fixture::pure(e),
                shipping_types::routes::is_external_pages_call(e, shapes),
            )
        })
        .collect()
}

fn joined(file: &File) -> Vec<Row> {
    use ct_ffi::ffi as k;
    let checked = contract_types::check_all(file, false, |_| false, None);
    let p = fixture::bridge::publish(&checked, 1, 0, 1, 2);
    let d = &p.directory;
    assert_eq!(p.header[6], 0);
    p.entries
        .chunks_exact(9)
        .map(|r| {
            let mut a = [0; 3];
            let status = k::ct_advice_display(
                &p.header,
                &p.entries,
                &d.scopes,
                &d.rows,
                &p.types,
                &p.ranges,
                &p.pool,
                1,
                r[0],
                r[1],
                u32::MAX,
                &mut a,
            )
            .unwrap();
            let ty = match status {
                1 => None,
                2 => Some(
                    std::str::from_utf8(&p.pool[a[1] as usize..][..a[2] as usize])
                        .unwrap()
                        .to_owned(),
                ),
                _ => panic!("invalid inference status {status}"),
            };
            (p.spans[r[6] as usize], ty, r[3], r[4] != 0)
        })
        .collect()
}

fn main() {
    let file=parse("type ResultRow = {\n  score: number }\ncomponent App\n  state n = 3\n  derive due = n + performanceNow()\n  derive preview = ResultRow(score=n + 1).score\n  action save(p: number)\n    n = p\n  view\n    button \"Save\" press=save(preview)\n").unwrap();
    let expected = stock(&file);
    assert!(expected.len() >= 12);
    assert_eq!(expected, joined(&file));
    let arms: [fn(&File) -> Vec<Row>; 3] = [stock, stock, joined];
    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut samples = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for _ in 0..if cfg!(trace) { 1 } else { 64 } {
                assert_eq!(expected, black_box(f(black_box(&file))));
            }
            samples[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "producer arm {at} allocations {} bytes {} per check with {} sites",
                    after.0 - before.0,
                    after.1 - before.1,
                    expected.len()
                );
            }
        }
        if i >= 3 {
            println!("{} {} {}", samples[0], samples[1], samples[2]);
        }
    }
}
