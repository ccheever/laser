pub(crate) fn probe_actions(
    c: &Component,
    sc: &Scope,
    sh: &Shapes,
    body: &[Stmt],
    binding: Ref,
    lifted: bool,
) {
    use crate::harvest::{act_input as act, record, site};
    let names = Names::new(c);
    let mut ct = ComponentTypes::default();
    let bindings = calls::Bindings {
        curried: Default::default(),
        component_params: &[],
    };
    let mut sink = Sink::default();
    let cx = Cx {
        c,
        names: &names,
        ct: &mut ct,
        shapes: sh,
        sink: &mut sink,
        lifted,
        bindings: &bindings,
        written: vec![],
    };
    let mut x = act::index(c.actions.iter().map(|a| a.name.as_str()));
    x.p[1] = 2;
    for key in ["a", "b", "c", "d", "ø", "missing", ""] {
        let found = names.actions.get(key).map_or(0, |i| *i as u32 + 1);
        record("index", &x.p, &x.a, key, "", "", found, &[])
    }
    let lets = Lets {
        later: vec![("x", site(42)), ("y", site(7)), ("x", site(13))],
        bound: vec![("x", site(2)), ("y", site(3)), ("x", site(8))],
        patterns: vec![("x", site(6)), ("x", site(9)), ("y", site(1))],
    };
    for key in ["x", "y", "z", "ø"] {
        for table in [&lets.bound[..], &[]] {
            let x = act::local(
                table,
                false,
                lifted,
                sc.lookup(key).map_or(0, |(r, _)| act::reference(r).0),
            );
            let e = cx.declare(key, site(30), table, sc).err();
            record(
                "local",
                &x.p,
                &x.a,
                key,
                "",
                "",
                e.as_ref()
                    .map_or(0, |e| if e.id == "type-let-duplicate" { 1 } else { 2 }),
                e.as_ref().map_or(&[], |e| e.message.as_bytes()),
            );
        }
        let (x, sites) = act::shadow(c, site(10), binding, &lets.bound, &lets.patterns);
        let (role, at) = cx.write_shadow(key, site(10), binding, &lets);
        record(
            "shadow",
            &x.p,
            &x.a,
            key,
            "",
            "",
            sites.iter().position(|&s| s == at).unwrap() as u32,
            role.as_bytes(),
        )
    }
    for stmt in body {
        let (x, sites) = act::reads(stmt, sc, &lets.later);
        let e = read_too_early(stmt, sc, &lets);
        record(
            "read",
            &x.p,
            &x.a,
            "",
            "",
            "",
            e.as_ref().map_or(0, |e| {
                1 + sites.iter().position(|&s| s == e.span).unwrap() as u32
            }),
            e.as_ref().map_or(&[], |e| e.message.as_bytes()),
        )
    }
}

impl Cx<'_, '_> {
    fn trace(
        &self,
        s: &Stmt,
        sc: &Scope,
        lets: &Lets<'_>,
        op: u32,
        phase: u32,
        error: Option<&TypeError>,
        old: &[Ty],
        sequence: &[u32],
    ) {
        use crate::harvest::{
            act_input as act,
            input::{kind, tag},
            record,
        };
        let sh = self.shapes;
        let msg = error.map_or(&[][..], |e| e.message.as_bytes());
        let stat =
            |p: &[u32], a: &str, b: &str, m: &[u8]| record("statement", p, a, b, "", "", op, m);
        let branch = |n: u32| {
            record(
                "branch",
                &[kind(s), n],
                "",
                "",
                "",
                "",
                0,
                &sequence
                    .iter()
                    .flat_map(|n| n.to_le_bytes())
                    .collect::<Vec<_>>(),
            )
        };
        match s {
            Stmt::Assign { target, expr, .. } => {
                let x = act::local(&lets.bound, true, self.lifted, 0);
                if error.is_some_and(|e| e.id == "type-let-reassign") {
                    record("local", &x.p, &x.a, target, "", "", 3, msg);
                    return;
                }
                record("local", &x.p, &x.a, target, "", "", 0, &[]);
                if op == 0 {
                    return;
                }
                let si = self.names.states.get(target.as_str()).copied();
                let mi = self.names.mutations.get(target.as_str()).copied();
                let p = act::target(self.c, sh, target, si, mi);
                stat(
                    &p,
                    target,
                    sh.route_slot.as_deref().unwrap_or(""),
                    if op >= 4 { msg } else { &[] },
                );
                let slot = match op {
                    1 => &old[si.unwrap()],
                    2 => &Ty::Option(Box::new(self.ct.mutations[mi.unwrap()].clone())),
                    3 => &Ty::Unknown,
                    _ => return,
                };
                let t = infer(expr, sc, sh).unwrap();
                let mut p = act::assign(op, &t, slot);
                let label = if let Ty::Record(r) = &t {
                    r.as_str()
                } else {
                    ""
                };
                let send = |p: &[u32], k, m: &[u8]| {
                    record("assign", p, target, &t.to_string(), label, "", k, m)
                };
                if op == 3 {
                    send(&p, error.is_some() as u32, msg);
                    return;
                }
                send(&p, phase, &[]);
                p[5] = error.is_none() as u32;
                send(
                    &p,
                    if error.is_some() {
                        4
                    } else if op == 2 {
                        0
                    } else if phase == 2 {
                        5
                    } else {
                        6
                    },
                    &[],
                );
            }
            Stmt::Command { name, .. } => {
                stat(&act::command(name, s.span(), sc, sh), name, "", &[])
            }
            Stmt::Send {
                target,
                source,
                args,
                ..
            } => {
                if op == 0 {
                    return;
                }
                let m = self
                    .names
                    .mutations
                    .get(target.as_str())
                    .map_or(0, |&i| i as u32 + 1);
                stat(
                    &[5, m, args.len() as u32],
                    target,
                    source,
                    if op == 10 { msg } else { &[] },
                );
            }
            Stmt::More { target, .. }
            | Stmt::Retry { target, .. }
            | Stmt::Refresh { target, .. } => {
                let x = act::resource(s, self.c, sc, sh);
                stat(&x.p, target, &x.a, msg)
            }
            Stmt::If { cond, .. } => {
                if let Ok(t) = infer(cond, sc, sh) {
                    stat(
                        &[9, tag(&t)],
                        "",
                        "",
                        if op == 18 {
                            self.sink
                                .errors
                                .iter()
                                .find(|e| e.id == "type-condition" && e.span == cond.span())
                                .unwrap()
                                .message
                                .as_bytes()
                        } else {
                            &[]
                        },
                    )
                }
                branch(0)
            }
            Stmt::Match { subject, .. } => {
                if let Ok(t) = infer(subject, sc, sh) {
                    stat(
                        &[10, tag(&t), sh.collections.is_some() as u32],
                        &t.to_string(),
                        "",
                        msg,
                    );
                    if op != 19 {
                        branch(op)
                    }
                }
            }
            Stmt::MatchArms { arms, .. } if !sequence.is_empty() => branch(arms.len() as u32),
            _ => {}
        }
    }
}
