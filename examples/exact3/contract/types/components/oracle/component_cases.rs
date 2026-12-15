use super::*;
use crate::{component, ComponentTypes, Ref, Scope, Sink, Types};
use contract_syntax::{Action, Attr, Binding, Component, Node, Owner, Param, Stmt, TypeExpr};
#[cfg(record_vectors)]
fn words(v: &[usize]) -> Vec<u8> {
    v.iter().flat_map(|&x| (x as u32).to_le_bytes()).collect()
}
#[cfg(record_vectors)]
pub fn decide(op: &str, p: &[u32], result: u32) {
    record(op, p, "", "", "", "", result, &[])
}
#[cfg(record_vectors)]
pub fn schedule(c: &Component, owners: Option<&[Owner]>, sh: &Shapes, plan: &[usize]) {
    let p = input::pipeline(c, owners, sh);
    record("pipeline", &p, "", "", "", "", 0, &words(plan))
}
#[cfg(record_vectors)]
pub fn duplicates(c: &Component, pairs: &[usize]) {
    let (x, _) = input::declarations(c);
    record("duplicates", &x.p, &x.a, "", "", "", 0, &words(pairs))
}
fn root() -> Component {
    contract_syntax::parse("component App\n  view\n    text \"x\"\n")
        .unwrap()
        .components
        .remove(0)
}
fn literal() -> Expr {
    Expr::Bool(true, site(8))
}
fn ident(key: &str) -> Expr {
    Expr::Ident(key.into(), site(12))
}
fn number() -> Expr {
    Expr::Number(4., site(13))
}
fn bind(name: &str, e: Expr, i: u32) -> Binding {
    Binding {
        name: name.into(),
        expr: e,
        span: site(i),
    }
}
fn param(key: &str, ty: &str) -> Param {
    Param {
        name: key.into(),
        ty: (!ty.is_empty()).then(|| TypeExpr::Named(ty.into(), site(2))),
        span: site(4),
    }
}
fn action(name: &str, params: Vec<Param>) -> Action {
    Action {
        name: name.into(),
        params,
        requires: vec![],
        body: vec![],
        span: site(5),
    }
}
fn attr(key: &str, value: Expr) -> Attr {
    Attr {
        name: key.into(),
        value,
        span: site(16),
        written: true,
    }
}
fn element(tag: &str, attrs: Vec<Attr>) -> Node {
    Node::Element {
        tag: tag.into(),
        attrs,
        children: vec![],
        span: site(1),
        positional: vec![],
        instance: 0,
    }
}
fn run_component(
    c: &Component,
    t: &Types,
    owners: Option<&[Owner]>,
    inferred: &[Vec<Ty>],
) -> (ComponentTypes, Sink) {
    let mut sink = Sink::default();
    let out = component::check_component_with(c, t, owners, inferred, &mut sink);
    #[cfg(not(record_vectors))]
    println!("out {out:?} {:?}", sink.errors);
    (out, sink)
}
fn stages() {
    let t = Types::default();
    let mut c = root();
    run_component(&c, &t, None, &[]);
    c.props = vec![param("p", "bool"), param("opt", "")];
    c.injects = vec![param("inject", "string"), param("q", "")];
    c.states = vec![bind("left", literal(), 3), bind("right", ident("left"), 4)];
    c.derives = vec![bind("y", ident("right"), 5)];
    c.actions = vec![
        action("apply", vec![param("b", "bool")]),
        action("save", vec![param("number", "")]),
    ];
    c.provides = vec![bind("yes", literal(), 9), bind("n", number(), 10)];
    for i in 0..4 {
        let owners = [
            Owner::Root,
            if i == 2 { Owner::Instance } else { Owner::Root },
        ];
        let inferred = vec![vec![], vec![Ty::Number]];
        let (_, sink) = run_component(
            &c,
            &t,
            if i == 0 { None } else { Some(&owners) },
            if i == 1 { &inferred } else { &[] },
        );
        #[cfg(record_vectors)]
        if i == 0 {
            for (id, kind, name) in [
                ("type-prop-untyped", 1, "opt"),
                ("type-inject-untyped", 2, "q"),
            ] {
                let e = sink.errors.iter().find(|e| e.id == id).unwrap();
                record(
                    "declare",
                    &[kind, 0],
                    name,
                    "",
                    "",
                    "",
                    kind + 1,
                    e.message.as_bytes(),
                );
                record("declare", &[kind, 1], name, "", "", "", 0, &[]);
            }
            if let Some(e) = sink
                .errors
                .iter()
                .find(|e| e.message.contains("parameter `number`"))
            {
                record(
                    "captures",
                    &[3],
                    "number",
                    "",
                    "",
                    "",
                    1,
                    e.message.as_bytes(),
                )
            }
        }
    }
    c.injects[0].name = "p".into();
    c.injects[0].span = site(9);
    c.states[1].name = "p".into();
    c.actions[1].name = "p".into();
    let (_, sink) = run_component(&c, &t, None, &[]);
    #[cfg(record_vectors)]
    for (i, e) in sink
        .errors
        .iter()
        .filter(|e| e.id == "type-duplicate-name")
        .enumerate()
    {
        let earlier = [4, 9, 4][i];
        record(
            "declare",
            &[0, earlier],
            "p",
            &c.name,
            "",
            "",
            1,
            e.message.as_bytes(),
        )
    }
    let mut c = root();
    c.states = vec![
        bind("pending", Expr::None(site(2)), 2),
        bind("other", ident("pending"), 3),
    ];
    let (_, sink) = run_component(&c, &t, None, &[]);
    #[cfg(record_vectors)]
    for e in sink
        .errors
        .iter()
        .filter(|e| e.message.contains("nothing writes"))
    {
        let name = &c.states.iter().find(|s| s.span == e.span).unwrap().name;
        record(
            "signature",
            &[3, 0, 0, 7],
            name,
            "",
            "",
            "",
            7,
            e.message.as_bytes(),
        )
    }
    let mut write = action("write", vec![]);
    write.body.push(Stmt::Assign {
        target: "pending".into(),
        expr: Expr::Some(Box::new(literal()), site(7)),
        span: site(7),
    });
    c.actions.push(write);
    run_component(&c, &t, None, &[]);
}
pub fn run() {
    #[cfg(record_vectors)]
    refresh();
    stages();
    handlers();
    expansion();
    captures();
    revisit();
    hides();
    sources()
}
#[cfg(record_vectors)]
pub fn control(tag: &str, attrs: &[Attr], bound: bool) {
    let x = input::controls(attrs);
    let code = if bound {
        attrs.iter().position(|a| a.name == "type").unwrap() as u32 + 1
    } else {
        0
    };
    record("control", &x.p, tag, &x.a, "", "", code, &[])
}
#[cfg(record_vectors)]
pub fn dispatch(
    tag: &str,
    a: &Attr,
    names: &crate::actions::Names<'_>,
    ct: &ComponentTypes,
    code: u32,
    msg: &str,
) {
    let (form, key, args) = match &a.value {
        Expr::Ident(name, ..) => (1, name.as_str(), 0),
        Expr::Call(name, args, ..) => (2, name.as_str(), args.len()),
        _ => (0, "", 0),
    };
    let i = names.actions.get(key);
    let p = [
        1,
        form,
        i.is_some() as u32,
        args as u32,
        i.map_or(0, |&i| ct.actions[i].len() as u32),
    ];
    record("control", &p, tag, &a.name, "", "", code, msg.as_bytes())
}
#[cfg(record_vectors)]
pub fn payload(
    a: &Attr,
    name: &str,
    tag: &str,
    attrs: &[Attr],
    ts: &[Ty],
    args: usize,
    bound: bool,
    prior: bool,
    code: u32,
    msg: &str,
    bytes: &[u8],
) {
    let pc = contract_syntax::payload_control(tag, attrs);
    let event = contract_syntax::typed_event(&a.name, pc);
    let p = input::payload(ts, args, pc, bound, crate::event_record(event), prior);
    record(
        "payload",
        &p,
        &a.name,
        name,
        event,
        contract_syntax::input_control(tag, attrs).unwrap_or(""),
        code,
        if code == 1 { msg.as_bytes() } else { bytes },
    )
}
fn handler(tag: &str, attrs: Vec<Attr>, types: Vec<Ty>, annotate: bool) {
    let mut c = root();
    let params = types
        .iter()
        .enumerate()
        .map(|(i, _)| param(&format!("p{i}"), if annotate { "bool" } else { "" }))
        .collect();
    c.actions.push(action("go", params));
    c.view = vec![element(tag, attrs.clone())];
    #[cfg(record_vectors)]
    {
        let mut ct = ComponentTypes {
            actions: vec![types],
            ..Default::default()
        };
        let mut errors = vec![];
        let sc = Types::default().component_scope(&c, &ct);
        let _ = component::refine_element_handlers(
            tag,
            &attrs,
            &sc,
            &c,
            &crate::actions::Names::new(&c),
            &mut ct,
            &Shapes::default(),
            &mut errors,
        );
        for (i, _) in errors {
            let mut p = vec![4];
            p.extend(ct.actions[i].iter().map(|t| t.is_complete() as u32));
            decide(
                "signature",
                &p,
                if ct.actions[i].iter().all(Ty::is_complete) {
                    0
                } else {
                    8
                },
            );
        }
    }
    #[cfg(not(record_vectors))]
    run_component(&c, &Types::default(), None, &[types]);
}
fn handlers() {
    for types in [vec![Ty::Unknown], vec![Ty::Number], vec![Ty::Bool]] {
        handler(
            "button",
            vec![attr(
                "press",
                Expr::Call("go".into(), vec![literal()], site(12)),
            )],
            types,
            false,
        );
    }
    for name in crate::payload::HANDLERS
        .into_iter()
        .chain(["test", "press ", "", "雪"])
    {
        let known = component::handler_attr(name);
        #[cfg(record_vectors)]
        record("hides", &[0], name, "", "", "", known as u32, &[]);
        #[cfg(not(record_vectors))]
        println!("attr {known}");
        handler(
            "view",
            vec![attr(name, ident("go"))],
            vec![Ty::Unknown],
            false,
        );
    }
    for event in [
        "change",
        "input",
        "select",
        "navigate",
        "scroll",
        "transformrelease",
        "transformgeometry",
        "reorderdrop",
        "press",
        "hover",
    ] {
        for n in [0, 2, 4, 6, 7] {
            handler(
                "input",
                vec![attr(event, ident("go"))],
                vec![Ty::Unknown; n],
                false,
            )
        }
    }
    for name in ["checkbox", "file", "range", "text", "radio", "date"] {
        for ty in [
            Ty::Bool,
            Ty::String,
            Ty::Number,
            Ty::Unknown,
            Ty::BoundedList(Box::new(Ty::Record("Picked".into())), 3),
        ] {
            handler(
                "input",
                vec![
                    attr("type", Expr::Str(name.into(), site(5))),
                    attr("change", ident("go")),
                ],
                vec![ty],
                true,
            )
        }
    }
    for t in [Ty::Unknown, Ty::String, Ty::Bool] {
        handler(
            "input",
            vec![attr("type", ident("x")), attr("input", ident("go"))],
            vec![t.clone()],
            false,
        );
        handler(
            "input",
            vec![
                attr("type", Expr::Str("text".into(), site(6))),
                attr("type", ident("x")),
                attr("change", ident("go")),
            ],
            vec![t],
            false,
        )
    }
    for tag in ["select", "frame", "input", "div", "video"] {
        handler(
            tag,
            vec![attr("select", ident("go"))],
            vec![Ty::Unknown],
            false,
        );
        handler(
            tag,
            vec![attr("navigate", ident("go"))],
            vec![Ty::Unknown],
            false,
        )
    }
    for ty in [
        Ty::Unknown,
        Ty::Record("PointerEvent".into()),
        Ty::Record("Other".into()),
        Ty::Number,
    ] {
        handler("button", vec![attr("press", ident("go"))], vec![ty], false)
    }
    for n in 0..4 {
        handler(
            "button",
            vec![attr(
                "press",
                Expr::Call("go".into(), vec![literal(); n], site(3)),
            )],
            vec![Ty::Unknown; 2],
            false,
        )
    }
    handler(
        "view",
        vec![attr("scroll", ident("go")), attr("scroll", ident("go"))],
        vec![Ty::String],
        false,
    );
    handler(
        "view",
        vec![attr("change", ident("else")), attr("input", number())],
        vec![],
        false,
    );
    handler(
        "view",
        vec![attr(
            "change",
            Expr::Call("go".into(), vec![literal()], site(4)),
        )],
        vec![Ty::Enum(vec!["green".into()]), Ty::Bool],
        false,
    )
}

fn expansion() {
    let mut file = contract_syntax::parse("component App\n  view\n    text \"x\"\n").unwrap();
    let mut expanded = contract_syntax::expand(&file).unwrap();
    let mut child = root();
    child.name = "Other".into();
    child.actions = vec![
        action("go", vec![param("n", "")]),
        action("up", vec![param("v", "number")]),
    ];
    file.components.push(child.clone());
    file.components.push(child);
    let mut types = Types::default();
    for i in 0..3 {
        types.components.push(ComponentTypes {
            actions: vec![
                vec![if i == 2 { Ty::Bool } else { Ty::String }],
                vec![Ty::Number],
            ],
            ..Default::default()
        })
    }
    expanded.instances.push(contract_syntax::Instance {
        component: "Other".into(),
        parent: Some(0),
        span: Some(site(3)),
    });
    expanded.root.actions = vec![
        action("go#1", vec![]),
        action("up#1", vec![]),
        action("bad", vec![]),
        action("go", vec![]),
    ];
    expanded.action_instances = vec![1, 1, 1, 0];
    for typed in [false, true] {
        if typed {
            for c in &mut file.components[1..] {
                c.actions[0].params[0] = param("n", "string")
            }
        }
        let result = component::Expansion::checked(&expanded, &file, &types);
        #[cfg(record_vectors)]
        {
            let mut p = vec![0];
            for c in &file.components[1..] {
                for a in &c.actions {
                    p.extend(a.params.iter().map(|p| p.ty.is_some() as u32))
                }
            }
            decide("expanded", &p, (!result.component_params.is_empty()) as u32);
            let (x, loans) = input::expansion(&file, &types);
            for ((inst, name), row) in expanded.component_actions().zip(result.component_params) {
                let id = row.map_or(0, |r| {
                    loans.iter().position(|s| std::ptr::eq(*s, r)).unwrap() as u32 + 1
                });
                record(
                    "expanded",
                    &x.p,
                    &x.a,
                    &inst.component,
                    contract_syntax::inline::calls::shown(name),
                    "",
                    id,
                    &[],
                )
            }
        }
        #[cfg(not(record_vectors))]
        println!("expanded {:?}", result.component_params)
    }
}
fn captures() {
    let cap = "@capture:Child";
    let mut c = root();
    let mut a = action("go#1", vec![param(cap, ""), param("arg", "")]);
    let pass = |name: &str, at: Option<Span>, value: Expr, body: Vec<Stmt>| Stmt::Call {
        action: name.into(),
        args: vec![value],
        body,
        authored: 0,
        curried: 1,
        binding: at,
        span: site(5),
    };
    let transfer = pass("apply#2", Some(site(16)), ident(cap), vec![]);
    a.body = vec![pass(
        "outer",
        None,
        ident(cap),
        vec![pass("wrong", Some(site(5)), number(), vec![]), transfer],
    )];
    c.actions = vec![
        a.clone(),
        action("also", vec![param(cap, ""), param("@capture:Else", "")]),
        action("again", vec![param(cap, "")]),
    ];
    #[cfg(record_vectors)]
    {
        let (x, rows) = input::handoff(&c);
        for target in [cap, "@capture:Else"] {
            let found = component::handed_on(&a.body, target);
            let id = found.map_or(0, |(name, span)| {
                rows.iter()
                    .position(|&(_, key, at)| key == name && at == Some(span))
                    .unwrap() as u32
                    + 1
            });
            record("captures", &x.p, &x.a, target, "", "", id, &[]);
            let e = component::untyped_capture(&c, target, site(4));
            if id == 0 {
                record("captures", &[4], "", "", "", "", 1, e.message.as_bytes())
            } else {
                record(
                    "captures",
                    &[5],
                    "go",
                    "apply",
                    "",
                    "",
                    1,
                    e.message.as_bytes(),
                )
            }
        }
    }
    for mode in 0..5 {
        let mut ct = ComponentTypes {
            actions: vec![
                vec![Ty::Unknown, Ty::Unknown],
                vec![Ty::Unknown, Ty::Unknown],
                vec![Ty::Unknown],
            ],
            ..Default::default()
        };
        if mode > 0 {
            ct.actions[2][0] = Ty::String
        }
        if mode == 2 {
            ct.actions[1][0] = Ty::Number
        }
        if mode == 3 {
            ct.actions[0][0] = Ty::Bool
        }
        if mode == 4 {
            ct.actions[0][0] = Ty::Option(Box::new(Ty::Unknown))
        }
        #[cfg(record_vectors)]
        component::share_captures(&c, &mut ct);
        #[cfg(not(record_vectors))]
        {
            let mut plain = c.clone();
            plain.actions[0].body.clear();
            run_component(&plain, &Types::default(), None, &ct.actions);
        }
    }
    c.actions.truncate(1);
    run_component(&c, &Types::default(), None, &[]);
}
fn revisit() {
    let mut c = root();
    c.states = vec![
        bind("a", literal(), 1),
        bind("b", number(), 2),
        bind("next", ident("b"), 3),
    ];
    #[cfg(record_vectors)]
    for owner in [Owner::Instance, Owner::Root] {
        for required in [Ty::String, Ty::Number, Ty::Unknown] {
            let mut ct = ComponentTypes {
                slots: vec![Ty::Bool, required, Ty::Number],
                ..Default::default()
            };
            let owners = [Owner::Root, owner, Owner::Root];
            component::revisit_initializers(
                &c,
                &mut ct,
                &Types::default(),
                Some(&owners),
                &mut Sink::default(),
            )
        }
    }
}
fn hides() {
    for name in ["pick", "z", "A", "get#1", "éclair", "☃", "$b", ""] {
        let mut t = Types::default();
        t.shapes.fns.insert(name.into(), (vec![], Ty::Bool));
        let mut c = root();
        let p = Param {
            name: name.into(),
            ty: Some(TypeExpr::Action(None, site(5))),
            span: site(5),
        };
        let invoke = Expr::Call(name.into(), vec![], site(18));
        c.props = vec![p.clone()];
        for att in ["press", "other"] {
            c.view = vec![element("button", vec![attr(att, invoke.clone())])];
            #[cfg(record_vectors)]
            {
                let result = component::hides_fn(&c, &p, &Ty::Action(None), "prop", &t.shapes);
                record(
                    "hides",
                    &[2, 1],
                    name,
                    name,
                    att,
                    "",
                    result.is_none() as u32,
                    &[],
                );
                if let Some(e) = result {
                    record(
                        "hides",
                        &[3, 18],
                        name,
                        &c.name,
                        "prop",
                        "",
                        2,
                        e.message.as_bytes(),
                    )
                }
            }
            #[cfg(not(record_vectors))]
            run_component(&c, &t, None, &[]);
        }
        #[cfg(record_vectors)]
        {
            for ty in [Ty::Action(None), Ty::String] {
                for sh in [&t.shapes, &Shapes::default()] {
                    let result = component::hides_fn(&c, &p, &ty, "inject", sh);
                    decide(
                        "hides",
                        &[1, input::tag(&ty), sh.fns.contains_key(name) as u32],
                        result.is_some() as u32,
                    );
                    if let Some(e) = result {
                        record(
                            "hides",
                            &[3, 18],
                            name,
                            &c.name,
                            "inject",
                            "",
                            2,
                            e.message.as_bytes(),
                        )
                    }
                }
            }
        }
    }
}
fn sources() {
    use contract_syntax::{MutationDecl, Placeholder, ResourceDecl};
    let mut t = Types::default();
    t.shapes.declared.insert("Row".into());
    let ty = || TypeExpr::Named("bool".into(), site(8));
    let mut c = root();
    c.states = vec![bind("ready", literal(), 6)];
    c.resources.push(ResourceDecl {
        name: "r".into(),
        source: "api".into(),
        args: vec![literal(), Expr::None(site(4)), ident("bad")],
        identity: None,
        shape: ty(),
        placeholder: None,
        each: None,
        pages: None,
        transient: false,
        keep: false,
        gate: None,
        span: site(3),
    });
    c.mutations.push(MutationDecl {
        name: "m".into(),
        shape: ty(),
        mode: Default::default(),
        refreshes: vec![],
        then: None,
        span: site(7),
    });
    for (name, value) in [
        ("empty", literal()),
        ("Row", number()),
        ("saved", ident("ready")),
        ("cached", literal()),
    ] {
        c.resources[0].placeholder = Some(Placeholder {
            source: name.into(),
            args: vec![value],
            span: site(9),
        });
        let (ct, sink) = run_component(&c, &t, None, &[]);
        #[cfg(record_vectors)]
        {
            let (code, msg) = if let Some(e) = sink
                .errors
                .iter()
                .find(|e| e.id == "type-placeholder-shape")
            {
                (4, e.message.as_str())
            } else if let Some(e) = sink
                .errors
                .iter()
                .find(|e| e.id == "type-placeholder-reads")
            {
                (5, e.message.as_str())
            } else if ct.sources.contains_key(name) {
                (6, "")
            } else {
                assert_eq!(name, "empty");
                (3, "")
            };
            record(
                "signature",
                &[
                    2,
                    t.shapes.declared.contains(name) as u32,
                    (name == "saved") as u32,
                ],
                "r",
                name,
                if name == "saved" { "ready" } else { "" },
                "",
                code,
                msg.as_bytes(),
            );
            let answer = &ct.sources["api"].0;
            for (i, after) in answer.iter().enumerate() {
                let arg = &c.resources[0].args[i];
                let prior = crate::source_argument(arg, "api", &Scope::default(), &t.shapes)
                    .unwrap_or(Ty::Unknown);
                decide(
                    "signature",
                    &[0, input::tag(&prior)],
                    (*after != Ty::Unknown) as u32,
                );
                if prior != Ty::Unknown {
                    let err = sink
                        .errors
                        .iter()
                        .find(|e| e.id == "type-cannot-infer" && e.span == arg.span());
                    record(
                        "signature",
                        &[1, input::tag(after), after.is_complete() as u32],
                        "api",
                        &after.to_string(),
                        "",
                        "",
                        if err.is_some() { 2 } else { 0 },
                        err.map_or(&[][..], |e| e.message.as_bytes()),
                    )
                }
            }
        }
    }
    t.shapes.routes = Some(Default::default());
    c.resources.clear();
    c.mutations.clear();
    run_component(&c, &t, Some(&[Owner::Root]), &[]);
}

#[cfg(record_vectors)]
fn refresh() {
    let mut c = root();
    c.states = vec![bind("x", number(), 3), bind("y", number(), 4)];
    c.props = vec![param("enabled", "bool")];
    c.injects = vec![param("user", "string")];
    let mut ct = ComponentTypes {
        props: vec![Ty::Bool, Ty::String],
        slots: vec![Ty::Unknown, Ty::Unknown],
        ..Default::default()
    };
    let mut sc = Types::default().component_scope(&c, &ct);
    ct.slots[1] = Ty::Number;
    sc.retype_written(&c, &ct, &[1, 0]);
    assert_eq!(sc.lookup("y").unwrap().1, &Ty::Number);
    sc.retype_written(&c, &ct, &[0, 1]);
}
