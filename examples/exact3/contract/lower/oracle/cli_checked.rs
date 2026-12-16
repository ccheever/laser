// Feed authored expressions and the complete temporary plans to the
// public K consumer. The pages source is the empty-list case from
// contract/cli/tests/it/static_data_pages.rs at the Rust pin.
use contract_lower::{compile_assert_plan, compile_route_pages_plan};
use contract_syntax::Expr;

fn literal(expr: &Expr) -> u32 {
    match expr {
        Expr::Bool(false, _) => 0,
        Expr::Bool(true, _) => 1,
        Expr::List(items, _) if items.is_empty() => 2,
        _ => panic!("unexpected fixture expression"),
    }
}

fn main() {
    let pages = r#"routes nav:
  home "/" render=build
  article "/articles/:slug" render=build pages=[]
  notfound render=build
component App:
  view:
    text(top(nav).name, testId="route")"#;
    for source in [
        "assert true\ncomponent App:\n  view:\n    text \"ok\"",
        "assert true === false\ncomponent App:\n  view:\n    text \"ok\"",
        pages,
    ] {
        let file = contract_syntax::parse(source).unwrap();
        let checked = contract_types::check(&file, contract_lower::tags::style).unwrap();
        let (plan, kind, a, b, lhs, rhs) = if let Some(routes) = &file.routes {
            assert!(compile_assert_plan(&checked).unwrap().is_none());
            let (plan, items) = compile_route_pages_plan(&checked).unwrap().unwrap();
            assert_eq!(items.len(), 1);
            let field = routes.rows[1]
                .fields
                .iter()
                .find(|f| f.name == "pages")
                .unwrap();
            assert_eq!(items[0].span, field.span);
            assert_eq!(items[0].route_name, "article");
            (plan, 3, literal(&field.value), 3, items[0].code, None)
        } else {
            assert!(compile_route_pages_plan(&checked).unwrap().is_none());
            let (plan, items) = compile_assert_plan(&checked).unwrap().unwrap();
            assert_eq!(items.len(), 1);
            let expr = &file.asserts()[0];
            assert_eq!(items[0].span, expr.span);
            let b = expr.rhs.as_ref().map(literal).unwrap_or(3);
            (plan, 2, literal(&expr.lhs), b, items[0].lhs, items[0].rhs)
        };
        let right = rhs.map(|c| (c.offset, c.len)).unwrap_or((u32::MAX, 0));
        print!(
            "{kind}\t{a}\t{b}\t{}\t{}\t{}\t{}\t{}\t{}\t",
            plan.kernel_schema_digest,
            plan.compiler_identity,
            lhs.offset,
            lhs.len,
            right.0,
            right.1
        );
        for byte in plan.encode() {
            print!("{byte:02x}");
        }
        println!();
    }
}
