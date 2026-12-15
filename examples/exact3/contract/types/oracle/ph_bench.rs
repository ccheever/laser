use contract_syntax::{Expr, Span};
use contract_types::{placeholder, Shapes, Ty, TypeError};
use exact_plan::Value;
use std::hint::black_box;
use std::time::Instant;
include!("meter.rs");
#[path = "adapter/placeholder.rs"]
mod adapted;
struct Batch {
    ty: Ty,
    shapes: Shapes,
    inputs: Vec<Vec<Expr>>,
    span: Span,
}
type Answer = (Option<Value>, Vec<Result<Value, Vec<TypeError>>>);
macro_rules! batch {
    ($lib:ident,$b:expr) => {{
        let b = $b;
        (
            $lib::zero(&b.ty, &b.shapes),
            b.inputs
                .iter()
                .map(|args| $lib::materialize(&b.ty, args, &b.shapes, "resource", b.span))
                .collect(),
        )
    }};
}
fn stock(b: &Batch) -> Answer {
    batch!(placeholder, b)
}
fn candidate(b: &Batch) -> Answer {
    batch!(adapted, b)
}
fn main() {
    let mut shapes = Shapes::default();
    let ty = Ty::Record("Row".into());
    shapes.map.insert(
        "Row".into(),
        vec![
            ("count".into(), Ty::Number),
            ("tags".into(), Ty::List(Box::new(Ty::String))),
            ("child".into(), Ty::Record("Child".into())),
        ],
    );
    shapes.map.insert(
        "Child".into(),
        vec![("name".into(), Ty::String), ("active".into(), Ty::Bool)],
    );
    let span = Span::point(1, 2);
    let name = |s: &str, v| Expr::NamedArg(s.into(), Box::new(v), Span::point(3, 1));
    let label = || Expr::Str("one".into(), Span::point(4, 2));
    let file = Batch {
        ty,
        shapes,
        span,
        inputs: vec![
            vec![],
            vec![name("tags", Expr::List(vec![label(), label()], span))],
            vec![
                name("count", Expr::Number(3., span)),
                name(
                    "child",
                    Expr::Call("empty".into(), vec![name("name", label())], span),
                ),
            ],
            vec![
                name("count", label()),
                name("count", label()),
                name("absent", label()),
            ],
        ],
    };
    let arms: [fn(&Batch) -> Answer; 3] = [stock, stock, candidate];
    let expected = stock(&file);
    assert_eq!(candidate(&file), expected);
    for i in 0..if cfg!(trace) { 1 } else { 24 } {
        let mut ns = [0; 3];
        for j in 0..3 {
            let at = (i + j) % 3;
            let f = black_box(arms[at]);
            #[cfg(trace)]
            let before = trace::snapshot();
            let start = Instant::now();
            for _ in 0..if cfg!(trace) { 1 } else { 128 } {
                assert_eq!(f(black_box(&file)), expected);
            }
            ns[at] = start.elapsed().as_nanos();
            #[cfg(trace)]
            {
                let after = trace::snapshot();
                println!(
                    "placeholders arm {at} allocations {} bytes {} per batch",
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
