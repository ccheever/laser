// Reversed keys: Rust rebuilds a BTreeMap in O(n log n). Run against the
// stock crate and the K adapter (see oracle/scale.sh).
use contract_syntax::{Span, VisitSpans, ast::NameSpans};
use std::collections::BTreeMap;
use std::time::Instant;

fn main() {
    for n in [1_000u32, 5_000, 15_000] {
        let mut best = (f64::MAX, f64::MAX);
        let mut check = 0;
        for _ in 0..5 {
            let mut m: BTreeMap<Span, u32> = (0..n).map(|i| (Span::at(i + 1, 1, 1, 0), i)).collect();
            let t = Instant::now();
            m.visit_spans(&mut |s| s.line = 100_000 - s.line);
            let a = t.elapsed().as_secs_f64() * 1e3;
            let mut ns = NameSpans::default();
            for i in 0..n {
                ns.extents.insert(Span::at(i + 1, 1, 1, 0), Span::at(i + 1, 2, 2, 0));
            }
            let t = Instant::now();
            ns.visit_spans(&mut |s| s.line = 100_000 - s.line);
            let b = t.elapsed().as_secs_f64() * 1e3;
            best = (best.0.min(a), best.1.min(b));
            check = m.keys().next().unwrap().line + ns.extents.keys().next().unwrap().line;
        }
        println!("n {n} map_ms {:.3} extents_ms {:.3} check {check}", best.0, best.1);
    }
}
