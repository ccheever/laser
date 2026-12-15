use crate::{
    checks,
    cp::{ask, k, text},
    cp_input as input, infer, ComponentTypes, Ref, Scope, Shapes, Sink, Ty, TypeError, Types,
};
use contract_syntax::{Component, Expr, File, Node, Span};
pub(super) fn check_action_binding(
    name: &str,
    value: &Expr,
    span: Span,
    computed: bool,
    provided: bool,
) -> Result<(), TypeError> {
    let p = input::binding(value, computed, provided);
    let (code, message) = text(k::ct_components_binding, &p, name, "", "", "");
    let id = match code {
        1 => "type-action-prop-shape",
        2 => "type-action-provide-shape",
        _ => return Ok(()),
    };
    Err(TypeError { id, message, span })
}
pub(super) fn computed_action(value: &Expr, scope: &Scope, types: &Types, file: &File) -> bool {
    let query =
        |x: &input::Tape, key: &str| text(k::ct_components_computed, &x.p, &x.a, key, "", "").0;
    let (x, key) = input::computed(value, scope, file);
    let requested = query(&x, scope.component());
    if requested < 2 {
        return requested != 0;
    }
    let i = (requested - 2) as usize;
    let c = &file.components[i];
    let fields = contract_syntax::inline::resolved_derives(c).unwrap_or_default();
    let binding = query(&input::resolved(&fields), key);
    if binding < 2 {
        return binding != 0;
    }
    let next = &fields[(binding - 2) as usize].1;
    let inner = types.component_scope(c, &types.components[i]);
    let reply = check_action_binding(
        key,
        next,
        value.span(),
        computed_action(next, &inner, types, file),
        false,
    );
    text(
        k::ct_components_computed,
        &[2, reply.is_err() as u32],
        "",
        "",
        "",
        "",
    )
    .0 != 0
}

fn provisional_scope(c: &Component, types: &Types, routes: bool) -> Scope {
    let resolve = |t: &contract_syntax::TypeExpr| types.shapes.resolve(t).unwrap_or(Ty::Unknown);
    let param = |p: &contract_syntax::Param| p.ty.as_ref().map_or(Ty::Unknown, resolve);
    let mut ct = ComponentTypes {
        props: c.props.iter().chain(&c.injects).map(param).collect(),
        slots: vec![Ty::Unknown; c.states.len()],
        derives: vec![Ty::Unknown; c.derives.len()],
        resources: c
            .resources
            .iter()
            .map(|r| crate::each::visible(r, resolve(&r.shape)))
            .collect(),
        mutations: c.mutations.iter().map(|m| resolve(&m.shape)).collect(),
        actions: c
            .actions
            .iter()
            .map(|a| a.params.iter().map(param).collect())
            .collect(),
        ..ComponentTypes::default()
    };
    let mut scope = types.component_scope(c, &ct);
    let mut p = input::provisional(c, routes, &scope);
    let mut answers = vec![None; c.derives.len()];
    let mut round = 0;
    loop {
        let data = ask(k::ct_components_provisional, &p, &[], "", "", &[]).1;
        let mut queried = false;
        for word in data.chunks_exact(4) {
            let cmd = u32::from_le_bytes(word.try_into().unwrap()) as usize;
            let slot = cmd / 4;
            let i = slot - ct.props.len();
            match cmd % 4 {
                1 | 2 => {
                    let ty = if cmd % 4 == 2 {
                        Ty::Record("Router".into())
                    } else {
                        infer(&c.states[i].expr, &scope, &types.shapes).unwrap_or(Ty::Unknown)
                    };
                    scope.retype(slot, ty.clone());
                    ct.slots[i] = ty
                }
                3 => {
                    let index = i - ct.slots.len();
                    let ty: Ty = answers[index].take().unwrap();
                    scope.retype(slot, ty.clone());
                    ct.derives[index] = ty
                }
                _ => {
                    let index = i - ct.slots.len();
                    answers[index] = Some(
                        infer(&c.derives[index].expr, &scope, &types.shapes).unwrap_or(Ty::Unknown),
                    );
                    queried = true
                }
            }
        }
        if !queried {
            break;
        }
        p[0] = 1;
        p[5] = round;
        for (i, reply) in answers.iter().enumerate() {
            p[6 + i] = reply.as_ref().is_some_and(|t| *t != ct.derives[i]) as u32
        }
        round += 1
    }
    #[cfg(test)]
    crate::scope_tests::same_declarations(&scope, &types.component_scope(c, &ct));
    scope
}
fn indices(bytes: &[u8]) -> impl Iterator<Item = usize> + '_ {
    bytes
        .chunks_exact(4)
        .map(|v| u32::from_le_bytes(v.try_into().unwrap()) as usize)
}
fn use_plan(
    file: &File,
    types: Option<&Types>,
    name: &str,
    args: &[contract_syntax::Attr],
    actions: bool,
) -> (u32, Vec<u8>) {
    let x = input::uses(file, types, args, actions);
    ask(k::ct_components_uses, &x.p, x.a.as_bytes(), name, "", &[])
}
fn prop_names(file: &File, sink: &mut Sink) -> Vec<Span> {
    let mut explained = vec![];
    for n in file.components.iter().flat_map(|c| Node::walk(&c.view)) {
        let Node::Use {
            name, args, span, ..
        } = n
        else {
            continue;
        };
        let (id, bytes) = use_plan(file, None, name, args, false);
        let mut plan = indices(&bytes);
        if let Some(first) = plan.next() {
            let target = &file.components[(id - 1) as usize];
            let given = &args[first / 4];
            sink.push(checks::unknown_props(target, args, given.span));
            if let Some(index) = plan.next() {
                let meant = target.props[index].name.as_str();
                if contract_syntax::suggestion(&given.name, [meant]) == Some(meant) {
                    explained.push(*span)
                }
            }
        }
    }
    explained
}
fn arguments(
    n: &Node,
    scope: &Scope,
    types: &Types,
    file: &File,
    actions: bool,
) -> Result<(), TypeError> {
    let Node::Use {
        name, args, span, ..
    } = n
    else {
        unreachable!()
    };
    let (id, bytes) = use_plan(file, Some(types), name, args, actions);
    if id == 0 {
        return crate::err(
            "type-unknown-component",
            file.unknown_component_message(name),
            *span,
        );
    }
    let target = &file.components[(id - 1) as usize];
    let mut plan = indices(&bytes);
    while let Some(cmd) = plan.next() {
        let i = cmd / 4;
        match cmd % 4 {
            0 => return Err(checks::unknown_props(target, args, args[i].span)),
            3 => {
                return crate::err(
                    "type-missing-prop",
                    target.missing_props_message(args),
                    *span,
                )
            }
            _ => {
                let key = &target.props[i].name;
                let arg = &args[plan.next().unwrap()];
                if cmd % 4 == 2 {
                    check_action_binding(
                        key,
                        &arg.value,
                        arg.span,
                        computed_action(&arg.value, scope, types, file),
                        false,
                    )?
                }
                let want = &types.components[(id - 1) as usize].props[i];
                let got = infer(&arg.value, scope, &types.shapes)?;
                let accepts = checks::accepts_expr(want, &arg.value, &got, scope, &types.shapes);
                let (code, message) = text(
                    k::ct_components_argument,
                    &[accepts as u32],
                    key,
                    &want.to_string(),
                    &got.to_string(),
                    &crate::enums::rejection(want, &arg.value),
                );
                if code != 0 {
                    return crate::err("type-prop", message, arg.span);
                }
            }
        }
    }
    Ok(())
}
pub(crate) fn dispatch(
    n: &Node,
    scope: &Scope,
    sh: &Shapes,
    refine: bool,
    mut apply: impl FnMut(Option<&[Node]>, &Scope) -> Result<(), TypeError>,
) -> Result<(), TypeError> {
    let x = input::view_input(n, scope, sh, refine);
    let (code, bytes) = ask(
        k::ct_components_view,
        &x.p,
        x.ty.to_string().as_bytes(),
        "",
        "",
        &[],
    );
    match code {
        1 => return Err(x.fault.unwrap()),
        2 | 3 => {
            return crate::err(
                if code == 2 {
                    "type-each-list"
                } else {
                    "type-match-subject"
                },
                String::from_utf8(bytes).unwrap(),
                x.span,
            )
        }
        _ => (),
    }
    for word in indices(&bytes) {
        let list = word / 8;
        let mut inner;
        let sc = match word % 8 {
            0 => scope,
            6 | 7 => {
                apply(None, scope)?;
                continue;
            }
            op => {
                inner = scope.clone();
                match (op, n, &x.ty) {
                    (1, Node::Each { var, index, .. }, Ty::List(t) | Ty::BoundedList(t, _)) => {
                        inner.push_each(var, index.as_deref(), *t.clone())
                    }
                    (2, Node::Match { some, .. }, Ty::Option(t)) => {
                        inner.push_region(Some((some.0.clone(), Ref::Bound(0), *t.clone())))
                    }
                    (3, _, _) => inner.push_region(None),
                    (4, Node::MatchArms { arms, .. }, _) => {
                        inner.push_region(None);
                        let binds = crate::match_arms::arm_bindings_lenient(
                            &x.class,
                            &arms[list].pattern,
                            sh,
                        );
                        if !binds.is_empty() {
                            inner.push(
                                binds
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, (b, t))| (b, Ref::Local(i as u32), t))
                                    .collect(),
                            )
                        }
                    }
                    (5, Node::Let { name, .. }, t) => {
                        inner.push(vec![(name.clone(), Ref::Local(0), t.clone())])
                    }
                    _ => unreachable!(),
                }
                &inner
            }
        };
        apply(Some(n.child_lists().nth(list).unwrap()), sc)?
    }
    Ok(())
}
#[inline(never)]
fn walk(nodes: &[Node], sc: &Scope, t: &Types, f: &File, actions: bool, sink: &mut Sink) {
    for n in nodes {
        let r = dispatch(n, sc, &t.shapes, false, |list, scope| match list {
            Some(kids) => {
                walk(kids, scope, t, f, actions, sink);
                Ok(())
            }
            None => arguments(n, scope, t, f, actions),
        });
        sink.keep_unit(r)
    }
}
pub(crate) fn check_uses(
    nodes: &[Node],
    scope: &Scope,
    types: &Types,
    file: &File,
    sink: &mut Sink,
) {
    walk(nodes, scope, types, file, true, sink)
}
pub(crate) fn prefer_call_sites(
    errors: Vec<TypeError>,
    independent: usize,
    file: &File,
    types: &Types,
    expanded: &contract_syntax::Expanded,
) -> Vec<TypeError> {
    let mut sites = Sink::default();
    let explained = prop_names(file, &mut sites);
    let scope = provisional_scope(&expanded.root, types, file.routes.is_some());
    let mut found = Sink::default();
    walk(
        &file.components[0].view,
        &scope,
        types,
        file,
        false,
        &mut found,
    );
    let request = |mode, rows: &[TypeError], fault| {
        let x = input::precedence(file, mode, rows, fault, independent, &explained);
        ask(k::ct_components_prefer, &x.p, x.a.as_bytes(), "", "", &[])
    };
    let (_, data) = request(0, &found.errors, false);
    for i in indices(&data) {
        sites.push(found.errors[i].clone())
    }
    let (code, data) = request(1, &errors, !sites.errors.is_empty());
    if code == 1 {
        return errors;
    }
    for i in indices(&data) {
        sites.push(errors[i].clone())
    }
    let (_, data) = request(2, &sites.errors, false);
    let ordered = indices(&data).map(|i| sites.errors[i].clone()).collect();
    ordered
}
