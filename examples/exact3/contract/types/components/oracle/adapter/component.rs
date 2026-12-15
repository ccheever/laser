use crate::{
    checks::{self, check_view, infer_owned_state_initializers},
    cp::{ask, k, text},
    cp_input as input, err, infer, record_source, ComponentTypes, Ref, Scope, Shapes, Sink, Ty,
    TypeError, Types,
};
mod derives;
use contract_syntax::inline::calls::shown;
use contract_syntax::{Binding, Component, Expanded, Expr, Node, Owner, Param, Span, Stmt};
use std::{collections::BTreeMap, sync::Arc};

#[derive(Default)]
pub(crate) struct Expansion<'a> {
    pub(crate) owners: Option<&'a [Owner]>,
    pub(crate) curried_args: Option<&'a BTreeMap<String, (Expr, Owner)>>,
    pub(crate) component_params: Vec<Option<&'a [Ty]>>,
}

fn indices(bytes: &[u8]) -> impl Iterator<Item = usize> + '_ {
    bytes
        .chunks_exact(4)
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize)
}
pub(super) fn first_free(
    e: &Expr,
    calls: &dyn Fn(&str) -> bool,
    hit: &mut dyn FnMut(&str) -> bool,
) -> Option<(String, Span)> {
    let x = input::Free::new(e);
    let result = ask(
        k::ct_components_free,
        &x.data.p,
        x.data.a.as_bytes(),
        "",
        "",
        &[],
    )
    .1;
    for cmd in indices(&result) {
        let (key, span) = x.keys[cmd / 2];
        if if cmd % 2 == 0 { hit(key) } else { calls(key) } {
            return Some((key.into(), span));
        }
    }
    None
}
pub(crate) fn initializer_scope(
    c: &Component,
    i: usize,
    scope: &Scope,
    sh: &Shapes,
) -> Option<TypeError> {
    let state = &c.states[i];
    let free = input::Free::new(&state.expr);
    let result = ask(
        k::ct_components_free,
        &free.data.p,
        free.data.a.as_bytes(),
        "",
        "",
        &[],
    )
    .1;
    for cmd in indices(&result) {
        let (key, span) = free.keys[cmd / 2];
        let x = input::initial(c, i, key, cmd % 2 == 1, scope, sh);
        let query = |path: &str| text(k::ct_components_initial, &x.p, &x.a, key, &state.name, path);
        let (code, mut message) = query("");
        if code == 0 {
            continue;
        }
        if code == 1 {
            let t = input::member(&state.expr);
            let (_, path) = text(k::ct_components_path, &t.p, &t.a, key, "", "");
            message = query(&path).1
        }
        return Some(TypeError {
            id: "type-initializer-scope",
            message,
            span,
        });
    }
    None
}
fn rewrite(mut t: Ty) -> Ty {
    let bytes = ask(
        k::ct_components_state,
        &input::wrappers(&t),
        &[],
        "",
        "",
        &[],
    )
    .1;
    for _ in &bytes {
        t = match t {
            Ty::List(v) | Ty::BoundedList(v, _) | Ty::Option(v) => *v,
            _ => unreachable!(),
        }
    }
    for kind in bytes.into_iter().rev() {
        t = match kind {
            7 => Ty::Option(Box::new(t)),
            8 => Ty::List(Box::new(t)),
            _ => unreachable!(),
        }
    }
    t
}
pub(crate) fn state_type(s: &Binding, scope: &Scope, sh: &Shapes) -> Result<Ty, TypeError> {
    let (mode, label) = text(
        k::ct_components_state,
        &[0, matches!(s.expr, Expr::Typed(..)) as u32],
        &s.name,
        "",
        "",
        "",
    );
    if mode == 0 {
        return infer(&s.expr, scope, sh).map(rewrite);
    }
    let Expr::Typed(value, decl, _) = &s.expr else {
        unreachable!()
    };
    let declared = sh.resolve_value(decl, &label)?;
    let ty = infer(value, scope, sh)?;
    let fit = crate::fits(&declared, &ty, value, scope, sh);
    match text(
        k::ct_components_state,
        &[2, fit.is_some() as u32],
        "",
        "",
        "",
        "",
    )
    .0
    {
        0 => Ok(fit.unwrap()),
        _ => err(
            "type-state-initializer",
            crate::enums::initializer_error(&s.name, &declared, value, &ty),
            value.span(),
        ),
    }
}
pub(crate) fn action_call(
    name: &str,
    target: Ref,
    params: Option<&[Ty]>,
    args: &[Expr],
    span: Span,
    scope: &Scope,
    shapes: &Shapes,
) -> Result<Ty, TypeError> {
    let p = input::curry(params, args, scope.action_captures(target));
    let note = crate::shadows::note(name, Some(scope.component()), shapes);
    let (code, data) = ask(
        k::ct_components_curry,
        &p,
        shown(name).as_bytes(),
        &note,
        "",
        &[],
    );
    if code == 2 {
        return err("type-arity", String::from_utf8(data).unwrap(), span);
    }
    for (i, op) in data.iter().enumerate() {
        match op {
            0 => {
                infer(&args[i], scope, shapes)?;
            }
            1 => {
                crate::calls::argument_type(
                    name,
                    &args[i],
                    &params.unwrap()[i],
                    scope,
                    shapes,
                    true,
                )?;
            }
            _ => unreachable!(),
        }
    }
    Ok(Ty::Action(if code == 0 {
        None
    } else {
        Some(params.unwrap()[data.len()..].to_vec())
    }))
}

impl<'a> Expansion<'a> {
    pub(crate) fn checked(
        expanded: &'a Expanded,
        file: &'a contract_syntax::File,
        types: &'a Types,
    ) -> Self {
        let mut header = vec![0];
        for c in file.components.iter().skip(1) {
            for p in c.actions.iter().flat_map(|a| &a.params) {
                header.push(p.ty.is_some() as u32)
            }
        }
        let mut component_params = vec![];
        if text(k::ct_components_expanded, &header, "", "", "", "").0 != 0 {
            let (x, rows) = input::expansion(file, types);
            for (instance, name) in expanded.component_actions() {
                let i = text(
                    k::ct_components_expanded,
                    &x.p,
                    &x.a,
                    &instance.component,
                    shown(name),
                    "",
                )
                .0;
                component_params.push(i.checked_sub(1).map(|j| rows[j as usize]))
            }
        }
        Self {
            owners: Some(&expanded.owners),
            curried_args: Some(&expanded.curried_args),
            component_params,
        }
    }
}

fn probe(p: &[u32]) -> u32 {
    text(k::ct_components_probe, p, "", "", "", "").0
}
impl Scope {
    fn push_name(&mut self, item: (String, Ref, Ty)) {
        let last = probe(&[4, self.frames.len() as u32]);
        self.push_name_at(last as usize, item)
    }
    pub(crate) fn retype(&mut self, index: usize, t: Ty) {
        // K supplied the absolute slot. Retain the shared Rust frame until this write.
        Arc::make_mut(&mut self.frames[0]).names[index].2 = t
    }
    fn retype_written(&mut self, c: &Component, ct: &ComponentTypes, written: &[usize]) {
        let p = input::written(c, ct, written, self);
        let result = ask(k::ct_components_probe, &p, &[], "", "", &[]).1;
        for slot in indices(&result) {
            self.retype(slot, ct.slots[slot - ct.props.len()].clone())
        }
        #[cfg(test)]
        crate::scope_tests::all_slots_retyped(self, c, ct);
    }
}
fn state_scope(c: &Component, ct: &ComponentTypes) -> Scope {
    let mut scope = Scope::default();
    let count = probe(&[3, c.props.len() as u32, c.injects.len() as u32]);
    scope.push(
        c.props
            .iter()
            .chain(&c.injects)
            .take(count as usize)
            .enumerate()
            .map(|(i, p)| (p.name.clone(), Ref::Prop(i as u32), ct.props[i].clone()))
            .collect(),
    );
    scope
}
fn revisit(
    c: &Component,
    ct: &mut ComponentTypes,
    t: &Types,
    owners: Option<&[Owner]>,
    sink: &mut Sink,
) {
    let mut scope = state_scope(c, ct);
    for (i, s) in c.states.iter().enumerate() {
        let owner = owners
            .and_then(|v| v.get(i))
            .map_or(0, |v| input::owner(*v));
        if text(
            k::ct_components_state,
            &[3, i as u32, owner, input::tag(&ct.slots[i])],
            "",
            "",
            "",
            "",
        )
        .0 != 0
        {
            match state_type(s, &scope, &t.shapes) {
                Err(e) => sink.push(e),
                Ok(new) => {
                    if let Some(ty) = crate::fits(&ct.slots[i], &new, &s.expr, &scope, &t.shapes) {
                        ct.slots[i] = ty
                    } else {
                        let (_, message) = text(
                            k::ct_components_state,
                            &[4],
                            &s.name,
                            &new.to_string(),
                            &ct.slots[i].to_string(),
                            "",
                        );
                        sink.push(TypeError {
                            id: "type-state-initializer",
                            message,
                            span: s.expr.span(),
                        })
                    }
                }
            }
        }
        scope.push_name((s.name.clone(), Ref::Slot(i as u32), ct.slots[i].clone()))
    }
}

pub(crate) fn handler_attr(name: &str) -> bool {
    text(k::ct_components_hides, &[0], name, "", "", "").0 != 0
}
fn hides(c: &Component, p: &Param, t: &Ty, kind: &str, sh: &Shapes) -> Option<TypeError> {
    if text(
        k::ct_components_hides,
        &[1, input::tag(t), sh.fns.contains_key(&p.name) as u32],
        "",
        "",
        "",
        "",
    )
    .0 == 0
    {
        return None;
    }
    let visit = |e: &Expr| first_free(e, &|name| name == p.name, &mut |_| false);
    let (_, call) = c
        .derives
        .iter()
        .chain(&c.states)
        .chain(&c.provides)
        .find_map(|s| visit(&s.expr))
        .or_else(|| {
            Node::walk(&c.view).find_map(|n| {
                if let Node::Element {
                    positional, attrs, ..
                } = n
                {
                    positional.iter().find_map(visit).or_else(|| {
                        attrs.iter().find_map(|a| {
                            if let Expr::Call(name, args, ..) = &a.value {
                                if text(k::ct_components_hides, &[2, 1], name, &p.name, &a.name, "")
                                    .0
                                    != 0
                                {
                                    return args.iter().find_map(visit);
                                }
                            }
                            visit(&a.value)
                        })
                    })
                } else {
                    n.exprs().find_map(visit)
                }
            })
        })?;
    let (_, message) = text(
        k::ct_components_hides,
        &[3, call.line],
        &p.name,
        &c.name,
        kind,
        "",
    );
    Some(TypeError {
        id: "type-prop-hides-fn",
        message,
        span: p.span,
    })
}
fn resolve_handlers(
    nodes: &[Node],
    scope: &Scope,
    c: &Component,
    names: &crate::actions::Names<'_>,
    ct: &mut ComponentTypes,
    sh: &Shapes,
    errors: &mut Vec<(usize, TypeError)>,
) -> Result<(), TypeError> {
    for node in nodes {
        crate::uses::dispatch(node, scope, sh, true, |list, inner| {
            if let Some(kids) = list {
                return resolve_handlers(kids, inner, c, names, ct, sh, errors);
            }
            let Node::Element { tag, attrs, .. } = node else {
                unreachable!()
            };
            handlers(tag, attrs, inner, c, names, ct, sh, errors)
        })?
    }
    Ok(())
}
#[inline(never)]
fn handlers(
    tag: &str,
    attrs: &[contract_syntax::Attr],
    scope: &Scope,
    c: &Component,
    names: &crate::actions::Names<'_>,
    ct: &mut ComponentTypes,
    sh: &Shapes,
    errors: &mut Vec<(usize, TypeError)>,
) -> Result<(), TypeError> {
    let ctrl = contract_syntax::input_control(tag, attrs);
    let pc = contract_syntax::payload_control(tag, attrs);
    let x = input::controls(attrs);
    let dynamic = text(k::ct_components_control, &x.p, tag, &x.a, "", "").0;
    for a in attrs {
        let (name, args, form): (&str, &[Expr], u32) = match &a.value {
            Expr::Ident(name, ..) => (name, &[], 1),
            Expr::Call(name, args, ..) => (name, args, 2),
            _ => ("", &[], 0),
        };
        let index = names.actions.get(name).copied();
        let (header, message) = text(
            k::ct_components_control,
            &[
                1,
                form,
                index.is_some() as u32,
                args.len() as u32,
                index.map_or(0, |i| ct.actions[i].len() as u32),
            ],
            tag,
            &a.name,
            "",
            "",
        );
        if header == 0 {
            continue;
        }
        if header == 1 {
            return err("type-handler-event", message, a.span);
        }
        let ai = index.unwrap();
        let action = &c.actions[ai];
        let ts = &mut ct.actions[ai];
        for (i, arg) in args.iter().take((header - 2) as usize).enumerate() {
            let got = infer(arg, scope, sh)?;
            let t = &ts[i];
            let u = t.unify(&got);
            let p = input::constraint(
                t,
                action.params[i].ty.is_some(),
                checks::accepts_expr(t, arg, &got, scope, sh),
                u.is_some(),
            );
            let (op, message) = text(
                k::ct_components_control,
                &p,
                shown(name),
                &t.to_string(),
                &got.to_string(),
                &crate::enums::rejection(t, arg),
            );
            match op {
                1 => return err("type-argument", message, arg.span()),
                2 => ts[i] = u.unwrap(),
                _ => (),
            }
        }
        let event = contract_syntax::typed_event(&a.name, pc);
        let record = crate::event_record(event);
        let p = input::payload(
            ts,
            args.len(),
            pc,
            dynamic != 0,
            record,
            errors.iter().any(|v| v.0 == ai),
        );
        let (status, data) = ask(
            k::ct_components_payload,
            &p,
            a.name.as_bytes(),
            name,
            event,
            ctrl.unwrap_or("").as_bytes(),
        );
        if status == 1 {
            return err(
                "type-cannot-infer",
                String::from_utf8(data).unwrap(),
                attrs[(dynamic - 1) as usize].span,
            );
        }
        if status == 4 {
            let params = action
                .params
                .iter()
                .map(|p| p.name.clone())
                .zip(ts.iter().cloned())
                .collect::<Vec<_>>();
            let types = args
                .iter()
                .map(|arg| infer(arg, scope, sh).ok())
                .collect::<Vec<_>>();
            let message = crate::handler_arity_message(&a.name, pc, name, args, &params, &types);
            errors.push((
                ai,
                TypeError {
                    id: "analyze-handler-arity",
                    message,
                    span: a.span,
                },
            ))
        }
        let start = indices(&data).next().unwrap();
        for (j, &item) in data[4..].iter().enumerate() {
            let i = start + j;
            let ty = match item {
                3 => Ty::Number,
                4 => Ty::String,
                5 => Ty::Bool,
                13 => Ty::List(Box::new(Ty::Record("Picked".into()))),
                14 => Ty::Record("InputEvent".into()),
                15 => Ty::Record("MarkdownSelection".into()),
                16 => Ty::Option(Box::new(Ty::String)),
                17 => Ty::Record(record.unwrap().into()),
                _ => unreachable!(),
            };
            let param = &action.params[i];
            let declared = &ts[i];
            let p = input::unify(
                declared,
                param.ty.is_some(),
                &ty,
                status == 3,
                pc,
                &action.name,
            );
            let (op, message) = text(
                k::ct_components_unify,
                &p,
                &param.name,
                &ty.to_string(),
                &declared.to_string(),
                &format!("{}{}", action.name, a.name),
            );
            match op {
                1 => ts[i] = declared.unify(&ty).unwrap(),
                2 => return err("type-handler-payload", message, a.span),
                _ => (),
            }
        }
    }
    Ok(())
}

fn share(c: &Component, ct: &mut ComponentTypes) {
    let (x, params) = input::captures(c, ct, None);
    let data = ask(k::ct_components_captures, &x.p, x.a.as_bytes(), "", "", &[]).1;
    let mut ops = indices(&data);
    let mut patches = vec![];
    while let Some(i) = ops.next() {
        let (a, b) = params[i];
        let (u, v) = params[ops.next().unwrap()];
        if let Some(t) = ct.actions[a][b].unify(&ct.actions[u][v]) {
            patches.push((a, b, t))
        }
    }
    for (a, b, t) in patches {
        ct.actions[a][b] = t
    }
}
fn late(c: &Component, ct: &ComponentTypes, mis: &[(usize, TypeError)], sink: &mut Sink) {
    let failed = !sink.errors.is_empty();
    for (s, t) in c.states.iter().zip(&ct.slots) {
        let (code, message) = text(
            k::ct_components_signature,
            &[3, t.is_complete() as u32, failed as u32, input::tag(t)],
            &s.name,
            "",
            "",
            "",
        );
        if code != 0 {
            sink.push(TypeError {
                id: "type-cannot-infer",
                message,
                span: s.span,
            })
        }
    }
    let (x, params) = input::captures(c, ct, Some((failed, mis)));
    let data = ask(k::ct_components_captures, &x.p, x.a.as_bytes(), "", "", &[]).1;
    for op in indices(&data) {
        let (a, b) = params[op / 2];
        let p = &c.actions[a].params[b];
        let mut span = p.span;
        let message = if op % 2 == 0 {
            text(k::ct_components_captures, &[3], &p.name, "", "", "").1
        } else {
            let (t, rows) = input::handoff(c);
            let i = text(k::ct_components_captures, &t.p, &t.a, &p.name, "", "").0;
            if i == 0 {
                text(k::ct_components_captures, &[4], "", "", "", "").1
            } else {
                let (caller, callee, site) = rows[(i - 1) as usize];
                span = site.unwrap();
                text(
                    k::ct_components_captures,
                    &[5],
                    shown(caller),
                    shown(callee),
                    "",
                    "",
                )
                .1
            }
        };
        sink.push(TypeError {
            id: "type-cannot-infer",
            message,
            span,
        })
    }
}
fn body(
    c: &Component,
    i: usize,
    ct: &mut ComponentTypes,
    scope: &mut Scope,
    sh: &Shapes,
    names: &crate::actions::Names<'_>,
    bindings: Option<&crate::calls::Bindings<'_>>,
    sink: &mut Sink,
) {
    let a = &c.actions[i];
    scope.push(
        a.params
            .iter()
            .enumerate()
            .map(|(j, p)| {
                (
                    p.name.clone(),
                    Ref::Param(j as u32),
                    ct.actions[i][j].clone(),
                )
            })
            .collect(),
    );
    scope.enter_action();
    if bindings.is_some() {
        crate::properties::check_requires_list(&a.requires, scope, sh, sink)
    }
    let writes = crate::actions::check_body(
        a,
        scope,
        names,
        ct,
        sh,
        bindings.unwrap_or(&Default::default()),
        sink,
    );
    scope.pop();
    scope.retype_written(c, ct, &writes)
}

fn settle(
    c: &Component,
    ct: &mut ComponentTypes,
    t: &Types,
    owners: Option<&[Owner]>,
    deps: &derives::Dependencies,
    sink: &mut Sink,
) {
    let mut round = 0;
    loop {
        deps.settle(c, ct, t);
        let mut p = vec![0];
        p.extend(ct.slots.iter().map(|ty| ty.is_complete() as u32));
        if probe(&p) == 0 {
            break;
        }
        let mut candidate = ct.clone();
        let mut scratch = Sink::default();
        let mut sc = t.component_scope(c, &candidate);
        let names = crate::actions::Names::new(c);
        for i in 0..c.actions.len() {
            body(
                c,
                i,
                &mut candidate,
                &mut sc,
                &t.shapes,
                &names,
                None,
                &mut scratch,
            )
        }
        let next = probe(&[
            1,
            (candidate.slots != ct.slots) as u32,
            round,
            c.states.len() as u32,
        ]);
        ct.slots = candidate.slots;
        if next == 0 {
            break;
        }
        revisit(c, ct, t, owners, sink);
        if next == 2 {
            break;
        }
        round += 1
    }
}

fn signature(
    i: usize,
    c: &Component,
    ct: &mut ComponentTypes,
    scope: &Scope,
    sh: &Shapes,
    prior: &[Ty],
    sink: &mut Sink,
) {
    let r = &c.resources[i];
    let result = crate::each::answer(r, &ct.resources[i]);
    let each = crate::each::args_scope(r, scope, sh).0;
    let args = each.as_ref().unwrap_or(scope);
    let page = text(
        k::ct_components_signature,
        &[5, r.pages.is_some() as u32],
        "",
        "",
        "",
        "",
    )
    .0;
    let gate = if page == 9 {
        sink.keep_unit(crate::pages::check_next(
            r.pages.as_ref().unwrap(),
            &result,
            scope,
            sh,
        ));
        scope
    } else {
        args
    };
    sink.keep_unit(crate::each::gate(r, gate, sh));
    let params = r
        .args
        .iter()
        .zip(prior)
        .map(|(arg, ty)| {
            if text(
                k::ct_components_signature,
                &[0, input::tag(ty)],
                "",
                "",
                "",
                "",
            )
            .0 == 0
            {
                return Ty::Unknown;
            }
            let value = infer(arg, args, sh).unwrap_or(Ty::Unknown);
            let (code, message) = text(
                k::ct_components_signature,
                &[1, input::tag(&value), value.is_complete() as u32],
                &r.source,
                &value.to_string(),
                "",
                "",
            );
            if code != 0 {
                sink.push(TypeError {
                    id: "type-cannot-infer",
                    message,
                    span: arg.span(),
                })
            }
            value
        })
        .collect();
    sink.keep_unit(
        crate::account::resource(r, &result, sh)
            .and_then(|()| record_source(ct, &r.source, params, result, r.span)),
    )
}
fn placeholder(
    i: usize,
    c: &Component,
    ct: &mut ComponentTypes,
    scope: &Scope,
    sh: &Shapes,
    sink: &mut Sink,
) {
    let r = &c.resources[i];
    let p = r.placeholder.as_ref().unwrap();
    let found = p
        .args
        .iter()
        .find_map(|arg| first_free(arg, &|_| false, &mut |name| scope.lookup(name).is_some()));
    let (code, message) = text(
        k::ct_components_signature,
        &[
            2,
            sh.declared.contains(&p.source) as u32,
            found.is_some() as u32,
        ],
        &r.name,
        &p.source,
        found.as_ref().map_or("", |x| x.0.as_str()),
        "",
    );
    match code {
        3 => {
            if let Err(errors) =
                crate::placeholder::materialize(&ct.resources[i], &p.args, sh, &r.name, p.span)
            {
                for e in errors {
                    sink.push(e)
                }
            }
        }
        4 => sink.push(TypeError {
            id: "type-placeholder-shape",
            message,
            span: p.span,
        }),
        5 => sink.push(TypeError {
            id: "type-placeholder-reads",
            message,
            span: found.unwrap().1,
        }),
        6 => {
            let sc = Scope::default();
            let params = p
                .args
                .iter()
                .map(|a| sink.keep(crate::source_argument(a, &p.source, &sc, sh)))
                .collect();
            let result = crate::each::answer(r, &ct.resources[i]);
            sink.keep_unit(
                crate::account::other(&p.source, p.span)
                    .and_then(|()| record_source(ct, &p.source, params, result, p.span)),
            )
        }
        _ => unreachable!(),
    }
}
pub(crate) fn check_component(
    c: &Component,
    t: &Types,
    owners: Option<&[Owner]>,
    sink: &mut Sink,
) -> ComponentTypes {
    check_component_with(c, t, owners, &[], sink)
}
pub(crate) fn check_component_with(
    c: &Component,
    t: &Types,
    owners: Option<&[Owner]>,
    inferred: &[Vec<Ty>],
    sink: &mut Sink,
) -> ComponentTypes {
    check_component_expanded(
        c,
        t,
        &Expansion {
            owners,
            ..Default::default()
        },
        inferred,
        sink,
    )
}

fn duplicate_checks(c: &Component, sink: &mut Sink) {
    let (x, rows) = input::declarations(c);
    let bytes = ask(
        k::ct_components_duplicates,
        &x.p,
        x.a.as_bytes(),
        "",
        "",
        &[],
    )
    .1;
    let mut commands = indices(&bytes);
    while let Some(i) = commands.next() {
        let (name, span) = rows[i];
        let first = rows[commands.next().unwrap()].1;
        let message = text(
            k::ct_components_declare,
            &[0, first.line],
            name,
            &c.name,
            "",
            "",
        )
        .1;
        sink.push(TypeError {
            id: "type-duplicate-name",
            message,
            span,
        })
    }
}

#[inline(never)]
pub(crate) fn check_component_expanded(
    c: &Component,
    t: &Types,
    expansion: &Expansion<'_>,
    inferred: &[Vec<Ty>],
    sink: &mut Sink,
) -> ComponentTypes {
    let sh = &t.shapes;
    let owners = expansion.owners;
    let mut ct = ComponentTypes {
        name: c.name.clone(),
        ..Default::default()
    };
    let plan = input::pipeline(c, owners, sh);
    let bytes = ask(k::ct_components_pipeline, &plan, &[], "", "", &[]).1;
    let mut scope = Scope::default();
    let mut deps = None;
    let mut mark = 0;
    let mut resource_args = Vec::<Vec<Ty>>::new();
    let mut errors = vec![];
    let names = crate::actions::Names::new(c);
    let mut base = None;
    let mut arms = Default::default();
    for cmd in indices(&bytes) {
        let i = cmd / 32;
        let op = cmd % 32;
        match op {
            1 => duplicate_checks(c, sink),
            2 | 3 => {
                let (p, kind) = if op == 2 {
                    (&c.props[i], "prop")
                } else {
                    (&c.injects[i], "inject")
                };
                let (code, message) = text(
                    k::ct_components_declare,
                    &[op as u32 - 1, p.ty.is_some() as u32],
                    &p.name,
                    "",
                    "",
                    "",
                );
                let ty = sink.keep(match code {
                    0 => sh.resolve(p.ty.as_ref().unwrap()),
                    2 => err("type-prop-untyped", message, p.span),
                    3 => err("type-inject-untyped", message, p.span),
                    _ => unreachable!(),
                });
                if let Some(e) = hides(c, p, &ty, kind, sh) {
                    sink.push(e)
                }
                ct.props.push(ty)
            }
            4 => {
                let r = &c.resources[i];
                let (code, what) = text(
                    k::ct_components_declare,
                    &[3, r.pages.is_some() as u32],
                    &r.name,
                    "",
                    "",
                    "",
                );
                let v = crate::each::visible(r, sink.keep(sh.resolve_value(&r.shape, &what)));
                if code == 5 {
                    sink.keep_unit(sh.bounded(&v, r.pages.as_ref().unwrap().span))
                }
                ct.resources.push(v)
            }
            5 => {
                let m = &c.mutations[i];
                let what = text(k::ct_components_declare, &[4], &m.name, "", "", "").1;
                let value = sink.keep(sh.resolve_value(&m.shape, &what));
                sink.keep_unit(sh.bounded(&Ty::Option(Box::new(value.clone())), m.shape.span()));
                ct.mutations.push(value);
                crate::mutations::check(c, m, sink)
            }
            6 => scope = state_scope(c, &ct),
            7..=9 => {
                let s = &c.states[i];
                let ty = match op {
                    7 => sink.keep(match initializer_scope(c, i, &scope, sh) {
                        Some(e) => Err(e),
                        None => state_type(s, &scope, sh),
                    }),
                    8 => Ty::Unknown,
                    _ => Ty::Record("Router".into()),
                };
                scope.push_name((s.name.clone(), Ref::Slot(i as u32), ty.clone()));
                ct.slots.push(ty)
            }
            10 => {
                let action = &c.actions[i];
                let args = action
                    .params
                    .iter()
                    .enumerate()
                    .map(|(j, p)| {
                        let given = inferred.get(i).and_then(|v| v.get(j));
                        let (code, label) = text(
                            k::ct_components_declare,
                            &[5, p.ty.is_some() as u32, given.is_some() as u32],
                            &p.name,
                            &action.name,
                            "",
                            "",
                        );
                        match code {
                            7 => Ty::Unknown,
                            8 => given.unwrap().clone(),
                            9 => sink.keep(sh.resolve_value(p.ty.as_ref().unwrap(), &label)),
                            _ => unreachable!(),
                        }
                    })
                    .collect();
                ct.actions.push(args)
            }
            11 => {
                ct.derives.resize(c.derives.len(), Ty::Unknown);
                let _ = infer_owned_state_initializers(c, &mut ct, t, owners);
                deps = Some(derives::Dependencies::new(c))
            }
            12 => settle(c, &mut ct, t, owners, deps.as_ref().unwrap(), sink),
            13 => {
                scope = t.component_scope(c, &ct);
                mark = sink.errors.len()
            }
            14 => {
                let r = &c.resources[i];
                let (each, errs) = crate::each::args_scope(r, &scope, sh);
                for e in errs {
                    sink.push(e)
                }
                resource_args.push(
                    r.args
                        .iter()
                        .map(|arg| {
                            sink.keep(crate::source_argument(
                                arg,
                                &r.source,
                                each.as_ref().unwrap_or(&scope),
                                sh,
                            ))
                        })
                        .collect(),
                )
            }
            15 => sink.keep_unit(infer_owned_state_initializers(c, &mut ct, t, owners)),
            16 => {
                scope = t.component_scope(c, &ct);
                sink.keep_unit(resolve_handlers(
                    &c.view,
                    &scope,
                    c,
                    &names,
                    &mut ct,
                    sh,
                    &mut errors,
                ))
            }
            17 => crate::calls::refine(c, &mut ct, t),
            18 => share(c, &mut ct),
            19 => {
                for (ai, e) in &errors {
                    let mut p = vec![4];
                    p.extend(ct.actions[*ai].iter().map(|v| v.is_complete() as u32));
                    if text(k::ct_components_signature, &p, "", "", "", "").0 != 0 {
                        sink.push(e.clone())
                    }
                }
            }
            20 => {
                scope = t.component_scope(c, &ct);
                let wanted = expansion
                    .curried_args
                    .into_iter()
                    .flat_map(|m| m.values().map(|v| v.1))
                    .collect::<Vec<_>>();
                if !wanted.is_empty() {
                    base = Some(scope.clone())
                }
                arms = checks::owned_scopes(c, &ct, t, &wanted)
            }
            21 => {
                let curried = expansion
                    .curried_args
                    .into_iter()
                    .flatten()
                    .filter_map(|(name, (arg, owner))| {
                        let arm = match owner {
                            Owner::Arm { tag, arm } => arms.get(&(*tag, *arm)),
                            _ => None,
                        };
                        let code = text(
                            k::ct_components_expanded,
                            &[
                                2,
                                base.is_some() as u32,
                                input::owner(*owner),
                                arm.is_some() as u32,
                            ],
                            "",
                            "",
                            "",
                            "",
                        )
                        .0;
                        let sc = match code {
                            1 => base.as_ref(),
                            2 => arm,
                            _ => None,
                        }?;
                        Some((name.as_str(), (arg, sc)))
                    })
                    .collect();
                let calls = crate::calls::Bindings {
                    curried,
                    component_params: &expansion.component_params,
                };
                body(c, i, &mut ct, &mut scope, sh, &names, Some(&calls), sink)
            }
            22 => {
                let later = sink.errors.split_off(mark);
                deps.as_ref().unwrap().check(c, &mut ct, t, sink);
                for e in later {
                    sink.push(e)
                }
                scope = t.component_scope(c, &ct)
            }
            23 => signature(i, c, &mut ct, &scope, sh, &resource_args[i], sink),
            24 => placeholder(i, c, &mut ct, &scope, sh, sink),
            25 => {
                late(c, &ct, &errors, sink);
                scope = t.component_scope(c, &ct)
            }
            26 => {
                sink.keep(infer(&c.provides[i].expr, &scope, sh));
            }
            27 => check_view(&c.view, &scope, sh, sink),
            28 => crate::tasks::check_tasks(c, &scope, sh, sink),
            29 => crate::tasks::sequences::check(c, owners.is_some(), &scope, sh, sink),
            30 => crate::properties::check_component_properties(c, &ct, &scope, sh, sink),
            _ => unreachable!(),
        }
    }
    ct
}
