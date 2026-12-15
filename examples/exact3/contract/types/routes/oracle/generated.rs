use crate::{routes, stock_pages, ComponentTypes, Scope, Shapes};
use contract_syntax::{Attr, Expr, RouteDecl, Span};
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
pub fn run() {
    let scope = Scope::default();
    let shapes = Shapes::default();
    let at = Span::point(3, 2);
    let mut seed = 0x5bac0465u32;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as usize
    };
    let mut n = 0;
    for i in 0..1_000_000usize {
        let scalar = char::from(i as u8).to_string();
        let mut pattern = String::new();
        let parts = [
            "/", ":", ":x", "/:", ":a:", ":b/", "/:x/", "x:", "", ":x?", "//", "\n", "%3A", "語",
            &scalar,
        ];
        for _ in 0..next() % 10 {
            pattern.push_str(parts[next() % parts.len()])
        }
        if i % 65536 == 0 {
            pattern.push_str(&"x".repeat(65536))
        }
        let name = [
            "source",
            "path",
            "src",
            "other",
            "exactAccount",
            "formatId",
            "failed",
            "top",
            "t",
            "toString",
            &scalar,
            "",
        ][next() % 12];
        let mut args = vec![];
        for _ in 0..next() % 6 {
            args.push(match next() % 5 {
                0 => Expr::Number(1., at),
                1 => Expr::Bool(true, at),
                2 => Expr::Ident("x".into(), at),
                3 => Expr::List(vec![], at),
                _ => Expr::Str(scalar.clone(), at),
            });
        }
        let e = Expr::Call(name.into(), args, at);
        let field = Attr {
            name: "pages".into(),
            value: e,
            span: at,
            written: true,
        };
        let r = row(&pattern);
        let mut a = ComponentTypes::default();
        let mut b = ComponentTypes::default();
        assert_eq!(
            stock_pages::is_external_pages_call(&field.value, &shapes),
            routes::is_external_pages_call(&field.value, &shapes),
            "case {i} {field:?}"
        );
        let before = stock_pages::pages_source(&r, &field, &mut a, &scope, &shapes);
        let after = routes::pages_source(&r, &field, &mut b, &scope, &shapes);
        assert_eq!(
            (before, a.sources),
            (after, b.sources),
            "case {i} {pattern:?} {field:?}"
        );
        let raw = &[i as u8, 255];
        for f in [
            routes_ffi::ffi::ct_routes_pages,
            routes_ffi::ffi::ct_routes_is_external_pages_call,
        ] {
            assert_eq!(
                f(&[1], raw, b"", b"", b"", &mut []).unwrap() >> 32,
                0xfffffffe
            );
        }
        n += 1;
    }
    println!("{n}");
}
