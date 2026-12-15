use contract_syntax::{Expr, Span};
use contract_types::TypeError;
use std::{hint::black_box, time::Instant};
include!("meter.rs");
include!(env!("CT_LITERALS"));
#[path = "adapter/literals.rs"]
mod adapted;

type Output = ([Result<(), TypeError>; 6], usize, usize);
macro_rules! measure {
    ($m:ident,$a:ident) => {{
        let at = Span::point(7, 1);
        let spec = "\"short\" | \"medium\" | \"long\"";
        (
            [
                $m::literal_argument("formatDate", 1, spec, &$a[0]),
                $m::literal_argument("formatDate", 1, spec, &$a[1]),
                $m::digits_argument("toFixed", 1, ("0", "100"), &$a[2]),
                $m::digits_argument("toFixed", 1, ("0", "100"), &$a[3]),
                $m::currency_code(&$a[4..7], at),
                $m::currency_code(&$a[4..6], at),
            ],
            $m::edit_distance("label", "labels"),
            $m::edit_distance("λ🙂", "λ🦊"),
        )
    }};
}
fn reference(a: &[Expr]) -> Output {
    measure!(literals, a)
}
fn candidate(a: &[Expr]) -> Output {
    measure!(adapted, a)
}
fn main() {
    let at = Span::point(4, 1);
    let args = [
        Expr::Str("medium".into(), at),
        Expr::Str("other".into(), at),
        Expr::Number(1.0, at),
        Expr::Number(9.5, at),
        Expr::None(at),
        Expr::Str("currency".into(), at),
        Expr::Str("EUR".into(), at),
    ];
    let expected = reference(&args);
    assert_eq!(candidate(&args), expected);
    let arms: [fn(&[Expr]) -> Output; 3] = [reference, reference, candidate];
    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut ns = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for _ in 0..if cfg!(trace) { 1 } else { 512 } {
                assert_eq!(f(black_box(&args)), expected);
            }
            ns[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "literals arm {at} allocations {} bytes {} per batch",
                    after.0 - before.0,
                    after.1 - before.1
                );
            }
        }
        if i >= 3 {
            println!("{} {} {}", ns[0], ns[1], ns[2]);
        }
    }
}
