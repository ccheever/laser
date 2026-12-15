use crate::match_arms as arms;
type ArmScopes = BTreeMap<(u32, u8), Scope>;
fn visits(p: &[u32], a: &str) -> (u32, Vec<u8>) {
    crate::ck::ask(k::ct_checks_visit, p, a.as_bytes(), "", "", &[])
}
fn program(nodes: &[Node], owner: bool) -> Vec<u8> {
    let (p, a) = crate::view_input::rows(nodes, owner);
    visits(&p, &a).1
}
fn collect_owner_scopes(nodes: &[Node], scope: &Scope, s: &Shapes, out: &mut ArmScopes) -> bool {
    let mut results = vec![2];
    let mut iter = nodes.iter();
    let mut node = None;
    for op in program(nodes, true) {
        if op == b':' {
            node = iter.next();
            continue;
        }
        let mut run = |nodes: &[Node], scope: &Scope, out: &mut ArmScopes| {
            results.push(collect_owner_scopes(nodes, scope, s, out) as u32)
        };
        match (op, node.unwrap()) {
            (b'c', Node::Element { children, .. } | Node::Use { children, .. }) => {
                run(children, scope, out)
            }
            (b'b', Node::WithStyle { body, .. } | Node::Section { body, .. }) => {
                run(body, scope, out)
            }
            (b'0' | b'1', Node::When { tag, .. }) => {
                out.insert((*tag, op - b'0'), scope.clone());
            }
            (b't', Node::When { then, .. }) => run(then, scope, out),
            (b'e', Node::When { otherwise, .. }) => run(otherwise, scope, out),
            (
                b'F',
                Node::Each {
                    tag,
                    var,
                    index,
                    list,
                    body,
                    ..
                },
            ) => results.push(arms::collect_owner_each(
                *tag,
                var,
                index.as_deref(),
                list,
                body,
                scope,
                s,
                out,
                &mut collect_owner_scopes,
            ) as u32),
            (
                b'M',
                Node::Match {
                    tag,
                    subject,
                    some,
                    none,
                    ..
                },
            ) => {
                let pair = arms::prepare_owner_match(*tag, subject, &some.0, scope, s, out);
                for step in visits(&[3, pair.is_some() as u32, 1], "").1 {
                    match step {
                        b'+' => results.push(collect_owner_scopes(
                            &some.1,
                            &pair.as_ref().unwrap().0,
                            s,
                            out,
                        ) as u32),
                        b'-' => results.push(collect_owner_scopes(
                            none,
                            &pair.as_ref().unwrap().1,
                            s,
                            out,
                        ) as u32),
                        b'!' => results.push(0),
                        _ => unreachable!(),
                    }
                }
            }
            (
                b'A',
                Node::MatchArms {
                    tag,
                    subject,
                    outcome,
                    arms: branches,
                    ..
                },
            ) => results.push(arms::collect_owner_match_arms(
                *tag,
                subject,
                outcome.as_deref(),
                branches,
                scope,
                s,
                out,
                &mut collect_owner_scopes,
            ) as u32),
            (
                b'L',
                Node::Let {
                    name, value, body, ..
                },
            ) => {
                let mut inner = scope.clone();
                inner.push(vec![(
                    name.clone(),
                    Ref::Local(0),
                    infer(value, scope, s).unwrap_or(Ty::Unknown),
                )]);
                run(body, &inner, out)
            }
            _ => unreachable!(),
        }
    }
    visits(&results, "").0 != 0
}

fn check_view_cond(cond: &Expr, scope: &Scope, s: &Shapes, sink: &mut Sink) {
    let ty = match infer(cond, scope, s) {
        Ok(t) => t,
        Err(e) => return sink.push(e),
    };
    let (code, message) = text(k::ct_checks_visit, &[4, input::tag(&ty)], "", "", "", "");
    if code != 0 {
        sink.push(TypeError {
            id: "type-condition",
            message,
            span: cond.span(),
        })
    }
}

pub(super) fn check_view(nodes: &[Node], scope: &Scope, s: &Shapes, sink: &mut Sink) {
    let mut iter = nodes.iter();
    let mut node = None;
    let mut pos = 0;
    let mut attr = 0;
    for op in program(nodes, false) {
        if op == b':' {
            node = iter.next();
            pos = 0;
            attr = 0;
            continue;
        }
        match (op, node.unwrap()) {
            (b'-', _) => pos += 1,
            (b'p', Node::Element { positional, .. }) => {
                sink.keep(infer(&positional[pos], scope, s));
                pos += 1
            }
            (
                b's',
                Node::Element {
                    attrs, instance, ..
                },
            ) => {
                let a = &attrs[attr];
                attr += 1;
                match check_surface(a, scope, s) {
                    Ok(v) => sink.surface_arguments(*instance, a.span, v),
                    Err(e) => sink.push(e),
                }
            }
            (b'a', Node::Element { attrs, .. }) => {
                sink.keep_unit(check_attr(&attrs[attr], scope, s));
                attr += 1
            }
            (b'u', Node::Use { args, .. }) => {
                sink.keep(infer(&args[attr].value, scope, s));
                attr += 1
            }
            (b'c', Node::Element { children, .. } | Node::Use { children, .. }) => {
                check_view(children, scope, s, sink)
            }
            (b'?', Node::When { cond, .. }) => check_view_cond(cond, scope, s, sink),
            (b't', Node::When { then, .. }) => check_view(then, scope, s, sink),
            (b'e', Node::When { otherwise, .. }) => check_view(otherwise, scope, s, sink),
            (
                b'f',
                Node::Each {
                    var,
                    index,
                    list,
                    key,
                    body,
                    ..
                },
            ) => arms::check_view_each(var, index.as_deref(), list, key, body, scope, s, sink),
            (
                b'm',
                Node::Match {
                    subject,
                    some,
                    none,
                    ..
                },
            ) => {
                let (left, right) =
                    arms::prepare_view_option_match(subject, &some.0, scope, s, sink);
                for step in visits(&[3, left.is_some() as u32, 0], "").1 {
                    match step {
                        b'+' => check_view(&some.1, left.as_ref().unwrap(), s, sink),
                        b'-' => check_view(none, &right, s, sink),
                        _ => unreachable!(),
                    }
                }
            }
            (
                b'r',
                Node::MatchArms {
                    subject,
                    outcome,
                    arms: branches,
                    span,
                    ..
                },
            ) => {
                arms::check_view_match(subject, outcome.as_deref(), branches, *span, scope, s, sink)
            }
            (
                b'l',
                Node::Let {
                    name,
                    value,
                    body,
                    span,
                },
            ) => arms::check_view_let(name, value, body, *span, scope, s, sink),
            (b'w', Node::WithStyle { attrs, body, .. }) => {
                arms::check_view_with_style(attrs, body, scope, s, sink)
            }
            (
                b'z',
                Node::Section {
                    attrs, when, body, ..
                },
            ) => arms::check_view_section(attrs, when.as_ref(), body, scope, s, sink),
            _ => unreachable!(),
        }
    }
}
