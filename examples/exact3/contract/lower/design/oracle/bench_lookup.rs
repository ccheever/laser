/// Measure the pinned functions and their ABI consumers on one thread.
pub fn bench_lookups() {
    use super::design_scale;
    use contract_types::{Ref, Scope, Ty};
    use std::{hint::black_box, time::Instant};
    let mut scope = Scope::default();
    scope.push(
        (0..16)
            .map(|i| (format!("slot{i}"), Ref::Slot(i), Ty::String))
            .collect(),
    );
    scope.push_each_of("item", Some("i"), Ty::List(Box::new(Ty::Number)));
    let typing = Typing::new(scope, Default::default());
    let operand = Expr::Ident("slot15".into(), Span::point(1, 2));
    let resolve = |k| {
        let f = if k { design_typed } else { typed };
        f(black_box(&operand), black_box(&typing))
    };
    let _profile =
        exact_kernel_style::style::profiled::declarations([("--brand", "brand.icc", "perceptual")]);
    let paint = |k| {
        let f = if k {
            super::design_parses
        } else {
            super::parses
        };
        f(black_box("color(--brand 0.25 0 0.75)"))
    };
    let written = vec!["calc(space.xs + 1px)".to_owned(), "4px".to_owned()];
    let columns = |k| {
        let f = if k {
            design_scale::expanded
        } else {
            crate::scale::expanded
        };
        f(exact_forma::Kind::Length, black_box(&written))
    };
    let mode = std::env::args().nth(1);
    if mode.is_none() {
        assert_eq!(resolve(false), Some(Ty::String));
        assert_eq!(resolve(false), resolve(true));
        assert!(paint(false) && paint(true));
        assert_eq!(columns(false), columns(true));
    }
    for task in ["identifier", "profile", "columns"] {
        let measure = |k| {
            let start = Instant::now();
            match task {
                "identifier" => {
                    for _ in 0..5000 {
                        black_box(resolve(k));
                    }
                }
                "profile" => {
                    for _ in 0..5000 {
                        black_box(paint(k));
                    }
                }
                _ => {
                    for _ in 0..5000 {
                        black_box(columns(k));
                    }
                }
            }
            start.elapsed().as_nanos()
        };
        if let Some(arm) = &mode {
            for _ in 0..5 {
                black_box(measure(arm == "K"));
            }
            continue;
        }
        for i in 0..13 {
            let first = measure(i % 2 == 1);
            let second = measure(i % 2 == 0);
            let (rust, k) = if i % 2 == 0 {
                (first, second)
            } else {
                (second, first)
            };
            println!("{task},{i},{rust},{k},{}", measure(false));
        }
    }
}
