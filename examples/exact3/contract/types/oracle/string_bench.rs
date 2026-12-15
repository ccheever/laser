use contract_syntax::{Expr, Span};
use contract_types::{infer, Ref, Scope, Shapes, Ty, TypeError};
use std::hint::black_box;
use std::sync::Arc;
use std::time::Instant;
include!("meter.rs");
include!(env!("CT_STRINGS"));
mod adapted {
    include!(env!("CT_ADAPTED_STRINGS"));
}
struct Batch {
    shapes: Shapes,
    scope: Scope,
    inputs: Vec<Vec<Expr>>,
    span: Span,
}
type ResultRow = Vec<Result<Ty, TypeError>>;
macro_rules! batch {
    ($lib:ident,$b:expr) => {{
        let b = $b;
        b.inputs
            .iter()
            .enumerate()
            .map(|(i, args)| {
                if i < 2 {
                    $lib::set_locale_args(args, &b.scope, &b.shapes, b.span).map(|()| Ty::Unit)
                } else {
                    $lib::check_call(args, b.span, &b.scope, &b.shapes)
                }
            })
            .collect()
    }};
}
fn stock(b: &Batch) -> ResultRow {
    batch!(strings, b)
}
fn candidate(b: &Batch) -> ResultRow {
    batch!(adapted, b)
}
fn main() {
    let span = Span::point(1, 0);
    let key = |s: &str| Expr::Str(s.into(), Span::point(2, 1));
    let named = |s: &str| {
        Expr::NamedArg(
            s.into(),
            Box::new(Expr::Number(2., Span::point(3, 5))),
            Span::point(3, 1),
        )
    };
    let mut shapes = Shapes::default();
    let table = [
        ("greeting".into(), "Hi {name}".into()),
        ("cart".into(), "{name}: {$qty}".into()),
        ("bye".into(), "See you".into()),
    ]
    .into();
    shapes.strings = Some(Arc::new(contract_types::strings::Strings {
        base: "en".into(),
        tables: [("en".into(), table), ("de".into(), Default::default())].into(),
    }));
    let file = Batch {
        shapes,
        scope: Scope::default(),
        span,
        inputs: vec![
            vec![key("de")],
            vec![key("-br")],
            vec![key("greeting"), named("name")],
            vec![key("cart"), named("qty"), named("name")],
            vec![key("cart")],
            vec![key("bye"), named("name")],
            vec![key("cart"), named("qty"), named("qty")],
            vec![key("greetign")],
        ],
    };
    let arms: [fn(&Batch) -> ResultRow; 3] = [stock, stock, candidate];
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
                    "strings arm {at} allocations {} bytes {} per batch",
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
