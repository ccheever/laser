fn ops(v: &[u8]) -> impl Iterator<Item = usize> + '_ {
    v.chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize)
}
fn locations<'b>(
    items: &[&'b Stmt],
    plan: &[u8],
    scope: &Scope,
    sh: &Shapes,
) -> Vec<(&'b Stmt, Scope)> {
    use crate::match_arms::{arm_bindings_lenient, classify, MatchKind};
    let mut calls = Vec::new();
    let mut scopes = vec![scope.clone()];
    let mut kinds = vec![None; items.len()];
    for row in plan.chunks_exact(12) {
        let mut v = ops(row);
        let op = v.next().unwrap();
        let id = v.next().unwrap();
        let arm = v.next().unwrap();
        let s = items[id];
        let sc = scopes.last_mut().unwrap();
        match (op, s) {
            (1, Stmt::Let { name, expr, .. }) => {
                let t = infer(expr, sc, sh).unwrap_or(Ty::Unknown);
                sc.push(vec![(name.clone(), Ref::Local(0), t)])
            }
            (2, _) => calls.push((s, sc.clone())),
            (3, _) => sc.push_write_id(s.span(), 0),
            (4, _) => {
                let next = sc.clone();
                scopes.push(next)
            }
            (5, Stmt::Match { subject, some, .. }) => {
                let inner = match infer(subject, sc, sh) {
                    Ok(Ty::Option(t)) => *t,
                    _ => Ty::Unknown,
                };
                let mut next = sc.clone();
                next.push(vec![(some.0.clone(), Ref::Local(0), inner)]);
                scopes.push(next)
            }
            (
                6,
                Stmt::MatchArms {
                    subject, outcome, ..
                },
            ) => {
                kinds[id] = Some(
                    classify(subject, outcome.as_deref(), sc, sh).unwrap_or(MatchKind::Unknown),
                )
            }
            (7, Stmt::MatchArms { arms, .. }) => {
                let mut next = sc.clone();
                let binds =
                    arm_bindings_lenient(kinds[id].as_ref().unwrap(), &arms[arm].pattern, sh);
                if !binds.is_empty() {
                    next.push(
                        binds
                            .into_iter()
                            .enumerate()
                            .map(|(i, (n, t))| (n, Ref::Local(i as u32), t))
                            .collect(),
                    )
                }
                scopes.push(next)
            }
            (8, _) => {
                scopes.pop();
            }
            _ => unreachable!(),
        }
    }
    assert_eq!(scopes.len(), 1);
    calls
}
pub(super) fn refine(c: &Component, ct: &mut ComponentTypes, types: &Types) {
    let sh = &types.shapes;
    let names = crate::actions::Names::new(c);
    let mut declarations = types.component_scope(c, ct);
    let first_action = declarations.frames[0].names.len() - c.actions.len();
    for (ai, action) in c.actions.iter().enumerate() {
        let (p, items) = input::flow(&action.body, sh);
        let (selected, plan) = ask(k::ct_calls_flow, &p, &[], "", "", &[]);
        if selected == 0 {
            continue;
        }
        #[cfg(test)]
        crate::scope_tests::same_declarations(&declarations, &types.component_scope(c, ct));
        let mut scope = declarations.clone();
        scope.push(
            action
                .params
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    (
                        v.name.clone(),
                        Ref::Param(i as u32),
                        ct.actions[ai][i].clone(),
                    )
                })
                .collect(),
        );
        scope.enter_action();
        let mut changed = vec![2, c.actions.len() as u32];
        for (stmt, sc) in locations(&items, &plan, &scope, sh) {
            let Stmt::Call {
                action,
                args,
                authored,
                curried,
                ..
            } = stmt
            else {
                unreachable!()
            };
            let Some(&ci) = names.actions.get(action.as_str()) else {
                continue;
            };
            let caps = declarations.action_captures(Ref::Action(ci as u32));
            let p = [
                0,
                args.len() as u32,
                ct.actions[ci].len() as u32,
                *authored as u32,
                caps as u32,
                *curried as u32,
            ];
            let (_, r) = ask(k::ct_calls_refine, &p, &[], "", "", &[]);
            let mut v = ops(&r);
            let start = v.next().unwrap();
            let from = v.next().unwrap();
            let n = v.next().unwrap();
            for j in 0..n {
                let Ok(t) = infer(&args[start + j], &sc, sh) else {
                    continue;
                };
                let pt = &mut ct.actions[ci][from + j];
                let mut q = input::eligibility(
                    &t,
                    pt,
                    contains_action(&t),
                    c.actions[ci].params[from + j].ty.is_some(),
                );
                if text(k::ct_calls_refine, &q, "", "", "", "").0 != 2 {
                    continue;
                }
                let result = pt.unify(&t);
                q[5] = result.as_ref().is_some_and(|u| u != pt) as u32;
                if text(k::ct_calls_refine, &q, "", "", "", "").0 == 1 {
                    *pt = result.unwrap();
                    changed.push(ci as u32)
                }
            }
        }
        drop(scope);
        let (_, refresh) = ask(k::ct_calls_refine, &changed, &[], "", "", &[]);
        for ci in ops(&refresh) {
            declarations.retype(first_action + ci, Ty::Action(Some(ct.actions[ci].clone())))
        }
    }
}
