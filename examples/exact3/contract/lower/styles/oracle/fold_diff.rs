// Exercise the actual adapter, including its request loop. The comparison
// uses the private reference implementation copied verbatim by capture.py.
#![allow(dead_code)]
mod cl_ffi { include!("fold_abi.rs"); }
mod tags {
    pub fn record(_: &str) {}
    #[allow(unused_imports)]
    pub mod attrs { include!("attrs_fold.rs"); }
}
mod lower_style_k { include!("text_fold.rs"); }
mod theme {
    use contract_syntax::Span;
    use exact_forma as forma;
    include!("entry.rs");
}
mod lower_fold_graph {
    use crate::cl_ffi;
    include!("project.rs");
}
mod reference {
    include!("budget.rs");
    include!("frame_tokens.rs");
    pub fn visits() -> usize { FOLD_STEPS }
}
mod subject {
    use crate::cl_ffi;
    include!("adapter_fold.rs");
}

fn main() {
    use contract_syntax::{Expr, Span};
    let file = contract_syntax::parse(concat!(
        "fn a() -> string = \"a\"\nfn b() -> string = \"b\"\n",
        "fn c() -> string = \"c\"\nfn d() -> string = \"d\"\n",
        "fn e() -> string = \"e\"\nfn series() -> string = a() + b() + c() + d() + e() + a()\n",
        "fn twice(x: string) -> string = x + x\n",
        "fn nested() -> string = twice(series())\n",
        "fn cycle() -> string = cycle()\n",
        "fn noneFound() -> string = missing() + missing()\n",
        "fn flag() -> bool = true ? true : false\n"
    )).unwrap();
    let defs = &file.fns;
    let mut cases = 0;
    for f in defs {
        let call = Expr::Call(f.name.clone(), vec![], Span::default());
        for expr in [&f.body, &call] {
            let lookup = |name: &str| defs.iter().find(|f| f.name == name).map(|f| (f, &f.body));
            assert_eq!(subject::constant(expr, defs), reference::constant(expr, defs), "{}", f.name);
            assert_eq!(subject::constant_template(expr, &lookup), reference::constant_template(expr, &lookup));
            assert_eq!(subject::computed_string(expr, &lookup), reference::computed_string(expr, &lookup));
            assert_eq!(format!("{:?}", subject::condition(expr, &lookup)),
                       format!("{:?}", reference::condition(expr, &lookup)));
            cases += 4;
        }
    }
    let at = Span::point(812, 9);
    use subject::Limit as K;
    use reference::Limit as Rust;
    for (got, want) in [(K::Visits, Rust::Visits), (K::Bytes, Rust::Bytes), (K::Depth, Rust::Depth)] {
        assert_eq!(got.diagnostic(at), want.diagnostic(at));
        cases += 1;
    }
    let mut theme = [theme::ThemeEntry {
        name: "ink".into(), role: Some("Canvas".into()), value: "red".into(),
        inherited: false, kind: exact_forma::Kind::Color, span: at, slices: vec![],
    }];
    for _ in 0..2 {
        let text = "ink, Canvas and rgb(ink)";
        assert_eq!(subject::tokens(text, &theme), reference::tokens(text, &theme));
        theme[0].slices.push("blue".into());
        cases += 1;
    }
    assert_eq!(cl_ffi::cl_styles_fold_budget().unwrap() as usize, reference::visits());
    cases += 1;
    println!("{cases} keyframe comparisons");
}
