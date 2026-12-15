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
use contract_syntax::{Expr, RouteDecl, Span};
fn row(pattern: &str) -> RouteDecl {
    RouteDecl {
        name: "post".into(),
        pattern: pattern.into(),
        parent: None,
        tab: false,
        notfound: false,
        split: false,
        presentation: None,
        component: None,
        path_params: vec![],
        query_params: vec![],
        guard: None,
        fields: vec![],
        span: Span::point(2, 1),
    }
}

fn fixture() -> contract_syntax::File {
    let mut f = contract_syntax::parse("component App\n  view\n    text \"ok\"\n").unwrap();
    let mut rows = vec![row("/")];
    rows[0].name = "home".into();
    for i in 1..16 {
        let mut r = row(&format!("/post{i}/:id"));
        r.name = format!("post{i}");
        rows.push(r);
    }
    f.routes = Some(contract_syntax::RoutesDecl {
        slot: "nav".into(),
        rows,
        redirects: vec![],
        fields: vec![],
        span: Span::point(1, 1),
    });
    f
}

macro_rules! paths {
    ($lib:ident,$file:expr) => {{
        let at = Span::point(2, 1);
        let mut shapes = $lib::Shapes::default();
        shapes.routes = Some($lib::routes::table($file.routes.as_ref().unwrap()));
        let scope = $lib::Scope::default();
        let args = [1, 4, 9, 15].map(|i| {
            [
                Expr::Str(format!("post{i}"), at),
                Expr::Str("hello".into(), at),
            ]
        });
        move |ix: usize| {
            let parts = $lib::routes::expand_path(
                black_box(&args[ix % 4]),
                at,
                black_box(&scope),
                black_box(&shapes),
            )
            .unwrap();
            assert_eq!(parts.len(), 4);
            black_box(parts).len() as u64
        }
    }};
}

macro_rules! check {
    ($lib:ident,$file:expr) => {{
        |_ix: usize| {
            let checked = $lib::check_all(black_box($file), false, |_| false, None).unwrap();
            let n = checked.types.shapes.routes.as_ref().unwrap().routes.len();
            assert_eq!(n, 16);
            black_box(checked);
            n as u64
        }
    }};
}
fn main() {
    let file = fixture();
    match std::env::args().nth(1).as_deref() {
        Some("route-path") => {
            return sample(
                "route-path",
                paths!(contract_types, file),
                paths!(adapted_types, file),
            )
        }
        Some("checker-routes") => {
            return sample(
                "checker-routes",
                check!(contract_types, &file),
                check!(adapted_types, &file),
            )
        }
        _ => {}
    }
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
            for k in 0..if cfg!(trace) {
                4
            } else if _name == "checker-routes" {
                64
            } else {
                4096
            } {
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
