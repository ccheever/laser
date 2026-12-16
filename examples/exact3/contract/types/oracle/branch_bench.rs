use contract_syntax::{Expr, Span};
use std::{hint::black_box, time::Instant};
include!("meter.rs");

macro_rules! record {
    ($lib:ident, $e:expr) => {{
        let mut memo = std::collections::HashMap::new();
        let scope = $lib::Scope::default();
        let shapes = $lib::Shapes::default();
        let ty = $lib::infer_recording_ternaries($e, &scope, &shapes, &mut memo).unwrap();
        assert!(matches!(ty, $lib::Ty::Number));
        assert_eq!(memo.len(), 128);
        assert!(memo
            .values()
            .all(|entry| matches!(entry, Some($lib::Ty::Number))));
        black_box(memo);
    }};
}

fn main() {
    let s = Span::point(1, 1);
    let mut expr = Expr::Number(1.0, s);
    for _ in 0..128 {
        expr = Expr::Ternary(
            Box::new(Expr::Bool(true, s)),
            Box::new(expr),
            Box::new(Expr::Number(2.0, s)),
            s,
        );
    }
    let stock = |e: &Expr| record!(contract_types, e);
    let joined = |e: &Expr| record!(adapted_types, e);
    let arms: [fn(&Expr); 3] = [stock, stock, joined];
    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut samples = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for _ in 0..if cfg!(trace) { 1 } else { 64 } {
                f(black_box(&expr));
            }
            samples[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "recording arm {at} allocations {} bytes {} per tree with 128 entries",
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
