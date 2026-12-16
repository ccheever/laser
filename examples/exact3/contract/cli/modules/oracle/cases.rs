use super::store::NONE;
use super::{CompileError, Doc, emit, module_events, modules};
use contract_syntax::{
    scope::{Kind, Scope},
    *,
};

impl Doc {
    fn diagnostic(&mut self, e: &CompileError) -> u32 {
        assert!(e.file.is_none() && e.related.is_empty());
        let v = [
            self.text(e.pass),
            self.text(&e.id),
            self.text(&e.message),
            self.span(e.span),
            NONE,
            self.list(&[]),
        ];
        self.row(54, 0, &v)
    }
    // A structural comparison. Never depend on the allocator's choice
    // of row IDs or on unreachable scratch nodes.
    fn serialize(&self, id: u32, out: &mut Vec<u8>) {
        let r = &self.rows[4 * id as usize..][..4];
        let (k, t, p, n) = (r[0], r[1], r[2] as usize, r[3] as usize);
        out.push(1);
        for x in [k, t, r[3]] {
            out.extend(x.to_le_bytes());
        }
        if (k, t) == (0, 0) {
            out.extend(&self.bytes[p..p + n]);
            return;
        }
        if (k, t) == (0, 2) {
            for &x in &self.edges[p..p + n] {
                self.serialize(x, out);
            }
            return;
        }
        for (i, &x) in self.cells[p..p + n].iter().enumerate() {
            let scalar = k == 2
                || (k == 139 && i == 4)
                || (k == 38 && (t == 1 || t == 5) && i == 1)
                || (k == 54 && i == 5 && x == 0)
                || (k == 55 && i == 3)
                || (k == 58 && i == 0 && matches!(t, 0 | 3 | 12))
                || (k == 0 && t == 4);
            if scalar || x == NONE as u64 {
                out.push(0);
                out.extend(x.to_le_bytes());
            } else {
                self.serialize(x as u32, out);
            }
        }
    }
}
pub fn case(file: &File, scopes: &[Scope], bind: bool) {
    let mut d = Doc::default();
    let root = d.input(file, scopes);
    let mut changed = file.clone();
    let mut errors = vec![];
    if bind {
        module_events::bind(&mut changed, scopes, &mut errors)
    } else {
        errors = modules::desugar(&mut changed, scopes)
            .err()
            .unwrap_or_default()
    }
    let mut result = Doc::default();
    let x = result.file(&changed);
    let y = result.map(&errors, Doc::diagnostic);
    let mut out = vec![];
    result.serialize(x, &mut out);
    result.serialize(y, &mut out);
    emit(if bind { "bind" } else { "expand" }, &d, root, 0, &out);
    #[cfg(check_adapter)]
    {
        let (actual, id, status) = d.run(u32::from(bind), root);
        assert_eq!(status, u32::from(!errors.is_empty()));
        if status == 1 {
            assert_eq!(actual.errors(id), errors);
        } else {
            assert_eq!(id, actual.get(root, 0));
        }
        let mut after = file.clone();
        actual.write_file(actual.get(root, 0), &mut after);
        assert_eq!(after, changed);
        for m in &file.modules {
            let mut query = Doc::default();
            let module = query.module(m);
            let (shapes, list, status) = query.run(4, module);
            assert_eq!(status, 0);
            let rows = shapes
                .items(list)
                .iter()
                .map(|&x| shapes.shape_at(x))
                .collect::<Vec<_>>();
            assert_eq!(rows, modules::records(m));
        }
    }
}
const S: Span = Span::at(3, 4, 8, 0);
fn field(name: &str, ty: TypeExpr) -> Field {
    Field {
        name: name.into(),
        ty,
        span: S,
    }
}
fn named(n: &str) -> TypeExpr {
    TypeExpr::Named(n.into(), S)
}
fn string(x: &str) -> Expr {
    Expr::Str(x.into(), S)
}
fn ident(x: &str) -> Expr {
    Expr::Ident(x.into(), S)
}
fn kw(n: &str, e: Expr) -> Expr {
    Expr::NamedArg(n.into(), Box::new(e), S)
}
fn call(n: &str, args: Vec<Expr>) -> Expr {
    Expr::Call(n.into(), args, S)
}
fn list(xs: Vec<Expr>) -> Expr {
    Expr::List(xs, S)
}
fn module(name: &str) -> ModuleDecl {
    ModuleDecl {
        name: name.into(),
        declared: name.into(),
        package: format!("@pkg/{name}"),
        extension: name.into(),
        kind: ModuleKind::Send,
        options: vec![],
        words: vec![],
        answers: None,
        args: vec![],
        raised: String::new(),
        hold: 0,
        budget: 0,
        handler: None,
        live: false,
        request: String::new(),
        sync: None,
        data_only: false,
        imported: false,
        view_only: false,
        substitute: "{}".into(),
        span: S,
    }
}
fn app() -> File {
    parse("type Props = {\n  rows: number[2][8],\n}\ncomponent App\n  mutation m as shape Props\n  action opened\n    let x = 1\n  view\n    column\n      text \"hello\"\n").unwrap()
}
fn send(m: &ModuleDecl, args: Vec<Expr>) -> Stmt {
    let source = m.name.clone();
    if m.answers.is_some() {
        Stmt::Send {
            target: "m".into(),
            source,
            args,
            span: S,
        }
    } else {
        Stmt::Command {
            name: source,
            args,
            span: S,
        }
    }
}
fn trial(m: &ModuleDecl, calls: Vec<Vec<Expr>>) {
    let mut f = app();
    f.modules = vec![m.clone()];
    f.components[0].actions[0].body = calls.into_iter().map(|args| send(m, args)).collect();
    case(&f, &[], false)
}
pub fn dotted(src: &str) {
    let mut f = parse(src).unwrap();
    let mut m = module("getCurrentPosition");
    m.answers = Some(named("GeolocationPosition"));
    m.options.push(field(
        "maximumAge",
        TypeExpr::Option(Box::new(named("number")), S),
    ));
    m.words.push(PlatformWords {
        platform: "apple".into(),
        package: "@geo/apple".into(),
        words: vec![field("desiredAccuracy", named("string"))],
    });
    f.modules.push(m);
    case(&f, &[], false);
}
fn events() {
    let mut scopes = [Scope::default()];
    scopes[0]
        .names
        .insert((Kind::Call, "heard".into()), "tap".into());
    let mut m = module("tap");
    m.kind = ModuleKind::Event;
    m.args = vec![named("number"), named("string")];
    let attr = |e| Attr {
        name: "heard".into(),
        value: e,
        span: S,
        written: true,
    };
    // The source ID decides which of two identically spelled attributes binds.
    for source_id in [0, 1] {
        let mut f = app();
        f.modules = vec![m.clone()];
        let Node::Element { attrs, .. } = &mut f.components[0].view[0] else {
            panic!()
        };
        let mut a = attr(ident("opened"));
        a.span.source_id = source_id;
        attrs.push(a);
        let mut scope_pair = [Scope::default(), Scope::default()];
        scope_pair[0].names = scopes[0].names.clone();
        case(&f, &scope_pair, true);
        let other = f.components[0].clone();
        f.components.push(other);
        case(&f, &scope_pair, false);
    }
    for n in 0..7 {
        let mut f = app();
        f.modules = vec![m.clone()];
        let root = &mut f.components[0];
        let action = &mut root.actions[0];
        for i in 0..n % 4 {
            action.params.push(Param {
                name: format!("p{i}"),
                ty: if n == 2 && i == 1 {
                    Some(named("number"))
                } else if n == 5 {
                    Some(named("number"))
                } else {
                    None
                },
                span: S,
            });
        }
        let Node::Element {
            attrs, children, ..
        } = &mut root.view[0]
        else {
            panic!()
        };
        attrs.push(Attr {
            name: "other".into(),
            value: string("kept"),
            span: S,
            written: true,
        });
        attrs.push(attr(ident("opened")));
        if n == 0 {
            attrs.push(attr(ident("opened")));
        }
        if n == 4 {
            attrs[1] = attr(string("opened"));
            attrs.push(attr(ident("missing")));
            let Node::Element { attrs, .. } = &mut children[0] else {
                panic!()
            };
            attrs.push(attr(ident("opened")));
        }
        let mut doc = Doc::default();
        let id = doc.component(root);
        let mut after = Doc::default();
        let names = module_events::outer_event_names(root)
            .map(|s| after.text(s))
            .collect::<Vec<_>>();
        let names = after.list(&names);
        let mut out = vec![];
        after.serialize(names, &mut out);
        emit("outer", &doc, id, 0, &out);
        #[cfg(check_adapter)]
        {
            let (actual, id, status) = doc.run(2, id);
            assert_eq!(status, 0);
            let values = actual
                .items(id)
                .iter()
                .map(|&x| actual.string(x))
                .collect::<Vec<_>>();
            assert_eq!(
                values,
                module_events::outer_event_names(root).collect::<Vec<_>>()
            );
        }
        case(&f, &scopes, true);
        case(&f, &scopes, false);
    }
}
pub fn run() {
    audit_bounds();
    audit_states();
    audit_events();
    audit_bool();
    sites();
    signed_zeros();
    events();
    let mut m = module("post");
    let vocab = TypeExpr::Enum(vec!["ok".into(), "yes".into()], S);
    m.options = vec![
        field("mode", vocab.clone()),
        field("count", TypeExpr::Option(Box::new(named("number")), S)),
    ];
    m.words.push(PlatformWords {
        platform: "apple".into(),
        package: "@apple".into(),
        words: vec![field("level", vocab), field("tone", named("string"))],
    });
    let mut repeated = m.clone();
    repeated.words[0]
        .words
        .push(field("level", named("string")));
    trial(&repeated, vec![vec![kw("apple.level", string("bad"))]]);
    trial(&repeated, vec![vec![kw("apple.level", string("ok"))]]);
    let valid = || kw("mode", string("ok"));
    trial(
        &m,
        vec![
            vec![valid()],
            vec![
                kw("apple.level", string("ok")),
                valid(),
                kw("count", Expr::Number(2.0, S)),
            ],
        ],
    );
    trial(
        &m,
        vec![
            vec![],
            vec![
                ident("x"),
                kw("mode", string("no")),
                kw("apple.level", string("bad")),
                kw("a.b.c", string("x")),
            ],
            vec![
                valid(),
                valid(),
                kw("bad", ident("f")),
                kw("apple", ident("f")),
                kw("linux.x", ident("f")),
                kw("apple.x", string("")),
            ],
            vec![
                kw("apple.level", string("yes")),
                kw("apple.level", string("yes")),
            ],
        ],
    );
    let mut m = module("notify");
    m.options = vec![field("actions", named("Actions"))];
    m.package = "@exact/notifications".into();
    m.substitute = r#"{"literal":["actions"],"declares":{"actions":"action"}}"#.into();
    let act = |a: &str| {
        call(
            "Item",
            vec![kw("action", string(a)), kw("label", string("A"))],
        )
    };
    for n in [0, 4, 5] {
        let actions = (0..n).map(|i| act(&format!("id{i}"))).collect();
        trial(&m, vec![vec![kw("actions", list(actions))]]);
    }
    trial(
        &m,
        vec![
            vec![kw(
                "actions",
                list(vec![act("a"), act("a"), act("b,"), act("c="), act("")]),
            )],
            vec![kw("actions", ident("x"))],
        ],
    );
    let mut m = module("run");
    m.options = vec![field("value", named("string"))];
    for (sub, values) in [
        (
            r#"{"literal":["value"]}"#,
            vec![
                Expr::Bool(true, S),
                Expr::None(S),
                Expr::Some(Box::new(string("x")), S),
                call("Empty", vec![]),
                call("X", vec![ident("x")]),
                ident("y"),
            ],
        ),
        (
            r#"{"handlerOptions":["value"]}"#,
            vec![ident("run"), string("run")],
        ),
        (
            r#"{"colorOptions":["value"]}"#,
            vec![
                string("#ff0"),
                string("red"),
                string("rgb(0,0,0)"),
                string("oops"),
            ],
        ),
        (r#"{"surfaceOptions":["value"]}"#, vec![string("earth")]),
        (
            r#"{"shapeNames":["value"]}"#,
            vec![
                string("Props"),
                string("Absent"),
                Expr::None(S),
                ident("expr"),
            ],
        ),
        (
            r#"{"bounds":{"value":{"min":1,"max":2}}}"#,
            vec![
                Expr::Number(0.5, S),
                Expr::Number(1.0, S),
                Expr::Number(2.0, S),
                Expr::Number(3.0, S),
            ],
        ),
        (
            r#"{"schemaWire":{"value":{"wire":{"kind":"int","min":1,"max":2}}}}"#,
            vec![
                Expr::Number(1.5, S),
                Expr::Number(0.0, S),
                Expr::Number(3.0, S),
                Expr::Number(1.0, S),
                Expr::Number(2.0, S),
            ],
        ),
        (
            r#"{"schemaWire":{"value":{"wire":{"kind":"list","max_len":1,"item":{"kind":"string","max_bytes":2}}}}}"#,
            vec![
                list(vec![string("a"), string("b")]),
                list(vec![]),
                list(vec![string("é!")]),
                list(vec![string("éé")]),
                list(vec![string("é")]),
            ],
        ),
    ] {
        m.request = "schema:run".into();
        m.substitute = sub.into();
        trial(
            &m,
            values.into_iter().map(|e| vec![kw("value", e)]).collect(),
        );
    }
    m.package = "@exact/language-model".into();
    m.options = vec![field("tools", named("Tools"))];
    m.answers = Some(named("Props"));
    m.substitute = r#"{"handlers":"tools[].name","shapeNames":["tools[].inputSchema"]}"#.into();
    let tool = |e| {
        call(
            "Tool",
            vec![kw("name", string("pick")), kw("inputSchema", e)],
        )
    };
    let mut plain = m.clone();
    plain.substitute = "{}".into();
    trial(
        &plain,
        vec![vec![kw("tools", list(vec![tool(string("Props"))]))]],
    );
    trial(
        &m,
        vec![
            vec![kw(
                "tools",
                list(vec![
                    tool(string("Props")),
                    tool(string("Props")),
                    tool(string("Unknown")),
                    ident("wrong"),
                ]),
            )],
            vec![kw("tools", ident("v"))],
        ],
    );
    let mut f = app();
    for name in ["x", "z"] {
        let mut m = module(name);
        m.substitute = r#"{"list":{"state":"writes"},"set":{"state":"mine"}}"#.into();
        f.modules.push(m);
    }
    f.modules[0].substitute =
        r#"{"empty":"","list":{"state":"writes"},"set":{"state":"mine"}}"#.into();
    case(&f, &[], false);
}

fn sites() {
    let mut f = app();
    case(&f, &[], false);
    let mut src = module("read");
    src.kind = ModuleKind::Source;
    src.answers = Some(named("bool"));
    src.substitute = r#"{"answersBy":"answer","shapeNames":["answer"]}"#.into();
    src.options = vec![field(
        "answer",
        TypeExpr::Option(Box::new(named("string")), S),
    )];
    let mut event = module("event");
    event.kind = ModuleKind::Event;
    let mut answer = module("withReply");
    answer.answers = Some(named("string"));
    f.modules = vec![src, module("silent"), event, answer];
    let c = &mut f.components[0];
    for name in ["event", "silent", "withReply", "read", "other"] {
        c.resources.push(ResourceDecl {
            name: "r".into(),
            source: name.into(),
            args: vec![],
            shape: named("Props"),
            placeholder: Some(Placeholder {
                source: "silent".into(),
                args: vec![],
                span: S,
            }),
            identity: Some(0),
            pages: None,
            gate: None,
            each: None,
            transient: false,
            keep: false,
            span: S,
        });
    }
    let mut r = c.resources[3].clone();
    r.args = vec![kw("answer", string("Props"))];
    r.placeholder = None;
    r.identity = None;
    c.resources.push(r);
    let stmts = |n: &str| {
        vec![
            Stmt::Command {
                name: n.into(),
                args: vec![],
                span: S,
            },
            Stmt::Send {
                target: "m".into(),
                source: n.into(),
                args: vec![],
                span: S,
            },
        ]
    };
    c.actions[0].body = vec![
        Stmt::If {
            cond: ident("x"),
            then: stmts("event"),
            otherwise: stmts("read"),
            span: S,
        },
        Stmt::Match {
            subject: ident("x"),
            some: ("x".into(), stmts("silent")),
            none: stmts("withReply"),
            span: S,
        },
        Stmt::Call {
            action: "x".into(),
            args: vec![],
            body: stmts("other"),
            authored: 0,
            curried: 0,
            binding: None,
            span: S,
        },
    ];
    case(&f, &[Scope::default()], false);
    let mut m = module("update");
    m.request = "schema:record".into();
    m.options = vec![field("payload", named("P"))];
    m.substitute=r#"{"schemaWire":{"payload":{"wire":{"kind":"option","inner":{"kind":"named","name":"P"}}}},"schemaShapes":{"P":{"title":{"wire":{"kind":"text","max_bytes":2}},"delta":{"wire":{"kind":"int","min":0}}}}}"#.into();
    let mut inputs = vec![];
    for e in [
        kw(
            "title",
            Expr::Template(vec![TemplatePart::Text("é!".into())], S),
        ),
        kw(
            "delta",
            Expr::Unary(UnOp::Neg, Box::new(Expr::Number(1.0, S)), S),
        ),
        kw("delta", Expr::Number(-9223372036854777856.0, S)),
        kw("delta", Expr::Number(-9223372036854775808.0, S)),
        kw("delta", Expr::Number(9223372036854774784.0, S)),
        kw("delta", Expr::Number(9223372036854775808.0, S)),
    ] {
        inputs.push(vec![kw(
            "payload",
            Expr::Some(Box::new(call("P", vec![e])), S),
        )]);
    }
    trial(&m, inputs);
    let mut m = module("wire");
    m.options = vec![field("value", named("number"))];
    m.substitute =
        r#"{"schemaWire":{"value":{"wire":{"kind":"float","min":-0.5,"max":0.5}}}}"#.into();
    for request in ["schema", "schema:", "schema:wire"] {
        m.request = request.into();
        let calls = [-0.5000000000000001, -0.5, 0.5, 0.5000000000000001]
            .into_iter()
            .map(|n| vec![kw("value", Expr::Number(n, S))])
            .collect();
        trial(&m, calls);
    }
    let mut m = module("draw");
    m.options = vec![field("place", named("string"))];
    m.substitute = r#"{"surfaceOptions":["place"]}"#.into();
    let mut f = app();
    let Node::Element { tag, attrs, .. } = &mut f.components[0].view[0] else {
        panic!()
    };
    *tag = "canvas".into();
    attrs.push(Attr {
        name: "surface".into(),
        value: call("earth", vec![]),
        span: S,
        written: true,
    });
    f.components[0].actions[0].body = vec![
        send(&m, vec![kw("place", string("earth"))]),
        send(&m, vec![kw("place", string("other"))]),
    ];
    f.modules.push(m);
    case(&f, &[], false);
}

fn signed_zeros() {
    let mut m = module("same");
    m.options = vec![field("items", named("Items"))];
    m.substitute = r#"{"declares":{"items":"id"}}"#.into();
    let item = |n| {
        vec![kw(
            "items",
            list(vec![call(
                "Item",
                vec![kw("id", string("k")), kw("x", Expr::Number(n, S))],
            )]),
        )]
    };
    trial(&m, vec![item(-0.0), item(0.0), item(2.0)]);
}

// A kind's JSON representation matters. In particular as_i64 rejects
// both an unsigned value above i64::MAX and a floating-point integer.
fn audit_bounds() {
    let mut m = module("limits");
    m.request = "schema:limits".into();
    m.options = vec![field("value", named("number"))];
    for wire in [
        r#"{"kind":"int","max":9223372036854775807}"#,
        r#"{"kind":"int","max":9223372036854775808}"#,
        r#"{"kind":"int","max":18446744073709551615}"#,
        r#"{"kind":"int","max":1.0}"#,
        r#"{"kind":"int","max":1}"#,
        r#"{"kind":"number","max":1}"#,
        r#"{"kind":5,"max":1}"#,
        r#"{"max":1}"#,
    ] {
        m.substitute = format!(r#"{{"schemaWire":{{"value":{{"wire":{wire}}}}}}}"#);
        trial(
            &m,
            [0.0, 1.0, 9.0]
                .into_iter()
                .map(|n| vec![kw("value", Expr::Number(n, S))])
                .collect(),
        );
    }
    m.substitute = r#"{"schemaWire":{"value":{"wire":{"kind":"list","max_len":2,"item":{"kind":"int","min":0,"max":1}}}}}"#.into();
    for (a, b) in [(-1., 2.), (2., -1.), (1., -1.), (0., 1.)] {
        let v = list(vec![
            Expr::Number(a, S),
            Expr::Number(b, Span::at(5, 6, 9, 0)),
        ]);
        trial(&m, vec![vec![kw("value", v)]]);
    }
}

fn audit_states() {
    // All reserved words and close nonmatches, including the final key.
    let names = "slots derives resources mutationFailures mutationRequests device writes failed pending streams watches faults background tasks queued sounds transport midi extensions wakelock orientationlock head focus language storage keyboard navigation media mediaSession window canvas surfaceRefusals reorder scrollIntoView presence hatches store delivery logic collections clock wake epoch incarnation error incarnatio Error errors";
    for chunk in names.split_whitespace().collect::<Vec<_>>().chunks(6) {
        let mut f = app();
        for (i, key) in chunk.iter().enumerate() {
            let mut m = module(&format!("action{i}"));
            m.substitute = format!(r#"{{"list":{{"state":"{key}"}}}}"#);
            f.modules.push(m);
        }
        case(&f, &[], false);
    }
    for same in [true, false] {
        let mut f = app();
        let mut a = module("a");
        a.substitute = r#"{"list":{"state":"shared"}}"#.into();
        let mut b = module("b");
        b.substitute = r#"{"set":{"state":"shared"}}"#.into();
        if same {
            b.package = a.package.clone();
        }
        f.modules = vec![a, b];
        case(&f, &[], false);
    }
}

fn audit_events() {
    let mut scopes = [Scope::default()];
    scopes[0]
        .names
        .insert((Kind::Call, "heard".into()), "tap".into());
    let mut m = module("tap");
    m.kind = ModuleKind::Event;
    let mut f = app();
    let Node::Element { attrs, .. } = &mut f.components[0].view[0] else {
        panic!()
    };
    attrs.push(Attr {
        name: "heard".into(),
        value: ident("opened"),
        span: S,
        written: true,
    });
    f.modules = vec![m.clone()];
    case(&f, &scopes, true);
    m.package = "@another/tap".into();
    f.modules.push(m);
    case(&f, &scopes, true);
    case(&f, &scopes, false);

    for supplied in [&[][..], &scopes[..]] {
        if !supplied.is_empty() {
            let Node::Element { attrs, .. } = &mut f.components[0].view[0] else {
                panic!()
            };
            let mut second = attrs.last().unwrap().clone();
            second.span = Span::at(3, 5, 9, 1);
            attrs.push(second);
        }
        let mut invalid = f.clone();
        // The single-threaded harvest keeps the expected panic off its TSV stream.
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            module_events::bind(&mut invalid, supplied, &mut vec![]);
        }));
        std::panic::set_hook(hook);
        let panic = refused.expect_err("Rust should reject a missing scope");
        assert!(
            panic
                .downcast_ref::<String>()
                .unwrap()
                .contains("index out of bounds")
        );
        let mut d = Doc::default();
        let root = d.input(&f, supplied);
        emit("missing_scope", &d, root, supplied.len() as u32, &[3]);
    }
}

fn audit_bool() {
    let mut m = module("publish");
    m.options = vec![field("items", named("Items"))];
    m.substitute = r#"{"declares":{"items":"id"}}"#.into();
    let item = |v| {
        vec![kw(
            "items",
            list(vec![call(
                "Item",
                vec![kw("id", string("k")), kw("enabled", Expr::Bool(v, S))],
            )]),
        )]
    };
    trial(&m, vec![item(false), item(true)]);
    trial(&m, vec![item(true), item(false)]);
    trial(&m, vec![vec![kw("items", Expr::None(S))]]);
    trial(&m, vec![vec![kw("items", string("present"))]]);
}

// Exercise the entire ABI, including growth retries. The declaration
// forces a new substitute, so equality checks key order and deduplication.
#[cfg(check_adapter)]
pub fn wide() {
    use std::{fmt::Write, time::Instant};
    for n in [10_000, 20_000, 40_000] {
        let mut m = module("wide");
        m.options = vec![field("items", named("Items"))];
        let mut sub = String::from("{");
        for i in (0..n).rev() {
            write!(sub, r#""k{i:05}":{i},"#).unwrap();
        }
        sub.push_str(r#""declares":{"items":"id"},"k00007":false}"#);
        m.substitute = sub;
        let mut f = app();
        f.components[0].actions[0].body = vec![send(&m, vec![kw("items", list(vec![]))])];
        f.modules = vec![m];
        let mut expected = f.clone();
        let start = Instant::now();
        modules::desugar(&mut expected, &[]).unwrap();
        let rust_ns = start.elapsed().as_nanos();
        assert_ne!(expected.modules[0].substitute, f.modules[0].substitute);
        let start = Instant::now();
        let mut d = Doc::default();
        let root = d.input(&f, &[]);
        let (actual, id, status) = d.run(0, root);
        assert_eq!(status, 0);
        actual.write_file(id, &mut f);
        let k_ns = start.elapsed().as_nanos();
        assert_eq!(f, expected);
        println!("{n} {rust_ns} {k_ns}");
    }
}

// Both branches carry an event below the outermost element. Distinct
// spans expose a skipped child list or reversed traversal order.
pub fn nested_events() {
    let mut scopes = [Scope::default()];
    scopes[0]
        .names
        .insert((Kind::Call, "heard".into()), "tap".into());
    let mut m = module("tap");
    m.kind = ModuleKind::Event;
    let mut f = app();
    f.modules.push(m);
    let branch = |at| {
        let mut el = app().components.remove(0).view.remove(0);
        let Node::Element { attrs, .. } = &mut el else {
            panic!()
        };
        attrs.push(Attr {
            name: "heard".into(),
            value: ident("opened"),
            span: Span::at(at, 1, 8, 0),
            written: true,
        });
        vec![el]
    };
    f.components[0].view = vec![
        Node::Use {
            name: "Child".into(),
            args: vec![],
            children: branch(20),
            span: S,
        },
        Node::Let {
            name: "x".into(),
            value: string("x"),
            body: branch(30),
            span: S,
        },
        Node::When {
            tag: 0,
            cond: Expr::Bool(true, S),
            then: branch(40),
            otherwise: branch(50),
            span: S,
        },
        Node::WithStyle {
            attrs: vec![],
            body: branch(60),
            span: S,
        },
        Node::Section {
            name: "header".into(),
            attrs: vec![],
            when: None,
            body: branch(70),
            span: S,
        },
        Node::Match {
            tag: 0,
            subject: ident("x"),
            some: ("v".into(), branch(80)),
            none: branch(90),
            span: S,
        },
    ];
    case(&f, &scopes, true);
}

// Exercise both lookup directions before canonical serialization and the
// per-declaration write back when several entries share one name.
pub fn duplicate_modules() {
    let mut m = module("publish");
    m.options = vec![field("items", named("Items"))];
    m.substitute = r#"{"declares":{"items":"id"}}"#.into();
    let item = |name| {
        vec![kw(
            "items",
            list(vec![call(
                "Item",
                vec![
                    kw("id", string("k")),
                    kw("name", string(name)),
                    kw("v", Expr::Number(1.0, S)),
                ],
            )]),
        )]
    };
    for first in [
        "not json",
        "null",
        "{}",
        r#"{"z":0,"declared":null,"a":{"z":1,"a":2,"z":3}}"#,
    ] {
        let mut f = app();
        let mut old = m.clone();
        old.substitute = first.into();
        f.modules = vec![old, m.clone()];
        f.components[0].actions[0].body = vec![send(&m, item("a"))];
        case(&f, &[], false);
    }
    for sub in [
        r#"{"declares":{"items":"name"},"declares":{"items":"id"}}"#,
        r#"{"declares":{"items":"id"},"decl\u0061res":{"items":"name"}}"#,
        r#"{"declares":{"items":"name","items":"id"}}"#,
        r#"{"declares":{"items":"id","it\u0065ms":"name"}}"#,
    ] {
        m.substitute = sub.into();
        trial(&m, vec![item("a"), item("b")]);
    }
    let mut limits = module("limits");
    limits.options = vec![field("x", named("number"))];
    limits.request = "schema:limits".into();
    for sub in [
        r#"{"schemaWire":{"x":{"wire":{"kind":"int","max":3}},"x":{"wire":{"kind":"int","max":1}}}}"#,
        r#"{"schemaWire":{"x":{"wire":{"kind":"int","max":1}},"\u0078":{"wire":{"kind":"int","max":3}}}}"#,
        r#"{"bounds":{"x":{"max":1},"x":{"max":3}}}"#,
        r#"{"bounds":{"x":{"max":3},"\u0078":{"max":1}}}"#,
        r#"{"bounds":{"x":{"max":3,"max":1}}}"#,
        r#"{"bounds":{"x":{"max":1,"max":3}}}"#,
    ] {
        limits.substitute = sub.into();
        trial(&limits, vec![vec![kw("x", Expr::Number(2.0, S))]]);
    }
    // A non-null scalar or array cannot be indexed by "declared".
    // Retain Rust's refusal class alongside the successful null promotion.
    m.substitute = r#"{"declares":{"items":"id"}}"#.into();
    for first in ["[1]", r#""word""#, "2", "true"] {
        let mut f = app();
        let mut old = m.clone();
        old.substitute = first.into();
        f.modules = vec![old, m.clone()];
        f.components[0].actions[0].body = vec![send(&m, item("a"))];
        let mut invalid = f.clone();
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let _ = modules::desugar(&mut invalid, &[]);
        }));
        std::panic::set_hook(hook);
        let panic = refused.expect_err("Rust should reject a non-object declaration target");
        let text = panic.downcast_ref::<String>().unwrap();
        assert!(
            text.contains("cannot access key") && text.contains("declared"),
            "{text}"
        );
        let mut d = Doc::default();
        let root = d.input(&f, &[]);
        emit("invalid_sub", &d, root, 0, &[3]);
    }
}

// The two neighbouring f64s above 2^63 are 2048 apart. At the midpoint
// Rust rounds to even. The very next u64 must keep its low bit until
// conversion, even though the signed conversion uses half the value.
pub fn rounding_and_paths() {
    let mut m = module("limits");
    m.request = "schema:limits".into();
    m.options = vec![field("value", named("number"))];
    for (mid, low) in [
        ((1_u64 << 63) + 1024, 9_223_372_036_854_775_808.0_f64),
        (u64::MAX - 1023, 18_446_744_073_709_549_568.0_f64),
    ] {
        let high = low.next_up();
        for limit in [mid + 1, mid, mid - 1] {
            for key in ["max", "min"] {
                let wire = format!(r#"{{"kind":"number","{key}":{limit}}}"#);
                m.substitute = format!(r#"{{"schemaWire":{{"value":{{"wire":{wire}}}}}}}"#);
                // R01 and R02 also run alone with no out-of-range arguments.
                if key == "max" && limit == mid + 1 {
                    trial(
                        &m,
                        vec![
                            vec![kw("value", Expr::Number(high, S))],
                            vec![kw("value", Expr::Number(low, S))],
                        ],
                    );
                }
                trial(
                    &m,
                    [high, low, high.next_up(), low.next_down()]
                        .into_iter()
                        .map(|n| vec![kw("value", Expr::Number(n, S))])
                        .collect(),
                );
            }
        }
    }

    // Only a constructed syntax tree can supply the empty option name.
    // The rewrite still needs to distinguish "[" from the full "[]" suffix.
    let mut m = module("ask");
    m.package = "@exact/language-model".into();
    m.options = vec![field("", named("Tools"))];
    for path in ["[", "[]"] {
        m.substitute = format!(r#"{{"shapeNames":["{path}"]}}"#);
        trial(
            &m,
            vec![
                vec![kw("", list(vec![string("Props")]))],
                vec![kw("", string("Props"))],
            ],
        );
    }
}
