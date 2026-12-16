use contract_syntax::{parse_source, Expr, Node};
use contract_types::{check_all_expanded, infer, Ref, Ty};

fn pure(e: &Expr) -> u32 {
    if e.walk().any(|x| match x {
        Expr::Ident(n, _) => n == "now",
        Expr::Call(n, _, _) => matches!(
            &**n,
            "now"
                | "performanceNow"
                | "exactTime"
                | "frame"
                | "measure"
                | "go"
                | "back"
                | "select"
                | "replace"
                | "push"
                | "pop"
                | "reset"
                | "open"
        ),
        _ => false,
    }) {
        2
    } else {
        1
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
fn main() {
    let sources = [
        "component App:\n  state n = 3\n  derive sum = n + performanceNow()\n  view:\n    text sum\n",
        "component App:\n  view:\n    Unknown()\n    text \"rest\"\n    App()\n",
        "type ResultRow = {\n  score: number }\ncomponent App:\n  view:\n    match some(2):\n      some(x):\n        text ResultRow(score=x + 1).score\n      none:\n        text \"empty\"\n",
        "component App:\n  view:\n    Child()\ncomponent Child:\n  state n = 0\n  view:\n    text n\n",
        "component App:\n  derive broken = people()\n  view:\n    text \"no\"\n",
        "component App:\n  action again:\n    again()\n  view:\n    text \"root\"\n",
    ];
    for (i, src) in sources.iter().enumerate() {
        let file = parse_source(src, 47).unwrap();
        let result = check_all_expanded(&file, true, |_| false, None);
        let mut tag = 0;
        let mut purity = 0;
        let mut external = 0;
        let mut diagnostics = Vec::new();
        match result {
            Err(errors) => {
                if i == 4 {
                    let e = &file.components[0].derives[0].expr;
                    assert!(matches!(e, Expr::Call(name,_,_) if &**name=="people"));
                    purity = pure(e);
                    external = contract_types::routes::is_external_pages_call(
                        e,
                        &contract_types::Shapes::default(),
                    ) as u32;
                    tag = 99;
                }
                diagnostics = errors;
            }
            Ok(checked) => {
                let root = &checked.expanded.root;
                let mut scope = checked
                    .types
                    .component_scope(root, &checked.types.components[0]);
                let shapes = &checked.types.shapes;
                let e = match i {
                    0 => &root.derives[0].expr,
                    2 => {
                        let Node::Match { subject, some, .. } = &root.view[0] else {
                            panic!()
                        };
                        let Ty::Option(bound) = infer(subject, &scope, shapes).unwrap() else {
                            panic!()
                        };
                        let mut advisory = scope.clone();
                        advisory.push_region(Some((some.0.clone(), Ref::Bound(0), Ty::Unknown)));
                        scope.push_region(Some((some.0.clone(), Ref::Bound(0), *bound)));
                        let Node::Element { positional, .. } = &some.1[0] else {
                            panic!()
                        };
                        let Expr::Member(receiver, _, _) = &positional[0] else {
                            panic!()
                        };
                        assert_eq!(
                            infer(receiver, &scope, shapes).unwrap(),
                            Ty::Record("ResultRow".into())
                        );
                        assert_eq!(
                            infer(receiver, &advisory, shapes).unwrap(),
                            Ty::Record("ResultRow".into())
                        );
                        assert_eq!(
                            infer(&positional[0], &advisory, shapes).unwrap(),
                            Ty::Number
                        );
                        &positional[0]
                    }
                    3 => {
                        assert_eq!(&*root.states[0].name, "n#1");
                        let Node::Element { positional, .. } = &root.view[0] else {
                            panic!()
                        };
                        &positional[0]
                    }
                    _ => panic!(),
                };
                assert_eq!(infer(e, &scope, shapes).unwrap(), Ty::Number);
                external = contract_types::routes::is_external_pages_call(e, shapes) as u32;
                tag = 3;
                purity = pure(e);
            }
        }
        print!(
            "{} {i} {tag} {purity} {external} {}",
            hex(src.as_bytes()),
            diagnostics.len()
        );
        for e in diagnostics {
            let s = e.span;
            print!(
                " {} {} {} {} {} {}",
                hex(e.id.as_bytes()),
                hex(e.message.as_bytes()),
                s.line,
                s.col,
                s.end_col,
                s.source_id
            );
        }
        println!();
    }
}
