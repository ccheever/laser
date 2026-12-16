use crate::{
    infer,
    pa::{ask, k, text},
    pa_input::{header, names, tag, tree},
    ComponentTypes, Ref, Scope, Shapes, Sink, TypeError,
};
use contract_syntax::{Component, Expr, PropertyForm, RequiresClause, Span};
fn clause(mode: u32, expr: &Expr, span: Span, sc: &Scope, sh: &Shapes, sink: &mut Sink) {
    let t = match infer(expr, sc, sh) {
        Ok(t) => t,
        Err(e) => return sink.push(e),
    };
    let (op, message) = text(
        k::ct_patterns_property,
        &[mode, tag(&t)],
        "",
        &t.to_string(),
        "",
        "",
    );
    let id = match op {
        0 => return,
        8 => "type-requires",
        9 => "type-property-expr",
        _ => unreachable!(),
    };
    sink.push(TypeError { id, message, span })
}
pub(crate) fn check_requires_list(
    requires: &[RequiresClause],
    scope: &Scope,
    shapes: &Shapes,
    sink: &mut Sink,
) {
    for req in requires {
        clause(0, &req.expr, req.expr.span(), scope, shapes, sink)
    }
}
fn rewrite(c: &Component, e: &Expr, allow: bool, sink: &mut Sink) -> Option<Expr> {
    let (x, spans) = tree(c, e, allow);
    let (site, bytes) = ask(k::ct_patterns_old, &x.p, x.a.as_bytes(), "", &c.name, &[]);
    if site != 0 {
        sink.push(TypeError {
            id: "type-property-old",
            message: String::from_utf8(bytes).unwrap(),
            span: spans[site as usize - 1],
        });
        return None;
    }
    fn apply(
        e: &mut Expr,
        i: &mut u32,
        steps: &mut std::iter::Peekable<impl Iterator<Item = u32>>,
    ) {
        let n = *i;
        *i += 1;
        if steps.peek() == Some(&n) {
            steps.next();
            let Expr::Call(_, args, _) = e else {
                unreachable!()
            };
            *e = args.pop().unwrap();
            *i += 1;
        } else {
            for child in e.operands_mut() {
                apply(child, i, steps)
            }
        }
    }
    let mut result = e.clone();
    let mut steps = bytes
        .chunks_exact(4)
        .map(|s| u32::from_le_bytes(s.try_into().unwrap()))
        .peekable();
    apply(&mut result, &mut 0, &mut steps);
    assert!(steps.next().is_none());
    Some(result)
}
pub(crate) fn check_component_properties(
    c: &Component,
    ct: &ComponentTypes,
    scope: &Scope,
    shapes: &Shapes,
    sink: &mut Sink,
) {
    check_requires_list(&c.requires, scope, shapes, sink);
    let mut x = names(c, 0, false);
    for prop in &c.properties {
        let (mode, name) = header(prop);
        x.p[0] = mode;
        let (op, message) = text(k::ct_patterns_property, &x.p, &x.a, name, &c.name, "");
        let mut sc = scope.clone();
        let allow = match op {
            0 => continue,
            1 | 4 => {
                sink.push(TypeError {
                    id: "type-property-action",
                    message,
                    span: prop.span,
                });
                if op == 1 {
                    continue;
                }
                true
            }
            2 => false,
            3 => true,
            n => {
                let ai = n as usize - 5;
                sc.push(
                    c.actions[ai]
                        .params
                        .iter()
                        .enumerate()
                        .map(|(i, p)| {
                            (
                                p.name.clone(),
                                Ref::Param(i as u32),
                                ct.actions[ai][i].clone(),
                            )
                        })
                        .collect(),
                );
                true
            }
        };
        for line in &prop.lines {
            let mut slot = |mode, name: &str, known: bool| {
                x.p[0] = mode;
                x.p[1] = known as u32;
                let (op, message) = text(k::ct_patterns_property, &x.p, &x.a, name, &c.name, "");
                if op != 0 {
                    sink.push(TypeError {
                        id: "type-property-slot",
                        message,
                        span: line.span,
                    })
                }
            };
            match &line.form {
                PropertyForm::OnlyWrites(slots) => {
                    for name in slots {
                        slot(6, name, false)
                    }
                }
                PropertyForm::Hold { name, .. } => slot(7, name, sc.lookup(name).is_some()),
                PropertyForm::Expr(e) => {
                    if let Some(expr) = rewrite(c, e, allow, sink) {
                        clause(1, &expr, e.span(), &sc, shapes, sink)
                    }
                }
                PropertyForm::Command { .. } => {}
            }
        }
    }
}
