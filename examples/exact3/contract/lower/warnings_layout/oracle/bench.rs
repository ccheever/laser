use super::{Attr, Expr, LowerError, Span};
use std::hint::black_box;

#[test]
fn paired_layout() {
    let at = Span::at(5, 2, 9, 17);
    let num = |n| Box::new(Expr::Number(n, at));
    let attrs = [Attr {
        name: "line-height".into(),
        value: Expr::Ternary(num(8.), num(4.), num(28.5), at),
        span: at,
        written: true,
    }];
    let rust = super::line_height::multiplier;
    let k = super::forward::multiplier;
    let mut reference = vec![];
    let mut actual = vec![];
    rust(&attrs, &mut reference);
    k(&attrs, &mut actual);
    assert_eq!(reference.len(), 2);
    assert_eq!(actual.len(), 2);
    for (a, b) in actual.iter().zip(reference) {
        assert_eq!((a.id, a.span, &a.message), (b.id, b.span, &b.message));
    }
    let visit: fn(&[Attr], &mut Vec<LowerError>) = match std::env::var("WL_ARM").unwrap().as_str() {
        "rust" => rust,
        "k" => k,
        _ => unreachable!(),
    };
    let start = std::time::Instant::now();
    for _ in 0..10000 {
        let mut out = vec![];
        visit(black_box(&attrs), &mut out);
        black_box(out);
    }
    println!("elapsed_ns={}", start.elapsed().as_nanos());
}
