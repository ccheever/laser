use crate::{
    ag::{ask, k, tag},
    checks, infer, Ref, Scope, Shapes, Ty, TypeError,
};
use contract_syntax::Expr;
use std::sync::atomic::Ordering::Relaxed;
#[path = "enum_input.rs"]
mod input;
#[path = "ty_input.rs"]
mod tape;
pub(super) fn contains(t: &Ty) -> bool {
    let mut x = tape::Tape::default();
    x.put(t);
    let mut p = vec![4];
    p.extend(x.words.chunks_exact(4).map(|r| r[0]));
    k::ct_ag_accept(&p).unwrap() == 1
}
pub(super) fn accepts_expr(w: &Ty, e: &Expr, h: &Ty, scope: &Scope, s: &Shapes) -> bool {
    walk(0, w, e, Some(h), Some(scope), Some(s), false).is_ok()
}
pub(super) fn accepts_write(w: &Ty, e: &Expr, h: &Ty, scope: &Scope, s: &Shapes) -> bool {
    walk(0, w, e, Some(h), Some(scope), Some(s), true).is_ok()
}
fn item(t: &Ty) -> &Ty {
    match t {
        Ty::Option(x) | Ty::List(x) | Ty::BoundedList(x, _) => x,
        _ => unreachable!(),
    }
}
// Each iteration services one K request. Child queries borrow the current
// scope until they complete. The K cursor selects the next child or exit.
fn walk(
    mode: u32,
    w: &Ty,
    e: &Expr,
    h: Option<&Ty>,
    scope: Option<&Scope>,
    s: Option<&Shapes>,
    writer: bool,
) -> Result<(), TypeError> {
    let (form, n) = input::syntax(e);
    let function = match e {
        Expr::Call(name, ..) => s.and_then(|s| s.fns.get(name)),
        _ => None,
    };
    let flags =
        w.contains_list_maximum() as u32 + 2 * contains(w) as u32 + 4 * function.is_some() as u32;
    let mut p = [
        mode,
        tag(w),
        form,
        n,
        input::max(w),
        flags,
        h.map_or(u32::MAX, tag),
        0,
        0,
        0,
        0,
    ];
    let mut inferred = None;
    let mut bound = None;
    let refuse = || TypeError {
        id: "type-enum-comparison",
        span: e.span(),
        message: String::new(),
    };
    loop {
        let have = h.or(inferred.as_ref());
        let cursor = p[9] as usize;
        match k::ct_ag_accept(&p).unwrap() {
            0 => return Err(refuse()),
            1 => return Ok(()),
            2 => {
                p[7] = 1;
                p[8] = checks::can_unify(w, have.unwrap()) as u32;
                continue;
            }
            3 => {
                let (Ty::Enum(v), Expr::Str(value, _)) = (w, e) else {
                    unreachable!()
                };
                let candidate = s.and_then(|s| s.expanded_comparison.as_ref());
                let role = match mode {
                    0 => 0,
                    1 => 1 + candidate.is_some() as u32,
                    _ => 3,
                };
                let (q, pool) = input::members(v, role);
                let (code, message) = ask(k::ct_ag_member, &q, value, &pool, &w.to_string(), "");
                match code {
                    0 => return Ok(()),
                    2 => {
                        candidate.unwrap().store(true, Relaxed);
                        return Ok(());
                    }
                    _ => {
                        return Err(TypeError {
                            message,
                            ..refuse()
                        })
                    }
                }
            }
            4 => {
                let Expr::Some(child, _) = e else {
                    unreachable!()
                };
                walk(mode, item(w), child, None, scope, s, writer)?;
            }
            5 => {
                let Expr::List(xs, _) = e else { unreachable!() };
                walk(mode, item(w), &xs[cursor], None, scope, s, false)?;
            }
            6 => {
                let (a, b) = match e {
                    Expr::Ternary(_, a, b, _)
                    | Expr::Match {
                        some: a, none: b, ..
                    } => (a, b),
                    _ => unreachable!(),
                };
                walk(mode, w, [a, b][cursor], None, scope, s, writer)?;
            }
            7 | 8 => {
                let (arg, phase) = match e {
                    Expr::Match { subject, .. } => (subject, 2),
                    Expr::Let { value, .. } => (value, 3),
                    _ => unreachable!(),
                };
                bound = infer(arg, scope.unwrap(), s.unwrap()).ok();
                p[7] = phase;
                p[8] = bound.as_ref().map_or(u32::MAX, tag);
                continue;
            }
            code @ (9 | 10) => {
                let (name, body, t) = match (code, e) {
                    (9, Expr::Let { name, body, .. }) => (name, body, bound.take().unwrap()),
                    (10, Expr::Match { var, some, .. }) => {
                        (var, some, item(bound.as_ref().unwrap()).clone())
                    }
                    _ => unreachable!(),
                };
                let mut local = scope.unwrap().clone();
                local.push(vec![(name.clone(), Ref::Local(0), t)]);
                walk(mode, w, body, None, Some(&local), s, writer)?;
            }
            11 => {
                let Expr::Call(name, args, span) = e else {
                    unreachable!()
                };
                p[7] = 4;
                p[8] = crate::failure::check(name, args, *span, scope.unwrap(), s.unwrap())
                    .is_some() as u32;
                continue;
            }
            code @ (12 | 13) => {
                inferred = if code == 12 {
                    Some(function.unwrap().1.clone())
                } else {
                    infer(e, scope.unwrap(), s.unwrap()).ok()
                };
                p[7] = 5;
                p[6] = inferred.as_ref().map_or(u32::MAX, tag);
                continue;
            }
            14 => {
                p[7] = 6;
                p[8] = checks::can_unify(item(w), item(have.unwrap())) as u32;
                continue;
            }
            15 => {
                return crate::list_maximum::fits(
                    p[4],
                    e,
                    have.unwrap(),
                    scope.unwrap(),
                    s.unwrap(),
                    writer,
                )
                .then_some(())
                .ok_or_else(refuse)
            }
            16 => {
                return checks::can_unify(w, have.unwrap())
                    .then_some(())
                    .ok_or_else(refuse)
            }
            17 => {
                let Expr::Let { body, .. } = e else {
                    unreachable!()
                };
                walk(mode, w, body, None, scope, s, writer)?;
            }
            _ => unreachable!(),
        }
        p[9] += 1;
        p[7] = 0;
    }
}
pub(super) fn operand(e: &Expr, other: &Expr, scope: &Scope, s: &Shapes) -> Result<Ty, TypeError> {
    let mut p = [0; 11];
    p[0] = 3;
    p[2] = input::syntax(e).0;
    p[10] = input::syntax(other).0;
    let t = match (k::ct_ag_accept(&p).unwrap(), e, other) {
        (18, Expr::List(xs, _), Expr::List(ys, _)) => {
            Ty::List(Box::new(crate::lists::literal(xs, |i, x| {
                match ys.get(i) {
                    Some(y) => operand(x, y, scope, s),
                    None => infer(x, scope, s),
                }
            })?))
        }
        (19, Expr::Some(x, _), Expr::Some(y, _)) => {
            let t = operand(x, y, scope, s)?;
            crate::held::value(&t, x, "`some(…)`")?;
            Ty::Option(Box::new(t))
        }
        (20, _, _) => {
            let t = infer(e, scope, s)?;
            compare_literal(&t, other, s)?;
            return Ok(t);
        }
        _ => unreachable!(),
    };
    s.bounded(&t, e.span())?;
    Ok(t)
}
pub(super) fn compare_literal(t: &Ty, e: &Expr, s: &Shapes) -> Result<(), TypeError> {
    walk(1, t, e, None, None, Some(s), false)
}
pub(super) fn rejection(t: &Ty, e: &Expr) -> String {
    walk(2, t, e, None, None, None, false)
        .err()
        .map(|e| e.message)
        .unwrap_or_default()
}
fn diagnostic(init: bool, name: &str, w: &Ty, e: &Expr, h: &Ty) -> String {
    let mut hint = if init {
        String::new()
    } else {
        crate::ids::mismatch_hint(w, h)
    };
    hint.push_str(&rejection(w, e));
    ask(
        k::ct_ag_assignment,
        &input::assignment(init, w, h, e),
        name,
        &w.to_string(),
        &h.to_string(),
        &hint,
    )
    .1
}
pub(super) fn assignment_error(name: &str, w: &Ty, e: &Expr, h: &Ty) -> String {
    diagnostic(false, name, w, e, h)
}
pub(super) fn initializer_error(name: &str, w: &Ty, e: &Expr, h: &Ty) -> String {
    diagnostic(true, name, w, e, h)
}
pub(super) fn check_authored_root(
    file: &contract_syntax::File,
    expanded: &contract_syntax::Expanded,
    types: &mut crate::Types,
    sink: &mut crate::Sink,
) {
    let mut flags =
        types.shapes.expanded_comparison.is_some() as u32 + 4 * file.routes.is_some() as u32;
    let mut phase = 0;
    let mut candidate = None;
    let mut root = None;
    let mut result = crate::Sink::default();
    let mut scope = None;
    let mut i = 0;
    loop {
        let count = match phase {
            4 => file.components[0].provides.len(),
            5 => result.errors.len(),
            _ => 0,
        };
        let id = if phase == 5 && i < count {
            result.errors[i].id.as_bytes()
        } else {
            b""
        };
        match k::ct_ag_authored(0, phase, flags, i as u32, count as u32, id).unwrap() {
            0 => return,
            1 => {
                candidate = types.shapes.expanded_comparison.take();
                flags += 2 * candidate.as_ref().unwrap().load(Relaxed) as u32;
                phase = 1;
            }
            2 => {
                let mut r = file.components[0].clone();
                r.states.insert(0, expanded.root.states[0].clone());
                root = Some(r);
                phase = 2;
            }
            3 => {
                let r = root.get_or_insert_with(|| file.components[0].clone());
                crate::component::check_component_with(
                    r,
                    types,
                    expanded.owners.get(..r.states.len()),
                    &types.components[0].actions,
                    &mut result,
                );
                phase = 3;
            }
            4 => {
                let frame = types.component_scope(&expanded.root, &types.components[0]);
                crate::uses::check_uses(
                    &root.as_ref().unwrap().view,
                    &frame,
                    types,
                    file,
                    &mut result,
                );
                scope = Some(frame);
                phase = 4;
            }
            5 => {
                result.keep(infer(
                    &file.components[0].provides[i].expr,
                    scope.as_ref().unwrap(),
                    &types.shapes,
                ));
                i += 1;
            }
            6 => {
                sink.push(result.errors[i].clone());
                i += 1;
            }
            7 => {
                types.shapes.expanded_comparison = candidate;
                return;
            }
            10 => {
                phase = 5;
                i = 0;
            }
            9 => {
                i += 1;
            }
            _ => unreachable!(),
        }
    }
}
pub(super) fn as_written<R>(types: &mut crate::Types, check: impl FnOnce(&crate::Types) -> R) -> R {
    let mut phase = 0;
    let mut invoke = Some(check);
    let mut saved = None;
    let mut result = None;
    loop {
        match k::ct_ag_authored(1, phase, 0, 0, 0, b"").unwrap() {
            1 => {
                saved = types.shapes.expanded_comparison.take();
                phase = 1;
            }
            8 => {
                result = Some(invoke.take().unwrap()(types));
                phase = 8;
            }
            7 => {
                types.shapes.expanded_comparison = saved;
                return result.unwrap();
            }
            _ => unreachable!(),
        }
    }
}
