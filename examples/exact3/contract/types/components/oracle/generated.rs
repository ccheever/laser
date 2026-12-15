use crate::{
    closed, component, other_closed, other_component, other_uses, uses, ComponentTypes, Ref, Sink,
    Ty, TypeError, Types,
};
use contract_syntax::{Action, Attr, Binding, Expr, Node, Param, ResourceDecl, Span, TypeExpr};
fn name(i: u32, x: u32) -> String {
    match i % 19 {
        0 => String::new(),
        1 => "a\0雪?".into(),
        2 => "r\n\r\t".into(),
        3 => "item".into(),
        4 => "a".repeat(64),
        5 => "b".repeat(65),
        6 => "@capture:z".into(),
        7 => "now".into(),
        8 => "empty".into(),
        9 => "round".into(),
        10 => "exactSurface".into(),
        11 => "roun".into(),
        12 => format!("x#{}", x % 11),
        13 => format!("h{}!", char::from_u32(x % 128).unwrap()),
        14 => format!("a{}", char::from_u32(x % 0x110000).unwrap_or('Ø')),
        _ => format!("{x:x}"),
    }
}
pub(crate) fn site(i: u32) -> Span {
    Span::at(i, 1, i + 1, i % 3)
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
fn node(key: &str, args: Vec<Attr>) -> Node {
    Node::Use {
        name: key.into(),
        args,
        children: vec![],
        span: site(25),
    }
}
pub fn run() {
    let base = contract_syntax::parse("component App\n  view\n    text \"x\"\n").unwrap();
    let mut expanded = contract_syntax::expand(&base).unwrap();
    let mut graph = base.clone();
    let mut child = graph.components[0].clone();
    child.name = "Child".into();
    graph.components.push(child);
    graph.components[0].view = vec![Node::Element {
        tag: "column".into(),
        attrs: vec![],
        positional: vec![],
        instance: 0,
        children: vec![node("Child", vec![]); 8],
        span: site(1),
    }];
    let mut empty = Types::default();
    empty.components.resize_with(2, ComponentTypes::default);
    let mut f = graph.clone();
    f.components[0].actions = vec![action("go", vec![param("n", "")])];
    f.components[1].props = vec![
        param("enabled", "bool"),
        Param {
            name: "press".into(),
            ty: Some(TypeExpr::Action(None, site(4))),
            span: site(7),
        },
    ];
    let mut types = empty.clone();
    types.components[0].actions = vec![vec![Ty::String]];
    types.components[1].props = vec![Ty::Bool, Ty::Action(None)];
    let sc = types.component_scope(&f.components[0], &types.components[0]);
    let mut c = base.components[0].clone();
    c.props = vec![param("enabled", "bool")];
    c.resources.push(ResourceDecl {
        name: "r#1".into(),
        source: "api".into(),
        args: vec![literal()],
        identity: None,
        shape: TypeExpr::Named("bool".into(), site(2)),
        placeholder: None,
        each: None,
        pages: None,
        transient: false,
        keep: false,
        gate: None,
        span: site(4),
    });
    c.actions = vec![action("go", vec![param("n", "")])];
    let mut count = 0;
    let mut x = 0x1ea3_f912u32;
    for i in 0..1_000_000 {
        x = x.wrapping_mul(1664525).wrapping_add(1013904223);
        let key = name(i, x);
        let at = site(x % 100000 + 1);
        let flag = x & 4096 == 0;
        let value = Expr::Str(key.clone(), at);
        graph.components[1].view = vec![element(
            "text",
            vec![attr(if flag { "id" } else { &key }, value.clone())],
        )];
        assert_eq!(
            closed::select_unexpanded(&graph, &empty),
            other_closed::select_unexpanded(&graph, &empty)
        );
        let field = Expr::Member(Box::new(ident("r#1")), key.clone(), at);
        c.states = vec![
            bind("s", field, 6),
            bind("saved", if flag { value.clone() } else { number() }, 7),
        ];
        c.derives = vec![
            bind(
                "unsolved",
                if x & 64 == 0 {
                    Expr::None(at)
                } else {
                    Expr::List(vec![], at)
                },
                8,
            ),
            bind("read", ident("saved"), 9),
        ];
        c.view = vec![element(
            "input",
            vec![
                attr(
                    "type",
                    Expr::Str(
                        match x % 5 {
                            0 => "checkbox",
                            1 => "file",
                            2 => "range",
                            3 => "text",
                            _ => &key,
                        }
                        .into(),
                        at,
                    ),
                ),
                attr(if flag { "change" } else { "input" }, ident("go")),
            ],
        )];
        let mut a = Sink::default();
        let mut b = Sink::default();
        let left = component::check_component_with(&c, &empty, None, &[], &mut a);
        let right = other_component::check_component_with(&c, &empty, None, &[], &mut b);
        assert_eq!(left, right, "iteration={i}");
        assert_eq!(a.errors, b.errors, "iteration={i}");
        let args = vec![literal(); (x % 4) as usize];
        let params = vec![Ty::Bool; ((x >> 7) % 4) as usize];
        let params = if flag { Some(params.as_slice()) } else { None };
        assert_eq!(
            component::action_call(&key, Ref::Action(0), params, &args, at, &sc, &types.shapes),
            other_component::action_call(
                &key,
                Ref::Action(0),
                params,
                &args,
                at,
                &sc,
                &types.shapes
            )
        );
        let good = node(
            "Child",
            vec![attr("enabled", literal()), attr("press", ident("go"))],
        );
        let other = node(
            "Child",
            vec![attr(if flag { "enabled" } else { &key }, value)],
        );
        f.components[0].view = vec![good, other];
        let mut a = Sink::default();
        let mut b = Sink::default();
        uses::check_uses(&f.components[0].view, &sc, &types, &f, &mut a);
        other_uses::check_uses(&f.components[0].view, &sc, &types, &f, &mut b);
        assert_eq!(a.errors, b.errors);
        expanded.root = f.components[0].clone();
        let errors = vec![TypeError {
            id: "type-child",
            message: key,
            span: at,
        }];
        assert_eq!(
            uses::prefer_call_sites(errors.clone(), flag as usize, &f, &types, &expanded),
            other_uses::prefer_call_sites(errors, flag as usize, &f, &types, &expanded)
        );
        assert_eq!(
            component::Expansion::checked(&expanded, &f, &types).component_params,
            other_component::Expansion::checked(&expanded, &f, &types).component_params
        );
        let missing = crate::cp::k::missing();
        assert!(
            missing.is_empty(),
            "iteration={i} seed={x} skipped {missing:?}"
        );
        count += 1
    }
    println!("{count}")
}
