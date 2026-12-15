use crate::{
    checks::can_unify,
    infer, match_arms as m,
    pa::{ask, k, text},
    pa_input::{graph, tag},
    uses, Ref, Scope, Ty, TypeError, Types,
};
use contract_syntax::{Binding, File, Node, Span};
use std::collections::BTreeSet;
fn supply(p: &[u32], a: &str, b: &str, c: &str, d: &str, span: Span) -> Result<(), TypeError> {
    let (op, message) = text(k::ct_patterns_supply, p, a, b, c, d);
    let id = match op {
        0 => return Ok(()),
        1 => "type-provide",
        2 => "type-each-list",
        3 => "type-match-subject",
        4 => "syntax-inline-depth",
        _ => unreachable!(),
    };
    Err(TypeError { id, message, span })
}
pub(super) fn check_injects<'a>(
    nodes: &'a [Node],
    provides: &'a [Binding],
    scope: &Scope,
    types: &Types,
    file: &'a File,
    unexpanded: &BTreeSet<String>,
) -> Result<(), TypeError> {
    let g = graph(nodes, provides, types, file, unexpanded);
    let (_, plan) = ask(k::ct_patterns_inject, &g.x.p, g.x.a.as_bytes(), "", "", &[]);
    let count = 1 + file.components.len();
    let mut scopes = vec![None; count + plan.len() / 12];
    scopes[0] = Some(scope.clone());
    let mut values = vec![None::<(Ty, bool)>; g.bindings.len()];
    let mut subjects = vec![None; scopes.len()];
    let sh = &types.shapes;
    for (i, step) in plan.chunks_exact(12).enumerate() {
        let word = |at: usize| u32::from_le_bytes(step[at..at + 4].try_into().unwrap()) as usize;
        let (op, key, arg) = (word(0), word(4), word(8));
        let sc = |j: usize| scopes[j].as_ref().unwrap();
        match op {
            1 => {
                let e = &g.bindings[key].expr;
                let t = infer(e, sc(arg), sh)?;
                values[key] = Some((t, uses::computed_action(e, sc(arg), types, file)))
            }
            2 => {
                let b = g.bindings[key];
                uses::check_action_binding(
                    &b.name,
                    &b.expr,
                    b.span,
                    values[key].as_ref().unwrap().1,
                    true,
                )?
            }
            3 => {
                let (c, j) = g.wants[arg];
                let want = &types.components[c].props[j];
                let got = &values[key].as_ref().unwrap().0;
                let b = g.bindings[key];
                supply(
                    &[3, can_unify(want, got) as u32],
                    &b.name,
                    &got.to_string(),
                    &file.components[c].name,
                    &want.to_string(),
                    b.span,
                )?
            }
            4 => {
                scopes[key + 1] =
                    Some(types.component_scope(&file.components[key], &types.components[key]))
            }
            5 => {
                let Node::Each {
                    var, index, list, ..
                } = g.nodes[key]
                else {
                    unreachable!()
                };
                let t = infer(list, sc(arg), sh)?;
                supply(&[5, tag(&t)], "", &t.to_string(), "", "", list.span())?;
                let (Ty::List(v) | Ty::BoundedList(v, _)) = t else {
                    unreachable!()
                };
                let mut inner = sc(arg).clone();
                inner.push_each(var, index.as_deref(), *v);
                scopes[count + i] = Some(inner)
            }
            6 => {
                let Node::Match { some, subject, .. } = g.nodes[key] else {
                    unreachable!()
                };
                let t = infer(subject, sc(arg), sh)?;
                supply(&[6, tag(&t)], "", &t.to_string(), "", "", subject.span())?;
                let Ty::Option(v) = t else { unreachable!() };
                let mut inner = sc(arg).clone();
                inner.push_region(Some((some.0.clone(), Ref::Bound(0), *v)));
                scopes[count + i] = Some(inner)
            }
            7 => {
                let mut inner = sc(arg).clone();
                inner.push_region(None);
                scopes[count + i] = Some(inner)
            }
            8 => {
                let Node::MatchArms {
                    subject,
                    outcome,
                    arms,
                    ..
                } = g.nodes[key]
                else {
                    unreachable!()
                };
                subjects[count + i] = Some((
                    arg,
                    arms,
                    m::classify(subject, outcome.as_deref(), sc(arg), sh)?,
                ))
            }
            9 => {
                let (parent, arms, kind) = subjects[key].as_ref().unwrap();
                let vars = m::arm_bindings_lenient(kind, &arms[arg].pattern, sh);
                let mut inner = sc(*parent).clone();
                inner.push_region(None);
                if !vars.is_empty() {
                    inner.push(
                        vars.into_iter()
                            .enumerate()
                            .map(|(j, (b, t))| (b, Ref::Local(j as u32), t))
                            .collect(),
                    )
                }
                scopes[count + i] = Some(inner)
            }
            10 => {
                let Node::Let { name, value, .. } = g.nodes[key] else {
                    unreachable!()
                };
                let t = infer(value, sc(arg), sh).unwrap_or(Ty::Unknown);
                let mut inner = sc(arg).clone();
                inner.push(vec![(name.clone(), Ref::Local(0), t)]);
                scopes[count + i] = Some(inner)
            }
            11 => {
                let Node::Use { name, span, .. } = g.nodes[key] else {
                    unreachable!()
                };
                supply(&[11], name, "", "", "", *span)?
            }
            12 => supply(&[12], "", "", "", "", g.nodes[key].span())?,
            _ => unreachable!(),
        }
    }
    Ok(())
}
