use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");

macro_rules! make {
    ($lib:ident) => {{
        use contract_syntax::{Expr, Span};
        let mut shapes = $lib::Shapes::default();
        shapes.map.insert("record".into(), vec![]);
        let calls = ["record", "query", "source", "pendingMore"]
            .map(|n| Expr::Call(n.into(), vec![], Span::point(1, 1)));
        move |j: usize| {
            u64::from($lib::routes::is_external_pages_call(
                black_box(&calls[j % 4]),
                black_box(&shapes),
            ))
        }
    }};
}
fn main() {
    sample(
        "pages-classify",
        make!(contract_types),
        make!(adapted_types),
    );
}
fn sample(_name: &str, stock: impl Fn(usize) -> u64, adapted: impl Fn(usize) -> u64) {
    let arms: [&dyn Fn(usize) -> u64; 3] = [&stock, &stock, &adapted];
    for j in 0..4 {
        assert_eq!(stock(j), adapted(j));
    }
    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut samples = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for k in 0..if cfg!(trace) { 4 } else { 4096 } {
                black_box(f(k));
            }
            samples[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "{_name} arm {at} allocations {} bytes {} per four calls",
                    after.0 - before.0,
                    after.1 - before.1
                );
            }
        }
        if i >= 3 {
            println!("{} {} {}", samples[0], samples[1], samples[2]);
        }
    }
}
