use crate::emit;
include!("absolute_ref.rs");

fn sample(nodes: Vec<Node>, class: Result<&[Attr], ()>, defs: Vec<(&str, Vec<Node>)>) {
    let cx = Lowerer {
        class,
        components: Components {
            defs: defs
                .into_iter()
                .enumerate()
                .map(|(i, (key, view))| {
                    (
                        (key.to_string(), i as u32),
                        Def {
                            component: Component { view },
                        },
                    )
                })
                .collect(),
        },
    };
    let mut names = vec![];
    let mut views = vec![cx.components.defs.len() as u8];
    let mut add = |nodes: &[Node]| {
        let body = input::view(nodes, |attrs| {
            cx.class_rows(attrs)
                .ok()
                .flatten()
                .map(|(_, rows)| rows)
                .unwrap_or_default()
        });
        views.extend(u32::try_from(body.len()).unwrap().to_le_bytes());
        views.extend(body);
    };
    add(&nodes);
    for ((name, _), def) in &cx.components.defs {
        input::field(&mut names, name);
        add(&def.component.view);
    }
    emit(
        "absolute",
        "",
        &views,
        cx.may_hold_absolute(&nodes) as u64,
        &names,
    );
}

pub fn run() {
    let span = Span::point(95, 4);
    let attr = |name: &str, value: Expr| Attr {
        name: name.into(),
        value,
        written: true,
        span,
    };
    let lit = |value: &str| Expr::Str(value.into(), span);
    let el = |tag: &str, attrs: Vec<Attr>, children: Vec<Node>| Node::Element {
        tag: tag.into(),
        attrs,
        children,
        span,
        positional: vec![],
        instance: 0,
    };
    let block = || el("text", vec![], vec![]);
    let slot = || Node::Children { span };
    let use_def = |name: &str, children: Vec<Node>| Node::Use {
        name: name.into(),
        args: vec![],
        children,
        span,
    };
    for tag in [
        "canvas", "text", "list", "image", "scroll", "row", "box", "", "foreign", "é", "Canvas",
    ] {
        sample(vec![el(tag, vec![], vec![])], Ok(&[]), vec![]);
    }
    sample(vec![], Ok(&[]), vec![]);
    sample(vec![slot()], Ok(&[]), vec![]);
    sample(
        vec![block(), el("text", vec![], vec![slot()])],
        Ok(&[]),
        vec![],
    );
    sample(vec![use_def("missing", vec![])], Ok(&[]), vec![]);
    for yes in [false, true] {
        let target = || if yes { slot() } else { block() };
        sample(
            vec![Node::When {
                tag: 0,
                cond: Expr::None(span),
                then: vec![block()],
                otherwise: vec![target()],
                span,
            }],
            Ok(&[]),
            vec![],
        );
        sample(
            vec![use_def("A", vec![target()])],
            Ok(&[]),
            vec![("A", vec![])],
        );
        sample(
            vec![use_def("A", vec![]), use_def("A", vec![])],
            Ok(&[]),
            vec![
                ("B", vec![target()]),
                ("A", vec![use_def("B", vec![])]),
                ("A", vec![slot()]),
            ],
        );
        sample(
            vec![use_def("A", vec![]), use_def("B", vec![])],
            Ok(&[]),
            vec![("A", vec![block()]), ("B", vec![target()])],
        );
        sample(
            vec![use_def("U", vec![])],
            Ok(&[]),
            vec![("U", vec![target()]), ("U", vec![slot()])],
        );
    }
    for name in [
        "position",
        "-exact-exit-animation",
        "-exact-layout-transition",
        "Position",
        "-exact-layout",
        "height",
        ":hover position",
    ] {
        for expr in [
            lit("relative"),
            lit("sticky"),
            lit("static"),
            lit("absolute"),
            lit("fixed"),
            lit("Static"),
            lit(""),
            lit("é"),
            Expr::None(span),
            Expr::Ident("static".into(), span),
        ] {
            let item = attr(name, expr);
            sample(
                vec![el(
                    "text",
                    vec![attr("height", lit("4px")), item.clone()],
                    vec![],
                )],
                Err(()),
                vec![],
            );
            sample(vec![block()], Ok(&[item.clone()]), vec![]);
            sample(
                vec![use_def("X", vec![])],
                Ok(&[]),
                vec![("X", vec![el("text", vec![item], vec![])])],
            );
        }
    }
}
