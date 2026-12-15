use crate::{
    check_injects, component,
    ho::{ask, k, text},
    ho_input as io, infer, routes, uses, Ref, Scope, Shapes, Sink, Ty, TypeError, Types,
};
use contract_syntax::{Component, Expr, File, Node, Span, Stmt, TypeExpr};
type Reply = (u32, String);
fn emit(sink: &mut Sink, span: Span, (code, message): Reply) {
    if code == 0 {
        return;
    }
    let id = [
        "",
        "type-assert-mismatch",
        "type-unknown-prop",
        "type-unknown-action",
        "type-missing-prop",
        "type-preview-prop",
        "type-mismatch",
        "type-action-signature",
        "type-action-arity",
        "type-child-resource",
        "type-route-resource-keep",
        "type-route-resource-state",
    ][code as usize];
    sink.push(TypeError { id, message, span })
}
pub(crate) fn requests(p: &[u32], a: &str) -> Vec<(u32, usize)> {
    let bytes = ask(k::ct_holes_plan, p, a.as_bytes(), "", "", &[]).1;
    bytes
        .chunks_exact(8)
        .map(|pair| {
            (
                u32::from_le_bytes(pair[..4].try_into().unwrap()),
                u32::from_le_bytes(pair[4..].try_into().unwrap()) as usize,
            )
        })
        .collect()
}
fn lookup<'a>(names: impl IntoIterator<Item = &'a str>, key: &str, last: bool) -> Option<usize> {
    let t = io::query(names, last);
    let n = text(k::ct_holes_lookup, &t.p, &t.a, key, "", "").0;
    n.checked_sub(1).map(|v| v as usize)
}
impl Shapes {
    pub(crate) fn resolve_action_ty(&self, params: &[TypeExpr]) -> Result<Ty, TypeError> {
        let mut p = vec![0];
        let mut results = Vec::with_capacity(params.len());
        for param in params {
            let result = self.resolve(param);
            p.push(result.is_err() as u32);
            results.push(result);
            if p.last() == Some(&1) {
                break;
            }
        }
        let index = ask(k::ct_holes_plan, &p, &[], "", "", &[]).0;
        if index != 0 {
            return Err(results.swap_remove(index as usize - 1).unwrap_err());
        }
        Ok(Ty::Action(Some(
            results.into_iter().map(Result::unwrap).collect(),
        )))
    }
}
pub(crate) fn check_children(f: &File, types: &mut Types, sink: &mut Sink) {
    let mut p = vec![1, f.components.len() as u32];
    for c in f.components.iter().skip(1) {
        p.extend([c.resources.len() as u32, c.tasks.len() as u32])
    }
    for (op, i) in requests(&p, "") {
        let c = &f.components[i];
        let route = types.shapes.route_components.contains(&c.name);
        match op {
            1 => {
                for r in &c.resources {
                    let p = [
                        0,
                        route as u32,
                        contract_syntax::inline::device_fact(r) as u32,
                        exact_plan::host_owned_source(&r.source) as u32,
                    ];
                    let reply = text(
                        k::ct_holes_resource,
                        &p,
                        &r.source,
                        &f.components[0].name,
                        &c.name,
                        &r.name,
                    );
                    if reply.0 != 0 {
                        emit(sink, r.span, reply);
                        break;
                    }
                }
            }
            2 => sink.push(TypeError {
                id: "type-child-resource",
                message: crate::tasks::child_owns(&f.components[0].name, c),
                span: c.tasks[0].span,
            }),
            19 => {
                for r in &c.resources {
                    let device = contract_syntax::inline::reads_device(r);
                    let p = [1, route as u32, device as u32, r.keep as u32];
                    emit(
                        sink,
                        r.span,
                        text(k::ct_holes_resource, &p, "", &r.name, "", ""),
                    );
                    if route && !device {
                        let (t, ids) = io::access(c, r);
                        let code = ask(k::ct_holes_resource, &t.p, t.a.as_bytes(), "", "", &[]).0;
                        if code != 0 {
                            let (name, span) = ids[(code - 1) as usize];
                            emit(
                                sink,
                                span,
                                text(k::ct_holes_resource, &[2, 1], "", &r.name, name, ""),
                            )
                        }
                    }
                }
            }
            3 => {
                let ct = component::check_component(c, types, None, sink);
                types.components.push(ct)
            }
            _ => unreachable!(),
        }
    }
}
pub(crate) fn check_root(
    f: &File,
    types: &mut Types,
    ex: &contract_syntax::Expanded,
    sink: &mut Sink,
) -> usize {
    let root = &f.components[0];
    let fields: Vec<_> = f
        .routes
        .iter()
        .flat_map(|r| &r.rows)
        .flat_map(|r| r.fields.iter().map(move |v| (r, v)))
        .collect();
    let mut t = io::Tape::default();
    t.p.extend([
        2,
        f.components.len().min(types.components.len()) as u32,
        root.provides.len() as u32,
    ]);
    for (_, v) in &fields {
        let pair = t.word(&v.name);
        t.p.extend(pair)
    }
    let mut s = Scope::default();
    let mut mark = 0;
    for (op, i) in requests(&t.p, &t.a) {
        match op {
            4 => {
                let c = &f.components[i];
                uses::check_uses(
                    &c.view,
                    &types.component_scope(c, &types.components[i]),
                    types,
                    f,
                    sink,
                )
            }
            5 => {
                mark = sink.errors.len();
                let expansion = component::Expansion::checked(ex, f, types);
                types.components[0] =
                    component::check_component_expanded(&ex.root, types, &expansion, &[], sink);
                s = types.component_scope(&ex.root, &types.components[0]);
            }
            6 => {
                let (row, v) = fields[i];
                sink.keep_unit(routes::pages_source(
                    row,
                    v,
                    &mut types.components[0],
                    &s,
                    &types.shapes,
                ))
            }
            7 => crate::enums::as_written(types, |types| {
                routes::check_route_guards(f, &s, types, sink)
            }),
            8 => uses::check_uses(&root.view, &s, types, f, sink),
            9 => crate::held::root_derives(&ex.root, &types.components[0], sink),
            10 => {
                sink.keep(infer(&root.provides[i].expr, &s, &types.shapes));
            }
            11 => sink.keep_unit(check_injects(
                &root.view,
                &root.provides,
                &s,
                types,
                f,
                &ex.unexpanded,
            )),
            _ => unreachable!(),
        }
    }
    mark
}
pub(crate) fn check_file(f: &File, t: &Types, ex: &contract_syntax::Expanded, sink: &mut Sink) {
    let v = f.names.vnext();
    let mut p = vec![
        3,
        v.map_or(0, |x| x.refinements.len() as u32),
        f.asserts().len() as u32,
        f.assert_scenarios().len() as u32,
        f.previews().len() as u32,
        v.map_or(0, |x| x.holes.len() as u32),
    ];
    let props: Vec<Vec<_>> = f
        .components
        .iter()
        .map(|c| {
            c.props
                .iter()
                .filter_map(|p| match &p.ty {
                    Some(TypeExpr::Action(Some(params), _)) => Some((p.name.as_str(), params)),
                    _ => None,
                })
                .collect()
        })
        .collect();
    p.extend(props.iter().map(|v| v.len() as u32));
    for (op, i) in requests(&p, "") {
        match op {
            12 => {
                let c = &f.components[i];
                let s = t.component_scope(if i == 0 { &ex.root } else { c }, &t.components[i]);
                walk(0, &c.view, &s, t, f, &[], sink)
            }
            13 => {
                let c = &f.components[i];
                let s = t.component_scope(c, &t.components[i]);
                let typed: Vec<_> = props[i]
                    .iter()
                    .map(|(key, v)| {
                        (
                            *key,
                            v.iter()
                                .map(|x| t.shapes.resolve(x).unwrap_or(Ty::Unknown))
                                .collect(),
                        )
                    })
                    .collect();
                walk(1, &c.view, &s, t, f, &typed, sink);
                for a in &c.actions {
                    let mut inner = s.clone();
                    inner.push(
                        a.params
                            .iter()
                            .enumerate()
                            .map(|(j, p)| {
                                (
                                    p.name.clone(),
                                    Ref::Local(j as u32),
                                    p.ty.as_ref()
                                        .and_then(|ty| t.shapes.resolve(ty).ok())
                                        .unwrap_or(Ty::Unknown),
                                )
                            })
                            .collect(),
                    );
                    statements(&a.body, &typed, &inner, &t.shapes, sink);
                }
            }
            14 => crate::refinements::check(f, t, ex, &v.unwrap().refinements, sink),
            15 => check_asserts(f, t, sink),
            16 => check_assert_scenarios(f, t, ex, sink),
            17 => check_previews(f, t, sink),
            18 => crate::holes::collect_and_report(f, t, ex, &v.unwrap().holes, sink),
            _ => unreachable!(),
        }
    }
}
fn review(sink: &mut Sink, span: Span, p: [u32; 4], a: &str, b: &str, c: &str, d: &str) {
    emit(sink, span, text(k::ct_holes_review, &p, a, b, c, d))
}
fn assertion(
    mode: u32,
    left: &Expr,
    right: Option<&Expr>,
    span: Span,
    s: &Scope,
    t: &Types,
    sink: &mut Sink,
) {
    let read = |x: &Expr| infer(x, s, &t.shapes);
    let a = match read(left) {
        Ok(v) => v,
        Err(e) => return sink.push(e),
    };
    let b = match right.map(read).transpose() {
        Ok(v) => v,
        Err(e) => return sink.push(e),
    };
    review(
        sink,
        span,
        [
            mode,
            b.is_some() as u32,
            io::tag(&a),
            b.as_ref().is_some_and(|v| a.unify(v).is_some()) as u32,
        ],
        &a.to_string(),
        &b.map(|v| v.to_string()).unwrap_or_default(),
        "",
        "",
    );
}
fn check_asserts(f: &File, t: &Types, sink: &mut Sink) {
    let s = Scope::default();
    for x in f.asserts() {
        assertion(0, &x.lhs, x.rhs.as_ref(), x.span, &s, t, sink)
    }
}
fn missing(
    mode: u32,
    f: &File,
    c: &Component,
    key: &str,
    ty: Option<&Ty>,
    supplied: bool,
    span: Span,
    sink: &mut Sink,
) {
    review(
        sink,
        span,
        [
            mode,
            supplied as u32,
            ty.map(io::tag).unwrap_or(12),
            f.prop_default(&c.name, key).is_some() as u32,
        ],
        &c.name,
        key,
        "",
        "",
    );
}
fn argument(
    mode: u32,
    c: &Component,
    key: &str,
    want: &Ty,
    x: &Expr,
    sp: Span,
    s: &Scope,
    t: &Types,
    sink: &mut Sink,
) {
    match infer(x, s, &t.shapes) {
        Err(e) => sink.push(e),
        Ok(got) => {
            let ok = if mode == 7 {
                crate::checks::accepts_expr(want, x, &got, s, &t.shapes)
            } else {
                got.unify(want).is_some()
            };
            review(
                sink,
                sp,
                [mode, 0, io::tag(want), ok as u32],
                &c.name,
                key,
                &want.to_string(),
                &got.to_string(),
            )
        }
    }
}
fn check_assert_scenarios(f: &File, t: &Types, ex: &contract_syntax::Expanded, sink: &mut Sink) {
    use contract_syntax::ast::vnext::AssertStep;
    let top = Scope::default();
    for sc in f.assert_scenarios() {
        let Some(i) = lookup(
            f.components.iter().map(|v| v.name.as_str()),
            &sc.component,
            false,
        ) else {
            sink.push(TypeError {
                id: "type-unknown-component",
                message: f.unknown_component_message(&sc.component),
                span: sc.span,
            });
            continue;
        };
        let c = &f.components[i];
        let ct = &t.components[i];
        for a in &sc.args {
            if let Some(j) = lookup(c.props.iter().map(|p| p.name.as_str()), &a.name, false) {
                argument(6, c, &a.name, &ct.props[j], &a.value, a.span, &top, t, sink)
            } else {
                review(sink, a.span, [2, 0, 0, 0], &c.name, &a.name, "", "")
            }
        }
        for (j, p) in c.props.iter().enumerate() {
            let supplied =
                lookup(sc.args.iter().map(|a| a.name.as_str()), &p.name, false).is_some();
            missing(4, f, c, &p.name, ct.props.get(j), supplied, sc.span, sink)
        }
        let s = t.component_scope(if i == 0 { &ex.root } else { c }, ct);
        for step in &sc.steps {
            match step {
                AssertStep::Expect { lhs, rhs, span } => {
                    assertion(1, lhs, rhs.as_ref(), *span, &s, t, sink)
                }
                AssertStep::Do { action, args, span } => {
                    let Some(j) = lookup(c.actions.iter().map(|a| a.name.as_str()), action, false)
                    else {
                        review(sink, *span, [3, 0, 0, 0], &c.name, action, "", "");
                        continue;
                    };
                    let params = ct.actions.get(j).map(Vec::as_slice).unwrap_or_default();
                    let r = text(
                        k::ct_holes_action,
                        &[4, params.len() as u32, args.len() as u32, 0],
                        &c.name,
                        action,
                        "",
                        "",
                    );
                    if r.0 != 0 {
                        emit(sink, *span, r);
                        continue;
                    }
                    for (x, want) in args.iter().zip(params) {
                        argument(8, c, action, want, x, x.span(), &top, t, sink)
                    }
                }
            }
        }
    }
}
fn check_previews(f: &File, t: &Types, sink: &mut Sink) {
    let s = Scope::default();
    for p in f.previews() {
        for x in p
            .options
            .iter()
            .map(|a| &a.value)
            .chain(p.provides.iter().map(|b| &b.expr))
        {
            sink.keep(infer(x, &s, &t.shapes));
        }
        walk(2, &p.body, &s, t, f, &[], sink)
    }
}

type Typed<'a> = (&'a str, Vec<Ty>);
fn invocation(
    name: &str,
    args: &[Expr],
    span: Span,
    handler: Option<(&str, Option<&str>)>,
    props: &[Typed<'_>],
    s: &Scope,
    sh: &Shapes,
    sink: &mut Sink,
) {
    let Some(i) = lookup(props.iter().map(|p| p.0), name, true) else {
        return;
    };
    let want = &props[i].1;
    let (mode, attr, ok) = match handler {
        Some((key, ctrl)) => (
            1,
            key,
            crate::payload::handler_accepts(
                contract_syntax::typed_event(key, ctrl),
                args.len(),
                want,
            ),
        ),
        None => (3, "", false),
    };
    let r = text(
        k::ct_holes_action,
        &[mode, want.len() as u32, args.len() as u32, ok as u32],
        name,
        &Ty::Action(Some(want.clone())).to_string(),
        attr,
        "",
    );
    if r.0 != 0 {
        return emit(sink, span, r);
    }
    for (j, (x, ty)) in args.iter().zip(want).enumerate() {
        if let Ok(got) = infer(x, s, sh) {
            let p = [2, (j + 1) as u32, 0, ty.unify(&got).is_some() as u32];
            emit(
                sink,
                x.span(),
                text(
                    k::ct_holes_action,
                    &p,
                    name,
                    &ty.to_string(),
                    &got.to_string(),
                    "",
                ),
            )
        }
    }
}
fn use_props(
    mode: u32,
    name: &str,
    args: &[contract_syntax::Attr],
    span: Span,
    s: &Scope,
    t: &Types,
    f: &File,
    sink: &mut Sink,
) {
    let Some(i) = lookup(f.components.iter().map(|c| c.name.as_str()), name, false) else {
        if mode == 2 {
            sink.push(TypeError {
                id: "type-preview-unknown-component",
                message: f.unknown_component_message(name),
                span,
            })
        }
        return;
    };
    let c = &f.components[i];
    for (j, p) in c.props.iter().enumerate() {
        let arg = lookup(args.iter().map(|a| a.name.as_str()), &p.name, false).map(|i| &args[i]);
        if mode == 2 {
            let ty = &t.components[i].props[j];
            if let Some(a) = arg {
                if !matches!(ty, Ty::Action(_)) {
                    argument(7, c, &p.name, ty, &a.value, a.span, s, t, sink)
                }
            } else {
                missing(5, f, c, &p.name, Some(ty), false, span, sink)
            }
        } else if let (Some(TypeExpr::Action(Some(params), _)), Some(a)) = (&p.ty, arg) {
            let Ok(Ty::Action(Some(v))) = t.shapes.resolve_action_ty(params) else {
                continue;
            };
            let Ok(ty) = infer(&a.value, s, &t.shapes) else {
                continue;
            };
            let mut facts = vec![0, v.len() as u32, u32::MAX, io::tag(&ty)];
            if let Ty::Action(Some(got)) = &ty {
                facts[2] = got.len() as u32;
                facts.extend(v.iter().zip(got).map(|(l, r)| l.unify(r).is_some() as u32))
            }
            emit(
                sink,
                a.span,
                text(
                    k::ct_holes_action,
                    &facts,
                    &p.name,
                    &Ty::Action(Some(v)).to_string(),
                    &ty.to_string(),
                    "",
                ),
            )
        }
    }
}
fn walk(
    mode: u32,
    nodes: &[Node],
    s: &Scope,
    t: &Types,
    f: &File,
    props: &[Typed<'_>],
    sink: &mut Sink,
) {
    let sh = &t.shapes;
    for node in nodes {
        let tag = match node {
            Node::Use { .. } => 0,
            Node::Element { .. } => 1,
            Node::When { .. } => 2,
            Node::Each { .. } => 3,
            Node::Match { .. } => 4,
            Node::MatchArms { .. } => 5,
            Node::Let { .. } => 6,
            Node::WithStyle { .. } => 7,
            Node::Section { .. } => 8,
            _ => 9,
        };
        let flags = ask(k::ct_holes_plan, &[4, mode, tag], &[], "", "", &[]).0;
        let visit =
            |body: &[Node], s: &Scope, sink: &mut Sink| walk(mode, body, s, t, f, props, sink);
        let check = |x: &Expr, sink: &mut Sink| {
            sink.keep(infer(x, s, sh));
        };
        match node {
            Node::Use {
                name,
                args,
                children,
                span,
            } => {
                visit(children, s, sink);
                if flags & 1 != 0 {
                    use_props(mode, name, args, *span, s, t, f, sink)
                }
            }
            Node::Element {
                tag,
                positional,
                attrs,
                children,
                ..
            } => {
                if flags & 2 != 0 {
                    for x in positional {
                        check(x, sink)
                    }
                    for a in attrs {
                        check(&a.value, sink)
                    }
                }
                if flags & 4 != 0 {
                    let ctrl = contract_syntax::payload_control(tag, attrs);
                    for a in attrs {
                        if !crate::payload::is_handler(&a.name, &a.value) {
                            continue;
                        }
                        let (name, args, span): (&str, &[Expr], Span) = match &a.value {
                            Expr::Ident(n, sp) => (n, &[], *sp),
                            Expr::Call(n, args, sp) => (n, args, *sp),
                            _ => continue,
                        };
                        invocation(name, args, span, Some((&a.name, ctrl)), props, s, sh, sink)
                    }
                }
                visit(children, s, sink)
            }
            Node::When {
                cond,
                then,
                otherwise,
                ..
            } => {
                if flags & 2 != 0 {
                    check(cond, sink)
                }
                visit(then, s, sink);
                visit(otherwise, s, sink)
            }
            Node::Each {
                var,
                index,
                list,
                body,
                ..
            } => {
                let mut sc = s.clone();
                if flags & 2 != 0 {
                    check(list, sink)
                }
                if flags & 8 != 0 {
                    let v = match infer(list, s, sh) {
                        Ok(Ty::List(v) | Ty::BoundedList(v, _)) => *v,
                        _ => Ty::Unknown,
                    };
                    let mut rows = vec![(var.clone(), Ref::Local(0), v)];
                    if let Some(n) = index {
                        rows.push((n.clone(), Ref::Local(1), Ty::Number))
                    }
                    sc.push(rows);
                }
                visit(body, &sc, sink)
            }
            Node::Match {
                subject,
                some,
                none,
                ..
            } => {
                let mut sc = s.clone();
                if flags & 2 != 0 {
                    check(subject, sink)
                }
                if flags & 8 != 0 {
                    let v = match infer(subject, s, sh) {
                        Ok(Ty::Option(v)) => *v,
                        _ => Ty::Unknown,
                    };
                    sc.push(vec![(some.0.clone(), Ref::Local(0), v)]);
                }
                visit(&some.1, &sc, sink);
                visit(none, s, sink)
            }
            Node::MatchArms {
                subject,
                outcome,
                arms,
                ..
            } => {
                use crate::match_arms::{arm_bindings_lenient, classify, MatchKind};
                if flags & 2 != 0 {
                    check(subject, sink)
                }
                let kind = (flags & 8 != 0).then(|| {
                    classify(subject, outcome.as_deref(), s, sh).unwrap_or(MatchKind::Unknown)
                });
                for arm in arms {
                    let mut sc = s.clone();
                    if let Some(kind) = &kind {
                        let binds = arm_bindings_lenient(kind, &arm.pattern, sh);
                        if !binds.is_empty() {
                            sc.push(
                                binds
                                    .into_iter()
                                    .enumerate()
                                    .map(|(i, (n, t))| (n, Ref::Local(i as u32), t))
                                    .collect(),
                            )
                        }
                    }
                    visit(&arm.body, &sc, sink)
                }
            }
            Node::Let {
                name, value, body, ..
            } => {
                let mut sc = s.clone();
                let result = infer(value, s, sh);
                let ty = if flags & 2 != 0 {
                    sink.keep(result)
                } else {
                    result.unwrap_or(Ty::Unknown)
                };
                sc.push(vec![(name.clone(), Ref::Local(0), ty)]);
                visit(body, &sc, sink)
            }
            Node::WithStyle { attrs, body, .. } | Node::Section { attrs, body, .. } => {
                if flags & 2 != 0 {
                    for a in attrs {
                        check(&a.value, sink)
                    }
                    if let Node::Section { when: Some(x), .. } = node {
                        check(x, sink)
                    }
                }
                visit(body, s, sink)
            }
            _ => {}
        }
    }
}
fn statements(body: &[Stmt], props: &[Typed<'_>], s: &Scope, sh: &Shapes, sink: &mut Sink) {
    for stmt in body {
        let visit = |b: &[Stmt], sink: &mut Sink| statements(b, props, s, sh, sink);
        match stmt {
            Stmt::Command { name, args, span } => {
                invocation(name, args, *span, None, props, s, sh, sink)
            }
            Stmt::If {
                then, otherwise, ..
            } => {
                visit(then, sink);
                visit(otherwise, sink)
            }
            Stmt::Match { some, none, .. } => {
                visit(&some.1, sink);
                visit(none, sink)
            }
            Stmt::MatchArms { arms, .. } => {
                for a in arms {
                    visit(&a.body, sink)
                }
            }
            Stmt::Call { body, .. } => visit(body, sink),
            _ => {}
        }
    }
}
