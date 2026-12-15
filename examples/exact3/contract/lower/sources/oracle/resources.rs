use crate::{LowerError, Pack, PlanBuilder, TypesId, graph::Graph, packet};
use contract_syntax::{Binding, Component, Expr, FnDecl, ResourceDecl, TypeExpr};
use contract_types::{Ref, Scope, Ty};
use std::collections::BTreeMap;
struct Request<'a> {
    b: PlanBuilder,
    source_secrets: BTreeMap<String, String>,
    slots: Vec<exact_plan::SlotsId>,
    fns: BTreeMap<&'a str, (&'a FnDecl, &'a Expr)>,
    types: contract_types::Types,
}
include!("launch_private.rs");
pub fn vectors() {
    let mut docs = vec![
        "",
        "{}",
        "{ a }",
        "query",
        "queryA",
        "mutation { a }",
        "query { mutation }",
        "query { a } subscription { b }",
        "query { a } mutation { b }",
        "query (name: [1,2])",
        "\u{feff}#c\r{a}",
        "\u{feff}#query\nmutation",
        "[",
        "}",
        "{ )",
        "query [",
        "query #mutation",
        "query \"escaped\\\"\"",
        "query \"\\",
        "query \"\"\"",
        "query \"\"\"\"\"\"",
        "query _subscription1",
        "query query1",
        "query\nmutation2",
        "query { nested {a}}",
        "query (mutation: 5) { a }",
    ];
    docs.extend(plan_cases());
    for doc in docs {
        let mut p = Pack::default();
        p.text(doc);
        packet(
            7,
            &p,
            &[],
            &[exact_plan::launch_set::is_readonly_graphql_document(doc) as u32],
            "",
        );
    }
    let mut file =
        contract_syntax::parse("component App:\n  state a = 0\n  view:\n    text \"app\"\n")
            .unwrap();
    let root = &mut file.components[0];
    let span = root.states[0].span;
    let ident = |n: &str| Expr::Ident(n.into(), span);
    let call = |n: &str| Expr::Call(n.into(), vec![], span);
    let s = |v: &str| Expr::Str(v.into(), span);
    let ty = TypeExpr::Named("string".into(), span);
    let r = ResourceDecl {
        name: "r".into(),
        source: "feed".into(),
        args: vec![],
        identity: None,
        shape: ty.clone(),
        placeholder: None,
        each: None,
        pages: None,
        transient: false,
        keep: true,
        gate: None,
        span,
    };
    root.resources.push(ResourceDecl {
        source: "exactAccount".into(),
        ..r.clone()
    });
    root.derives.push(Binding {
        name: "d".into(),
        expr: ident("d"),
        span,
    });
    root.derives.push(Binding {
        name: "e".into(),
        expr: ident("a"),
        span,
    });
    let mut scope = Scope::default();
    scope.push(
        [
            ("a", Ref::Slot(0)),
            ("router", Ref::Slot(1)),
            ("account", Ref::Resource(0)),
            ("mutation", Ref::Mutation(0)),
            ("d", Ref::Derive(0)),
            ("e", Ref::Derive(1)),
        ]
        .into_iter()
        .map(|(n, v)| (n.to_owned(), v, Ty::String))
        .collect(),
    );
    let function = |n: &str, body| FnDecl {
        name: n.into(),
        params: vec![],
        ret: ty.clone(),
        body,
        span,
    };
    let decls = [
        function("recursive", call("recursive")),
        function("doc", s("{ a }")),
        function("nested", call("doc")),
        function("bad", ident("a")),
    ];
    let fns: BTreeMap<_, _> = decls
        .iter()
        .map(|f| (f.name.as_str(), (f, &f.body)))
        .collect();
    let slots = vec![exact_plan::SlotsId(2), exact_plan::SlotsId(3)];
    let shapes = contract_types::Shapes::default();
    let mut cases = vec![
        ident("a"),
        ident("router"),
        ident("d"),
        ident("e"),
        ident("account"),
        ident("mutation"),
        ident("missing"),
        call("recursive"),
        call("doc"),
        call("nested"),
        call("bad"),
        call("unknown"),
        Expr::Arrow {
            params: vec!["a".into()],
            body: Box::new(ident("a")),
            span,
        },
        Expr::List(vec![ident("d"), ident("d")], span),
        Expr::List(vec![ident("a"), call("unknown")], span),
        Expr::Call("length".into(), vec![ident("missing")], span),
    ];
    cases.extend(PURE.iter().map(|n| call(n)));
    // h2 through h8 plus doc consume exactly eight expansions. h1 needs nine.
    let chain: Vec<_> = (1..=8)
        .map(|i| {
            let name = format!("h{i}");
            let next = if i == 8 {
                "doc".to_string()
            } else {
                format!("h{}", i + 1)
            };
            function(&name, call(&next))
        })
        .collect();
    let mut extended = fns.clone();
    extended.extend(chain.iter().map(|f| (f.name.as_str(), (f, &f.body))));
    let boundary = cases.len();
    cases.extend([call("h2"), call("h1")]);
    for (i, x) in cases.into_iter().enumerate() {
        let fns = if i < boundary { &fns } else { &extended };
        for mode in 0..if i < 16 { 3 } else { 1 } {
            let mut walk = LaunchWalk {
                root,
                scope: &scope,
                slots: &slots,
                router: Some(slots[1]),
                fns,
                shapes: &shapes,
                seen: vec![false; 2],
                bound: vec![],
                fn_depth: 0,
                allow_account_resource: mode == 2,
            };
            let text = walk.expr(&x).err().unwrap_or_default();
            let argc = (mode == 0) as u32;
            let g = Graph::project(
                root,
                &scope,
                &shapes,
                &slots,
                fns,
                if mode == 0 {
                    std::slice::from_ref(&x)
                } else {
                    &[]
                },
                (mode != 0).then_some(&x),
            );
            let mut p = g.p;
            let end = p.rows.len();
            p.rows.extend(g.edges);
            let stop = p.rows.len();
            p.rows.extend(g.roots);
            packet(
                8,
                &p,
                &[
                    crate::pack::count(end),
                    crate::pack::count(stop),
                    argc,
                    3,
                    (mode == 2) as u32,
                ],
                &[],
                &text,
            );
        }
    }
    for (method, body, doc) in [
        ("GET", "", ""),
        ("POST", "graphql", "{ a }"),
        ("POST", "graphql", "mutation {a}"),
        ("POST", "json", ""),
        ("POST", "", ""),
        ("DELETE", "", ""),
    ] {
        for choice in 0..10 {
            let mut req = Request {
                b: PlanBuilder::new(0, 0),
                source_secrets: Default::default(),
                types: Default::default(),
                fns: fns.clone(),
                slots: slots.clone(),
            };
            let id = req.b.source("feed", &[], TypesId(1));
            req.b
                .fetch(id, method, "/x", "", &["query"], &[], body, doc, "");
            let mut x = match choice {
                0 => s("mutation {a}"),
                1 => call("doc"),
                2 => call("nested"),
                3 => call("recursive"),
                _ => s("{ a }"),
            };
            if choice == 4 || choice == 5 {
                for _ in 0..choice + 3 {
                    x = Expr::NamedArg("query".into(), Box::new(x), span);
                }
            }
            let mut res = r.clone();
            res.args.push(x);
            let partition = choice == 7;
            let secret = choice == 6 || choice == 7;
            if secret {
                req.source_secrets.insert("feed".into(), "api".into());
            }
            let result = req.keep_identity(root, &scope, &res, partition);
            let text = result.err().map(|e| e.message).unwrap_or_default();
            let g = Graph::project(root, &scope, &shapes, &slots, &fns, &res.args, None);
            let mut p = g.p;
            let end = p.rows.len();
            p.rows.extend(g.edges);
            let stop = p.rows.len();
            p.rows.extend(g.roots);
            let [a, b] = p.text(method);
            let [c, d] = p.text(body);
            let [e, f] = p.text(doc);
            let [q, n] = p.text("query");
            let bits = 5 + 8 * partition as u32 + 16 * secret as u32;
            packet(
                9,
                &p,
                &[
                    crate::pack::count(end),
                    crate::pack::count(stop),
                    a,
                    b,
                    c,
                    d,
                    e,
                    f,
                    q,
                    n,
                    bits,
                ],
                &[],
                &text,
            );
        }
    }
}
