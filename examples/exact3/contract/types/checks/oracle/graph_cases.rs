use super::{graph_input::Graph, record};
use crate::{
    checks::{check_function_cycles, check_shape_cycles},
    Shapes,
};
use contract_syntax::{Expr, Field, FnDecl, ShapeDecl, Span, TypeExpr as T};

pub fn run() {
    let site = |i| Span::at(i + 1, 1, i + 1, i + 2);
    let names = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L"];
    let mut f = contract_syntax::parse("component Main\n  view\n    text \"ok\"\n").unwrap();
    let mut s = Shapes::default();
    for n in names {
        s.map.insert(n.into(), vec![]);
    }
    for trial in 0..234u32 {
        f.fns.clear();
        f.shapes.clear();
        let count = if trial < 8 {
            trial as usize
        } else {
            2 + (trial % 11) as usize
        };
        let mut state = trial + 7;
        for (i, &name) in names[..count].iter().enumerate() {
            let name = if trial % 19 == 1 && i > 0 {
                "A"
            } else if trial % 23 == 2 && i == 0 {
                "number"
            } else {
                name
            };
            let mut calls = vec![Expr::Bool(true, site(0))];
            let mut fields = vec![];
            for j in 0..trial % 4 {
                state = state.wrapping_mul(1664525).wrapping_add(1013904223);
                let key = if trial % 13 == 0 && j == 1 {
                    "bad"
                } else if trial % 11 == 0 {
                    "number"
                } else {
                    names[(state >> 16) as usize % names.len()]
                };
                let span = site(100 + i as u32 * 10 + j);
                let mut ty = T::Named(key.into(), span);
                if state & 1 != 0 {
                    ty = T::Option(Box::new(ty), span)
                }
                if state & 2 != 0 {
                    ty = T::List(Box::new(ty), span)
                }
                if state & 4 != 0 {
                    ty = T::BoundedList(Box::new(ty), 2.try_into().unwrap(), span)
                }
                fields.push(Field {
                    name: format!("field{i}_{j}"),
                    ty,
                    span,
                });
                calls.push(Expr::Call(key.into(), vec![], span));
            }
            let span = site(i as u32);
            f.fns.push(FnDecl {
                name: name.into(),
                params: vec![],
                ret: T::Named("number".into(), span),
                body: Expr::Call("ext".into(), calls, span),
                span,
            });
            f.shapes.push(ShapeDecl {
                name: name.into(),
                fields,
                span,
            });
        }
        for (g, r) in [
            (Graph::functions(&f), check_function_cycles(&f)),
            (Graph::shapes(&f, &s), check_shape_cycles(&f, &s)),
        ] {
            let (code, msg) = match r {
                Ok(()) => (0, String::new()),
                Err(e) => {
                    let i = g.sites.iter().position(|x| *x == e.span).unwrap();
                    if let Some(Some(sub)) = g.errors.get(i) {
                        assert_eq!((e.id, e.message), (sub.id, sub.message.clone()));
                        (0x80000000 | i as u32, String::new())
                    } else {
                        assert_eq!(
                            e.id,
                            if g.words[0] == 1 {
                                "type-shape-recursive"
                            } else {
                                "type-fn-recursive"
                            }
                        );
                        (1 + i as u32, e.message)
                    }
                }
            };
            record(
                "cycles",
                &g.words,
                &g.names,
                "",
                "",
                "",
                code,
                msg.as_bytes(),
            );
        }
    }
}
