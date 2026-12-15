// Loan the application's syntax, scope and type values to the K statement
// planner. Each reply names a sibling call, a diagnostic or a publication.
use super::{calls, checks, err, infer, ComponentTypes, Ref, Scope, Shapes, Sink, Ty, TypeError};
use crate::{act_input as act, ca_input::tag};
use contract_syntax::{Action, Component, Expr, Span, Stmt};
include!("ca_index.rs");

#[derive(Default, Clone)]
struct Lets<'a> {
    bound: Vec<(&'a str, Span)>,
    later: Vec<(&'a str, Span)>,
    patterns: Vec<(&'a str, Span)>,
}
struct Cx<'c, 's> {
    c: &'c Component,
    names: &'c Names<'c>,
    ct: &'c mut ComponentTypes,
    shapes: &'c Shapes,
    sink: &'s mut Sink,
    lifted: bool,
    bindings: &'c calls::Bindings<'c>,
    written: Vec<usize>,
}
pub(super) fn check_body(
    action: &Action,
    scope: &Scope,
    names: &Names<'_>,
    ct: &mut ComponentTypes,
    shapes: &Shapes,
    bindings: &calls::Bindings<'_>,
    sink: &mut Sink,
) -> Vec<usize> {
    let mut cx = Cx {
        c: names.c,
        names,
        ct,
        shapes,
        sink,
        lifted: false,
        bindings,
        written: vec![],
    };
    cx.block(&action.body, scope, &Lets::default(), &action.name);
    cx.written
}
fn words(bytes: &[u8]) -> impl Iterator<Item = u32> + '_ {
    bytes
        .chunks_exact(4)
        .map(|s| u32::from_le_bytes(s.try_into().unwrap()))
}
fn local(key: &str, span: Span, x: Tape) -> Result<(), TypeError> {
    let (op, msg) = text(k::ct_calls_local, &x.p, &x.a, key, "", "");
    let id = match op {
        0 => return Ok(()),
        1 => "type-let-duplicate",
        2 => "type-let-shadow",
        3 => "type-let-reassign",
        _ => unreachable!(),
    };
    err(id, msg, span)
}
fn statement(p: &[u32], a: &str, b: &str, span: Span) -> Result<u32, TypeError> {
    let (op, msg) = text(k::ct_calls_statement, p, a, b, "", "");
    let id = match op {
        4 => "type-assign-const",
        5 => "type-assign-not-state",
        10 => "type-send-not-mutation",
        14 => "type-more-not-paginated",
        15 => "type-retry-not-resource",
        16 => "lower-collection-refresh",
        17 => "type-refresh-not-resource",
        18 => "type-condition",
        19 => "type-match-subject",
        _ => return Ok(op),
    };
    err(id, msg, span)
}
fn branch(op: u32, n: u32) -> Vec<u8> {
    ask(k::ct_calls_branch, &[op, n], &[], "", "", &[]).1
}
impl Cx<'_, '_> {
    fn block<'a>(&mut self, body: &'a [Stmt], sc: &Scope, outer: &Lets<'a>, name: &str) {
        let (lift, plan) = ask(
            k::ct_calls_block,
            &act::block(body, self.shapes),
            name.as_bytes(),
            "",
            "",
            &[],
        );
        self.lifted = lift != 0;
        let mut scope = sc.clone();
        let mut lets = outer.clone();
        let mut here = vec![];
        let mut future = std::collections::VecDeque::new();
        let mut refused = None;
        for token in words(&plan) {
            let i = (token / 16) as usize;
            if refused == Some(i) {
                continue;
            }
            let stmt = &body[i];
            match (token % 16, stmt) {
                (0, Stmt::Let { name, span, .. }) => future.push_back((i, (name.as_str(), *span))),
                (12, _) => {
                    if future.front().map(|x| x.0) == Some(i) {
                        future.pop_front();
                    }
                    lets.later.clone_from(&outer.later);
                    lets.later.extend(future.iter().map(|(_, b)| *b));
                    let (x, sites) = act::reads(stmt, &scope, &lets.later);
                    let (n, message) = text(k::ct_calls_read, &x.p, &x.a, "", "", "");
                    if n != 0 {
                        self.sink.push(TypeError {
                            id: "type-let-before-declaration",
                            message,
                            span: sites[n as usize - 1],
                        });
                        refused = Some(i)
                    }
                }
                (13, _) => {
                    if let Some(e) = calls::called_for_value(stmt, &scope, self.shapes) {
                        self.sink.push(e);
                        refused = Some(i)
                    }
                }
                (14, _) => scope.push_write_id(stmt.span(), 0),
                (1, Stmt::Let { name, expr, span }) => {
                    let r = scope.lookup(name).map_or(0, |(r, _)| act::reference(r).0);
                    self.sink.keep_unit(local(
                        name,
                        *span,
                        act::local(&here, false, self.lifted, r),
                    ));
                    let ty = self.sink.keep(infer(expr, &scope, self.shapes));
                    scope.push(vec![(name.clone(), Ref::Local(0), ty)]);
                    here.push((name.as_str(), *span));
                    lets.bound.push((name, *span));
                }
                (op, _) => {
                    let result = self.visit(op, stmt, &scope, &lets, name);
                    self.sink.keep_unit(result)
                }
            }
        }
    }
    fn write_shadow(
        &self,
        key: &str,
        action: Span,
        binding: Ref,
        lets: &Lets<'_>,
    ) -> (&'static str, Span) {
        let (x, sites) = act::shadow(self.c, action, binding, &lets.bound, &lets.patterns);
        let (i, kind) = text(k::ct_calls_shadow, &x.p, &x.a, key, "", "");
        let at = sites[i as usize];
        let roles = [
            "state",
            "derive",
            "resource",
            "mutation",
            "action",
            "prop",
            "parameter",
            "local",
        ];
        (
            roles.into_iter().find(|s| *s == kind).unwrap(),
            self.shapes
                .collections
                .as_ref()
                .unwrap()
                .names
                .get(&at)
                .copied()
                .unwrap_or(at),
        )
    }
    fn assign(
        &mut self,
        key: &str,
        expr: &Expr,
        span: Span,
        sc: &Scope,
        lets: &Lets<'_>,
    ) -> Result<(), TypeError> {
        local(key, span, act::local(&lets.bound, true, self.lifted, 0))?;
        let sh = self.shapes;
        let s = self.names.states.get(key).copied();
        let m = self.names.mutations.get(key).copied();
        let op = statement(
            &act::target(self.c, sh, key, s, m),
            key,
            sh.route_slot.as_deref().unwrap_or(""),
            span,
        )?;
        let t = infer(expr, sc, sh)?;
        let slot = match op {
            1 => &self.ct.slots[s.unwrap()],
            2 => &Ty::Option(Box::new(self.ct.mutations[m.unwrap()].clone())),
            3 => &Ty::Unknown,
            _ => unreachable!(),
        };
        let mut p = act::assign(op, &t, slot);
        let mut merged = None;
        let label = if let Ty::Record(r) = &t {
            r.as_str()
        } else {
            ""
        };
        loop {
            let (result, msg) = text(k::ct_calls_assign, &p, key, &t.to_string(), label, "");
            match result {
                0 => return Ok(()),
                1 => return err("type-assign", msg, span),
                2 => p[5] = crate::enums::accepts_write(slot, expr, &t, sc, sh) as u32,
                3 => {
                    merged = slot.unify(&t);
                    p[5] = merged.is_some() as u32
                }
                4 => {
                    return err(
                        "type-assign",
                        crate::enums::assignment_error(key, slot, expr, &t),
                        span,
                    )
                }
                5 | 6 => {
                    let i = s.unwrap();
                    if result == 6 {
                        self.ct.slots[i] = merged.unwrap()
                    }
                    self.written.push(i);
                    return Ok(());
                }
                _ => unreachable!(),
            }
        }
    }
    fn visit<'a>(
        &mut self,
        op: u32,
        s: &'a Stmt,
        sc: &Scope,
        lets: &Lets<'a>,
        action: &str,
    ) -> Result<(), TypeError> {
        let sh = self.shapes;
        let site = s.span();
        match (op, s) {
            (2, Stmt::Assign { target, expr, .. }) => self.assign(target, expr, site, sc, lets)?,
            (3, Stmt::Command { name, args, .. }) => {
                match statement(&act::command(name, site, sc, sh), name, "", site)? {
                    0 => {}
                    6 => {
                        let w = &sh.collections.as_ref().unwrap().writes[&site];
                        crate::collections::check_write(w, args, sc, sh, site, |r| {
                            self.write_shadow(&w.target, w.action, r, lets)
                        })?
                    }
                    7 => {
                        let params = args
                            .iter()
                            .map(|e| crate::source_argument(e, name, sc, sh))
                            .collect::<Result<_, _>>()?;
                        crate::record_source(self.ct, name, params, Ty::Unit, site)?
                    }
                    8 => {
                        let (_, Ty::Action(params)) = sc.lookup(name).unwrap() else {
                            unreachable!()
                        };
                        calls::prop_args(name, params.as_deref(), args, sc, sh, site)?
                    }
                    9 => {
                        crate::account::other(name, site)?;
                        checks::check_command(name, args, sc, sh, &self.c.name, site)?
                    }
                    _ => unreachable!(),
                }
            }
            (4, _) => calls::check(s, self.lifted, self.names, self.ct, sc, sh, self.bindings)?,
            (
                5,
                Stmt::Send {
                    target,
                    source,
                    args,
                    ..
                },
            ) => {
                let m = self.names.mutations.get(target).copied();
                let mode = statement(
                    &[5, m.map_or(0, |i| i as u32 + 1), args.len() as u32],
                    target,
                    source,
                    site,
                )?;
                let result = &self.ct.mutations[m.unwrap()];
                if mode == 11 {
                    crate::activities::send(source, args, sc, sh, result, site)?
                }
                let params = args
                    .iter()
                    .enumerate()
                    .map(|(i, e)| {
                        crate::activity_option_type(source, i)
                            .map_or_else(|| crate::source_argument(e, source, sc, sh), Ok)
                    })
                    .collect::<Result<_, _>>()?;
                if mode == 12 {
                    crate::account::fields(source, result, sh, site)?
                } else {
                    crate::account::other(source, site)?
                }
                crate::record_source(self.ct, source, params, result.clone(), site)?;
            }
            (
                6..=8,
                Stmt::More { target, .. }
                | Stmt::Refresh { target, .. }
                | Stmt::Retry { target, .. },
            ) => {
                let x = act::resource(s, self.c, sc, sh);
                statement(&x.p, target, &x.a, site)?;
            }
            (
                9,
                Stmt::If {
                    cond,
                    then,
                    otherwise,
                    ..
                },
            ) => {
                self.sink.keep_unit(
                    infer(cond, sc, sh)
                        .and_then(|t| statement(&[9, tag(&t)], "", "", cond.span()).map(drop)),
                );
                for j in words(&branch(op, 0)) {
                    self.block(
                        match j {
                            1 => then,
                            2 => otherwise,
                            _ => unreachable!(),
                        },
                        sc,
                        lets,
                        action,
                    )
                }
            }
            (
                10,
                Stmt::Match {
                    subject,
                    some,
                    none,
                    ..
                },
            ) => {
                let t = infer(subject, sc, sh)?;
                let mode = statement(
                    &[10, tag(&t), sh.collections.is_some() as u32],
                    &t.to_string(),
                    "",
                    subject.span(),
                )?;
                for j in words(&branch(op, mode)) {
                    match j {
                        3 | 4 => {
                            let Ty::Option(inner) = &t else {
                                unreachable!()
                            };
                            let mut scope = sc.clone();
                            scope.push(vec![(
                                some.0.clone(),
                                Ref::Local(0),
                                inner.as_ref().clone(),
                            )]);
                            let mut nested = lets.clone();
                            if j == 4 {
                                nested.patterns.push((
                                    &some.0,
                                    sh.collections
                                        .as_ref()
                                        .unwrap()
                                        .names
                                        .get(&site)
                                        .copied()
                                        .unwrap_or(site),
                                ))
                            }
                            self.block(&some.1, &scope, &nested, action)
                        }
                        5 => self.block(none, sc, lets, action),
                        _ => unreachable!(),
                    }
                }
            }
            (
                11,
                Stmt::MatchArms {
                    subject,
                    outcome,
                    arms,
                    ..
                },
            ) => {
                let kind = crate::match_arms::classify(subject, outcome.as_deref(), sc, sh)?;
                let mut covered = Default::default();
                let mut wildcard = false;
                for j in words(&branch(op, arms.len() as u32)) {
                    if j == 6 {
                        crate::match_arms::check_exhaustive(&kind, &covered, wildcard, site, sh)?;
                        continue;
                    }
                    let arm = &arms[(j - 7) as usize];
                    let bindings = crate::match_arms::check_arm_pattern(
                        &kind,
                        &arm.pattern,
                        arm.span,
                        sh,
                        &mut covered,
                        &mut wildcard,
                    );
                    let n = bindings.as_ref().map_or(u32::MAX, |v| v.len() as u32);
                    let (mode, _) = text(k::ct_calls_branch, &[12, n], "", "", "", "");
                    let mut scope = sc.clone();
                    match mode {
                        0 => {
                            self.sink.push(bindings.unwrap_err());
                            continue;
                        }
                        1 => {}
                        2 => scope.push(
                            bindings
                                .unwrap()
                                .into_iter()
                                .enumerate()
                                .map(|(i, (b, t))| (b, Ref::Local(i as u32), t))
                                .collect(),
                        ),
                        _ => unreachable!(),
                    }
                    self.block(&arm.body, &scope, lets, action)
                }
            }
            _ => unreachable!(),
        }
        Ok(())
    }
}
