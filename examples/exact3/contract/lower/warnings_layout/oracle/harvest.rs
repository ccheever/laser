use super::{projection::*, *};
use std::io::Write;
fn hex(s: &[u8]) -> String {
    if s.is_empty() {
        return "-".into();
    }
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn save(op: u32, t: Tree, out: &[LowerError]) {
    let mut bytes = Vec::new();
    for e in out {
        let i = IDS.iter().position(|v| *v == e.id).unwrap();
        let s = e.span;
        bytes.extend(
            [
                u32::try_from(e.message.len())
                    .unwrap()
                    .checked_add(24)
                    .unwrap(),
                u32::try_from(i).unwrap(),
                s.line,
                s.col,
                s.end_col,
                s.source_id,
            ]
            .into_iter()
            .flat_map(u32::to_le_bytes),
        );
        bytes.extend(e.message.as_bytes());
    }
    record(op, t, &bytes);
}
fn record(op: u32, t: Tree, bytes: &[u8]) {
    let line = format!("{op}\t{}\t{}\n", hex(&t.finish()), hex(&bytes));
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("WL_CAPTURE").unwrap())
        .unwrap()
        .write_all(line.as_bytes())
        .unwrap();
}
pub(super) fn line(attrs: &[Attr], out: &mut Vec<LowerError>) {
    let before = out.len();
    line_height::multiplier(attrs, out);
    let mut t = Tree::new();
    t.attrs(attrs);
    save(1, t, &out[before..]);
}
#[test]
fn layout_cases() {
    let at = Span::at(5, 2, 9, 17);
    let mut inputs = vec![
        f64::NEG_INFINITY,
        -1.,
        0.,
        4.0_f64.next_down(),
        4.,
        4.0_f64.next_up(),
        4.25,
        f64::MAX,
        f64::INFINITY,
        f64::NAN,
    ];
    let mut seed = 71u32;
    for _ in 0..10 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        inputs.push((seed % 900) as f64 / 100.);
    }
    for text in include!("edits_cases.rs") {
        inputs.push(text.parse().unwrap());
        line(
            &[Attr {
                name: "line-height".into(),
                value: Expr::Str(text.into(), at),
                span: at,
                written: true,
            }],
            &mut vec![],
        );
    }
    for n in inputs {
        line(
            &[Attr {
                name: "line-height".into(),
                value: Expr::Number(n, at),
                span: at,
                written: true,
            }],
            &mut vec![],
        );
    }
    let num = |n| Box::new(Expr::Number(n, Span::point(n as u32, 3)));
    let choice = Expr::Match {
        var: "b".into(),
        subject: num(7.),
        some: num(6.),
        none: num(5.),
        span: at,
    };
    let expr = Expr::Ternary(num(8.), Box::new(choice), num(4.), at);
    let mut attrs = vec![];
    for name in ["line-height", "line-heights", "line-height"] {
        attrs.push(Attr {
            name: name.into(),
            value: expr.clone(),
            span: at,
            written: false,
        });
    }
    line(&attrs, &mut vec![]);
}

pub(super) fn visit(op: u32, view: &[Node], styles: &[StyleDecl], out: &mut Vec<LowerError>) {
    let before = out.len();
    match op {
        2 => width::width_padding(view, styles, out),
        3 => container::flex_on_block(view, styles, out),
        4 => scroll_bound::scroll_grows(view, styles, out),
        12 => transform_drag::check(view, styles, out),
        _ => unreachable!(),
    }
    let mut t = Tree::new();
    if op == 12 {
        // Independent expected source order, used only in the Rust oracle.
        fn order(class: &[Attr], attrs: &[Attr]) -> Vec<Attr> {
            let mut rows = Vec::new();
            let mut ordinals = Vec::new();
            for (i, a) in class
                .iter()
                .enumerate()
                .map(|(i, a)| (attrs.len() + i, a))
                .chain(attrs.iter().enumerate().filter(|(_, a)| a.name != "class"))
            {
                rows.push(a.clone());
                ordinals.extend(u32::try_from(i).unwrap().to_le_bytes());
            }
            record(16, Tree::drag_input(class, attrs), &ordinals);
            rows
        }
        t = Tree::drag(view, styles, order)
    } else {
        t.styles(styles);
        t.view(view);
    }
    save(op, t, &out[before..]);
}
pub(super) fn text(
    view: &[Node],
    styles: &[StyleDecl],
    lowered: &TextStyles,
    out: &mut Vec<LowerError>,
) {
    let before = out.len();
    width::text_px_width(view, styles, lowered, out);
    let mut t = Tree::new();
    t.styles(styles);
    t.nodes(view, Some(lowered));
    save(7, t, &out[before..]);
}
pub(super) fn fixed(route: (&str, &[Attr]), children: &[Node], out: &mut Vec<LowerError>) {
    let mut t = Tree::new();
    t.route(route, children, out);
    let before = out.len();
    fixed_beside::fixed_beside(route, children, out);
    save(5, t, &out[before..]);
}
pub(crate) fn axis(defaults: &[(StyleId, &str)], rows: &[Attr]) -> Option<bool> {
    let value = width::horizontal_flex(defaults, rows);
    record(
        13,
        Tree::axis(defaults, rows),
        &[match value {
            None => 0,
            Some(false) => 1,
            Some(true) => 2,
        }],
    );
    value
}
fn element(tag: &str, attrs: Vec<Attr>, children: Vec<Node>, line: u32) -> Node {
    Node::Element {
        tag: tag.into(),
        attrs,
        children,
        positional: vec![],
        span: Span::at(line, 2, 6, 3),
        instance: 0,
    }
}
fn attr(key: &str, text: &str) -> Attr {
    let span = Span::point(14, 11);
    let value = match text.as_bytes().first() {
        Some(b'@') => Expr::Ident(text[1..].into(), span),
        Some(b'#') => Expr::Number(text[1..].parse().unwrap(), span),
        Some(b'!') => Expr::Bool(text == "!true", span),
        _ => Expr::Str(text.into(), span),
    };
    Attr {
        name: key.into(),
        value,
        span,
        written: true,
    }
}
fn node(tag: &str, args: &[(&str, &str)], children: Vec<Node>, line: u32) -> Node {
    element(
        tag,
        args.iter().map(|(k, v)| attr(k, v)).collect(),
        children,
        line,
    )
}
#[test]
fn view_cases() {
    for mut args in [
        vec![],
        vec![("background-color", "red")],
        vec![("appearance", "auto")],
        vec![("border-width", "#1")],
    ] {
        args.push(("gap", "#1"));
        visit(3, &[node("button", &args, vec![], 1)], &[], &mut vec![]);
    }
    let head = node("header", &[], vec![], 1);
    let list = node("list", &[("flex", "#1")], vec![], 2);
    let tail = node("text", &[("text", "hi")], vec![], 3);
    for mut children in [
        vec![list.clone(), tail.clone()],
        vec![tail.clone(), list.clone()],
        vec![
            list,
            tail.clone(),
            node("list", &[("flex", "#1")], vec![], 4),
        ],
        vec![tail],
    ] {
        fixed(("view", &[]), &children, &mut vec![]);
        children.insert(0, head.clone());
        fixed(("view", &[]), &children, &mut vec![]);
    }
    for mut args in [
        vec![],
        vec![("max-width", "0rem")],
        vec![("max-width", "2rem")],
        vec![("max-width", "1em")],
        vec![("flex", "@x"), ("flex-grow", "#0")],
        vec![("flex", "@x"), ("flex-grow", "#0"), ("flex-basis", "auto")],
    ] {
        args.push(("width", "#40"));
        text(
            &[node(
                "view",
                &args,
                vec![node("text", &[("text", "hi")], vec![], 12)],
                7,
            )],
            &[],
            &TextStyles::new(),
            &mut vec![],
        );
    }
    for padding in [
        "0 1px 0 1px",
        "0 1px 0 1px 0",
        "0 1px 0 1px 0 1px",
        "0 0 0 0",
        "0 0 0 1px",
        "0\u{85}1px",
        "0\u{3000}1px",
        "0\u{200b}1px",
        "0\u{a0}1px",
    ] {
        visit(
            2,
            &[node(
                "column",
                &[("width", "100%"), ("padding", padding)],
                vec![],
                1,
            )],
            &[],
            &mut vec![],
        );
    }
    for border in [
        "1px solid hidden",
        "1px solid none",
        "1px\u{a0}red\nsolid ",
        "1px 1px 1px 1px 1px 1px groove",
        "1px solid red hidden  ",
        "1px SOLID",
    ] {
        visit(
            2,
            &[node(
                "column",
                &[("width", "100%"), ("border", border)],
                vec![],
                1,
            )],
            &[],
            &mut vec![],
        );
    }
    for display in [
        "",
        "flex",
        " FLEX ",
        "block",
        "unset",
        "initial",
        "grid",
        "inline-flex",
        "@dynamic",
    ] {
        for dir in [
            "",
            "row",
            "row-reverse",
            "column",
            "column-reverse",
            "initial",
            "unset",
            "other",
            "@d",
        ] {
            let mut rows = vec![];
            if !display.is_empty() {
                rows.push(attr("display", display))
            }
            if !dir.is_empty() {
                rows.push(attr("flex-direction", dir))
            }
            axis(
                &[
                    (StyleId::Display, "flex"),
                    (StyleId::FlexDirection, "column"),
                ],
                &rows,
            );
        }
    }
    let style = StyleDecl {
        name: "Card".into(),
        base: None,
        params: vec![],
        reduced_motion: vec![],
        attrs: vec![
            attr("width", "100%"),
            attr("gap", "#7"),
            attr("padding", "2px"),
        ],
        span: Span::default(),
    };
    let run = |op, view: &[Node]| visit(op, view, std::slice::from_ref(&style), &mut vec![]);
    for tag in [
        "box", "view", "header", "button", "link", "column", "form", "scroll", "row", "text",
    ] {
        for args in [
            vec![("class", "@Card")],
            vec![("class", "@Other")],
            vec![("class", "Card")],
            vec![
                ("gap", "#1"),
                ("gap", "#2"),
                ("align-items", "start"),
                ("flex-wrap", "wrap"),
            ],
            vec![("grid-auto-flow", "row")],
            vec![("appearance", "none"), ("justify-content", "start")],
            vec![("background", "red"), ("gap", "#2")],
            vec![("appearance", "auto"), ("background", "red"), ("gap", "#2")],
        ] {
            let n = node(tag, &args, vec![], 3);
            run(3, &[n.clone(), n]);
        }
    }
    for value in [
        "auto",
        " AUTO ",
        "initial",
        "2",
        "20px",
        "auto auto",
        "2 40px",
        "@x",
        "unset",
        "bad",
    ] {
        for name in ["columns", "column-count", "column-width", "display"] {
            run(
                3,
                &[node(
                    "view",
                    &[
                        (name, value),
                        ("gap", "#1"),
                        ("row-gap", "#3"),
                        ("column-gap", "#4"),
                        ("justify-content", "end"),
                    ],
                    vec![],
                    2,
                )],
            );
        }
    }
    for (name, values) in [
        (
            "width",
            vec![
                "100%", " 100 %", "100.00%", "99.999%", "#100", "@n", "100px",
            ],
        ),
        (
            "position",
            vec!["static", "absolute", "fixed", "relative", "sticky", "@x"],
        ),
        ("box-sizing", vec!["content-box", "border-box"]),
        ("display", vec!["none", "@x", "block"]),
        (
            "padding",
            vec![
                "#0",
                "#1",
                "0px 0 0 3%",
                "0 1rem 2px",
                "0 0 1",
                "1em",
                "@x",
                "0 0 0 0 2",
            ],
        ),
        ("padding-inline", vec!["0", "1 0", "0 1", "0 0 0", "@x"]),
        (
            "border",
            vec![
                "1px solid red",
                "solid",
                "2px dashed hidden",
                "0.1% double",
                "1px ridge",
                "0 solid",
                "none",
                "2px",
            ],
        ),
    ] {
        for v in values {
            let mut args = vec![("width", "100%")];
            if name != "border" {
                args.push(("padding", "#2"))
            }
            args.push((name, v));
            let n = node("box", &args, vec![], 13);
            run(2, &[n.clone(), n]);
        }
    }
    for tag in [
        "view", "row", "column", "section", "form", "scroll", "header", "button",
    ] {
        for (k, v) in [
            ("display", "flex"),
            ("display", "@x"),
            ("display", "block"),
            ("flex-direction", "column-reverse"),
            ("flex-direction", "row"),
            ("flex-direction", "@x"),
            ("display", "grid"),
        ] {
            run(
                2,
                &[node(
                    tag,
                    &[(k, v)],
                    vec![node("view", &[("class", "@Card")], vec![], 4)],
                    3,
                )],
            );
        }
    }
    for (k, v) in [
        ("flex", "auto"),
        ("flex", "#1"),
        ("flex", "1 0 auto"),
        ("flex", "0 0 0%"),
        ("flex", "@f"),
        ("flex-grow", "#2"),
        ("flex-basis", "auto"),
        ("overflow-y", "hidden"),
        ("overflow", "hidden scroll"),
        ("height", "1px"),
    ] {
        for (wk, wv) in [
            ("min-height", "auto"),
            ("min-height", "#0"),
            ("min-height", "@x"),
            ("height", "auto"),
            ("max-height", "none"),
            ("position", "sticky"),
            ("flex-shrink", "#0"),
            ("overflow", "visible"),
            ("flex", "@x"),
        ] {
            let scroll = node("scroll", &[("flex", "#1"), (k, v)], vec![], 7);
            let wrap = node("column", &[(wk, wv)], vec![scroll], 5);
            run(4, &[node("column", &[("height", "100%")], vec![wrap], 2)]);
        }
    }
    for (k, v) in [
        ("height", "33vh"),
        ("height", "calc(2px)"),
        ("height", "50%"),
        ("max-height", "10 rem"),
        ("position", "fixed"),
        ("navigationKey", "a"),
    ] {
        let scroll = node(
            "view",
            &[("overflow-y", "scroll"), ("flex-grow", "#2")],
            vec![],
            9,
        );
        let a = node("column", &[], vec![scroll.clone(), scroll], 8);
        let b = node("column", &[], vec![a], 7);
        run(
            4,
            &[node(
                "column",
                &[(k, v), ("inset", "0 10% 0 3px")],
                vec![b],
                1,
            )],
        );
    }
    for tag in [
        "view",
        "button",
        "text",
        "input",
        "textarea",
        "svg",
        "foreignObject",
        "dialog",
    ] {
        for (k, v) in [
            ("font-size", "1rem"),
            ("font", "12px Arial"),
            ("font-size", "12px"),
            ("font-size", "1em"),
            ("position", "fixed"),
            ("position", "absolute"),
            ("display", "none"),
            ("width", "2em"),
            ("width", "#0"),
            ("width", "50%"),
            ("min-width", "#60"),
            ("max-width", "12px"),
            ("flex", "#1"),
        ] {
            let child = node("text", &[("text", "hi"), ("width", "20px")], vec![], 12);
            let n = node(tag, &[("width", "#40"), (k, v)], vec![child], 7);
            text(&[n], &[], &TextStyles::new(), &mut vec![]);
        }
    }
    for v in ["#48", "#49", "48px", "48pxpx", "@x"] {
        for tag in ["row", "column", "view", "header"] {
            let list = node("list", &[("flex", "#1")], vec![], 4);
            let side = node("text", &[("width", v)], vec![], 3);
            let when = Node::When {
                tag: 7,
                cond: Expr::Bool(true, Span::default()),
                then: vec![side.clone()],
                otherwise: vec![],
                span: Span::default(),
            };
            for other in [
                side,
                when,
                node("button", &[], vec![], 5),
                node("view", &[("background", "red")], vec![], 6),
            ] {
                let body = node(tag, &[], vec![other.clone(), list.clone(), other], 9);
                fixed(
                    ("view", &[]),
                    &[node("header", &[], vec![], 1), body],
                    &mut vec![],
                );
            }
        }
    }
}

pub(super) fn geo(checked: &Checked<'_>, out: &mut Vec<LowerError>) {
    let before = out.len();
    geometry::unnamed(checked, out);
    save(6, Tree::checked(checked, 6), &out[before..]);
}
pub(super) fn row(checked: &Checked<'_>) -> Vec<LowerError> {
    let out = rows::row_lookup(checked);
    save(8, Tree::checked(checked, 8), &out);
    out
}
pub(super) fn owners(checked: &Checked<'_>, out: &mut Vec<LowerError>) {
    let before = out.len();
    transform::owners(checked, out);
    save(11, Tree::checked(checked, 11), &out[before..]);
}
#[test]
fn checked_cases() {
    let file = contract_syntax::parse(
        r#"type Item = {
  id: number,
}
fn takeRows(xs: Item[]) -> Item[] = xs.slice(0, 1)
fn relay(xs: Item[]) -> Item[] = takeRows(xs)
fn keep(xs: Item[]) -> Item[] = xs
fn indirect(xs: Item[]) -> Item[] = keep(xs)
component App:
  state items: Item[] = [Item(id=1)]
  state other: Item[32] = []
  action refresh:
    items = []
  view:
    text "hi"
"#,
    )
    .unwrap();
    let mut c = contract_types::check(&file, crate::tags::style).unwrap();
    let at = Span::at(5, 2, 6, 8);
    let id = |name: &str| Expr::Ident(name.into(), at);
    for read in ["frame", "measure", "rangeFrame", "Frame", "unknown"] {
        for name in [
            "hero", "Hero", "heor", "heron", "her", "hers", "hé", "", "banner", "absent",
        ] {
            let call = Expr::Call(read.into(), vec![Expr::Str(name.into(), at)], at);
            c.expanded.root.actions[0].body = vec![Stmt::Let {
                name: "x".into(),
                expr: Expr::List(vec![call.clone(), call], at),
                span: at,
            }];
            c.expanded.root.view = vec![node(
                "view",
                &[("id", "hero"), ("testId", "banner")],
                vec![],
                1,
            )];
            geo(&c, &mut vec![]);
            c.expanded
                .root
                .view
                .push(node("view", &[("id", "herx")], vec![], 2));
            geo(&c, &mut vec![]);
            c.expanded
                .root
                .view
                .push(node("view", &[("id", "@x")], vec![], 2));
            geo(&c, &mut vec![]);
        }
    }
    let each = |list: &str, body| Node::Each {
        tag: 3,
        var: "item".into(),
        index: Some("i#123".into()),
        list: id(list),
        key: id("i#123"),
        body,
        span: at,
    };
    for value in [Expr::List(vec![], at), id("items")] {
        let mut a = attr("text", "hi");
        a.value = Expr::Call("slice".into(), vec![value], at);
        c.expanded.root.view = vec![each("items", vec![element("text", vec![a], vec![], 2)])];
        row(&c);
    }
    for call in [
        "filter", "map", "includes", "indexOf", "join", "concat", "slice", "sortBy", "takeRows",
        "relay", "indirect", "unknown",
    ] {
        for list in ["items", "other", "item"] {
            let v = Expr::Call(call.into(), vec![id(list)], at);
            let a = Attr {
                name: "text".into(),
                value: v.clone(),
                span: at,
                written: true,
            };
            let text = element("text", vec![a], vec![], 2);
            c.expanded.root.view = vec![each("items", vec![text.clone(), text.clone()])];
            row(&c);
            c.expanded.root.view = vec![each(
                "items",
                vec![Node::Let {
                    name: "items".into(),
                    value: id("other"),
                    body: vec![text],
                    span: at,
                }],
            )];
            row(&c);
        }
    }
    for tag in ["input", "text", "button", "view"] {
        for name in [
            "color",
            "press",
            "overflow-y",
            "transition-duration",
            "animation",
            "tabindex",
            "-exact-scroll-snap-align",
            "filter-effect",
            ":hover overflow-x",
        ] {
            let n = node(tag, &[(name, "auto")], vec![], 2);
            c.expanded.root.view = vec![each("items", vec![n.clone(), each("other", vec![n])])];
            row(&c);
        }
    }
    for held in [false, true] {
        let mut file =
            contract_syntax::parse("component App:\n  view:\n    text \"hi\"\n").unwrap();
        if held {
            file.styles.push(StyleDecl {
                name: "Card".into(),
                base: None,
                params: vec![],
                reduced_motion: vec![],
                attrs: vec![attr("overflow-y", "hidden")],
                span: at,
            });
        }
        let mut styled = contract_types::check(&file, crate::tags::style).unwrap();
        for value in [
            id("Card"),
            id("Other"),
            Expr::Str("Card".into(), at),
            Expr::Ternary(
                Box::new(id("flag")),
                Box::new(id("Other")),
                Box::new(id("Card")),
                at,
            ),
        ] {
            let class = Attr {
                name: "class".into(),
                value,
                span: at,
                written: true,
            };
            styled.expanded.root.view =
                vec![each("items", vec![element("view", vec![class], vec![], 2)])];
            row(&styled);
        }
    }
    for name in ["doc", "@x", "", "wrong"] {
        let handle = node(
            "view",
            &[
                ("transformDragFor", name),
                ("transformgeometry", "@foo"),
                ("transformrelease", "@bar"),
            ],
            vec![],
            4,
        );
        let target = node("box", &[("id", "doc")], vec![handle], 2);
        let mut b = target.clone();
        if let Node::Element { children, .. } = &mut b {
            if let Node::Element { attrs, .. } = &mut children[0] {
                attrs[0].span = Span::point(22, 4);
            }
        }
        let guard = |cond| Node::When {
            tag: 6,
            cond,
            then: vec![target.clone()],
            otherwise: vec![b.clone()],
            span: at,
        };
        for v in [
            vec![target.clone()],
            vec![target.clone(), b.clone()],
            vec![each("items", vec![target.clone()])],
            vec![guard(id("x"))],
            vec![guard(Expr::Bool(false, at)), target.clone()],
        ] {
            c.expanded.root.view = v;
            owners(&c, &mut vec![]);
        }
    }
}
#[test]
fn drag_cases() {
    let class = StyleDecl {
        name: "Clip".into(),
        base: None,
        params: vec![],
        reduced_motion: vec![],
        attrs: vec![attr("id", "doc"), attr("scale", "#2")],
        span: Span::default(),
    };
    for args in [
        vec![("class", "@Clip"), ("scale", "#1")],
        vec![("class", "@Clip"), (":active scale", "#0"), ("scale", "#2")],
        vec![("class", "@Clip"), ("id", "other")],
        vec![("class", "@Clip"), ("padding", "1 2 3 4 5")],
    ] {
        let handle = node("view", &[("transformDragFor", "doc")], vec![], 3);
        visit(
            12,
            &[node("box", &args, vec![handle], 2)],
            std::slice::from_ref(&class),
            &mut vec![],
        );
    }
    for (name, value) in [
        ("transform", "rotate(25deg) scale(2)"),
        ("transform", "invalid"),
        ("scale", "#0"),
        ("scale", "#2"),
        ("rotate", "#15"),
        ("translate", "20% 5%"),
        ("translate", "1px 3px"),
        ("display", "none"),
        ("width", "100%"),
        ("height", "100%"),
        ("height", "99%"),
        ("padding", "#2"),
        ("border", "2px solid red"),
        ("margin", "#2"),
        ("inset", "#1"),
        ("transform-origin", "left top"),
        ("box-sizing", "border-box"),
        ("disabled", "!true"),
        ("inert", "!true"),
        ("delete", "@x"),
        ("scale", "@x"),
        ("overflow", "hidden"),
        ("class", "@Unknown"),
        ("id", "@n"),
        ("scale", "unset"),
        (":active scale", "#3"),
    ] {
        for tag in ["box", "button"] {
            let handle = node(
                "view",
                &[("transformDragFor", "doc"), ("scale", "#2")],
                vec![],
                3,
            );
            let target = node(
                tag,
                &[("id", "doc"), (name, value)],
                vec![handle.clone(), handle],
                2,
            );
            visit(12, std::slice::from_ref(&target), &[], &mut vec![]);
            let clip = node(tag, &[(name, value)], vec![target], 1);
            visit(12, &[clip], &[], &mut vec![]);
        }
    }
    let at = Span::point(22, 5);
    let file = contract_syntax::parse("component App:\n  view:\n    text \"hi\"\n").unwrap();
    let mut c = contract_types::check(&file, crate::tags::style).unwrap();
    let id = |name: &str| Expr::Ident(name.into(), at);
    let num = |n| Expr::Number(n, at);
    let handle = node(
        "view",
        &[
            ("transformDragFor", "doc"),
            ("transformgeometry", "@foo"),
            ("transformrelease", "@bar"),
        ],
        vec![],
        3,
    );
    let target = node("box", &[("id", "doc")], vec![handle], 2);
    let condition = |cond: Expr| Node::When {
        tag: 8,
        cond,
        then: vec![target.clone()],
        otherwise: vec![],
        span: at,
    };
    for value in [0., 1., -0., 2.] {
        let cond = Expr::Binary(BinOp::Eq, Box::new(id("i")), Box::new(num(value)), at);
        c.expanded.root.view = vec![
            Node::Each {
                tag: 6,
                var: "row".into(),
                index: Some("i".into()),
                key: id("i"),
                list: id("items"),
                body: vec![condition(cond)],
                span: at,
            },
            target.clone(),
        ];
        owners(&c, &mut vec![]);
    }
    for op in [
        BinOp::Eq,
        BinOp::Ne,
        BinOp::Lt,
        BinOp::Le,
        BinOp::Gt,
        BinOp::Ge,
    ] {
        for list in [
            Expr::List(vec![], at),
            Expr::List(vec![num(1.)], at),
            Expr::List(vec![num(1.), num(2.)], at),
            id("items"),
        ] {
            for key in ["i", "row", "state"] {
                let cond = Expr::Binary(op, Box::new(id(key)), Box::new(num(1.)), at);
                c.expanded.root.view = vec![Node::Each {
                    tag: 6,
                    var: "row".into(),
                    index: Some("i".into()),
                    key: id("i"),
                    list: list.clone(),
                    body: vec![condition(cond)],
                    span: at,
                }];
                owners(&c, &mut vec![]);
            }
        }
    }
    for k in ["disabled", "inert", "display", "id"] {
        for v in ["!true", "none", "@dynamic", "doc", "other"] {
            let n = node("box", &[(k, v)], vec![target.clone()], 1);
            c.expanded.root.view = vec![n, target.clone()];
            owners(&c, &mut vec![]);
        }
    }
    for expr in [
        Expr::Bool(false, at),
        id("guard"),
        Expr::Unary(UnOp::Not, Box::new(id("guard")), at),
        Expr::Binary(
            BinOp::And,
            Box::new(id("guard")),
            Box::new(Expr::Bool(false, at)),
            at,
        ),
        Expr::Call("go".into(), vec![], at),
    ] {
        c.expanded.root.view = vec![condition(expr), condition(id("guard"))];
        owners(&c, &mut vec![]);
    }
    // Two handles on one target agree. Adding an independent target
    // makes the first binding observable unless its outer ID can name "doc".
    let mut repeated = target.clone();
    if let Node::Element { children, .. } = &mut repeated {
        let mut other = children[0].clone();
        if let Node::Element { attrs, .. } = &mut other {
            attrs[0].span = Span::point(33, 5);
        }
        children.push(other);
    }
    for op in [BinOp::And, BinOp::Or] {
        for left in [Expr::Bool(false, at), Expr::Bool(true, at), id("active")] {
            for right in [Expr::Bool(false, at), Expr::Bool(true, at), id("other")] {
                let cond = Expr::Binary(op, Box::new(left.clone()), Box::new(right), at);
                c.expanded.root.view = vec![Node::When {
                    tag: 8,
                    cond,
                    then: vec![repeated.clone()],
                    otherwise: vec![],
                    span: at,
                }];
                owners(&c, &mut vec![]);
                c.expanded.root.view.push(target.clone());
                owners(&c, &mut vec![]);
            }
        }
    }
    let template = |a: &str, b: &str, v: &str| {
        Expr::Template(
            vec![
                TemplatePart::Text(a.into()),
                TemplatePart::Expr(id(v)),
                TemplatePart::Text(b.into()),
            ],
            at,
        )
    };
    for (a, b) in [
        ("doc", "end"),
        ("do", "nd"),
        ("d", "z"),
        ("x", "end"),
        ("", ""),
    ] {
        let mut pair = repeated.clone();
        if let Node::Element {
            attrs, children, ..
        } = &mut pair
        {
            attrs[0].value = template("doc", "end", "x");
            for child in children {
                if let Node::Element { attrs, .. } = child {
                    attrs[0].value = template("doc", "end", "x");
                }
            }
        }
        let outer = Attr {
            name: "id".into(),
            value: template(a, b, "y"),
            span: at,
            written: true,
        };
        c.expanded.root.view = vec![element("view", vec![outer], vec![pair], 1), target.clone()];
        owners(&c, &mut vec![]);
    }
    for prefix in ["", "d", "x"] {
        for middle in ["o", "other", "dc", "c", "do", "doc"] {
            for suffix in ["", "c", "z"] {
                let pattern = Expr::Template(
                    vec![
                        TemplatePart::Text(prefix.into()),
                        TemplatePart::Expr(id("x")),
                        TemplatePart::Text(middle.into()),
                        TemplatePart::Expr(id("y")),
                        TemplatePart::Text(suffix.into()),
                    ],
                    at,
                );
                let a = Attr {
                    name: "id".into(),
                    value: pattern,
                    span: at,
                    written: true,
                };
                c.expanded.root.view = vec![element("view", vec![a], vec![repeated.clone()], 1)];
                owners(&c, &mut vec![]);
                c.expanded.root.view.push(target.clone());
                owners(&c, &mut vec![]);
            }
        }
    }
    let nested = Expr::Template(
        vec![
            TemplatePart::Text("x".into()),
            TemplatePart::Expr(id("inner")),
        ],
        at,
    );
    for hole in [
        nested.clone(),
        Expr::Member(Box::new(nested), "name".into(), at),
        id("simple"),
    ] {
        let pattern = Expr::Template(
            vec![TemplatePart::Text("x".into()), TemplatePart::Expr(hole)],
            at,
        );
        let a = Attr {
            name: "id".into(),
            value: pattern,
            span: at,
            written: true,
        };
        c.expanded.root.view = vec![element("view", vec![a], vec![repeated.clone()], 1)];
        owners(&c, &mut vec![]);
        c.expanded.root.view.push(target.clone());
        owners(&c, &mut vec![]);
    }
    for value in [
        Expr::Some(Box::new(Expr::Call("go".into(), vec![], at)), at),
        Expr::None(at),
    ] {
        for arm in [true, false] {
            let some = if arm { vec![repeated.clone()] } else { vec![] };
            let none = if arm { vec![] } else { vec![repeated.clone()] };
            let body = vec![Node::Match {
                tag: 7,
                subject: id("row"),
                some: ("x".into(), some),
                none,
                span: at,
            }];
            c.expanded.root.view = vec![Node::Each {
                tag: 6,
                var: "row".into(),
                index: None,
                key: num(1.),
                list: Expr::List(vec![value.clone()], at),
                body,
                span: at,
            }];
            owners(&c, &mut vec![]);
            c.expanded.root.view.push(target.clone());
            owners(&c, &mut vec![]);
        }
    }
    for part in [
        id("row"),
        num(4.),
        Expr::Bool(true, at),
        Expr::Str("S".into(), at),
    ] {
        let expr = Expr::Template(
            vec![TemplatePart::Text("p-".into()), TemplatePart::Expr(part)],
            at,
        );
        let mut tree = target.clone();
        if let Node::Element {
            attrs, children, ..
        } = &mut tree
        {
            attrs[0].value = expr.clone();
            if let Node::Element { attrs, .. } = &mut children[0] {
                attrs[0].value = expr
            }
        }
        c.expanded.root.view = vec![tree, target.clone()];
        owners(&c, &mut vec![]);
    }
}
#[test]
fn reference_cases() {
    let style = StyleDecl {
        name: "A".into(),
        base: None,
        params: vec![],
        reduced_motion: vec![],
        span: Span::default(),
        attrs: vec![attr("gap", "#7"), attr("width", "50%")],
    };
    for class in ["@A", "@B", "unknown"] {
        let attrs = [
            attr("width", "100%"),
            attr("class", class),
            attr("class", "@A"),
            attr("height", "1em"),
        ];
        let styles = std::slice::from_ref(&style);
        let input: Vec<_> = attrs.iter().collect();
        let (tree, refs) = Tree::refs(&input, styles, "");
        let mut out = vec![];
        let resolved = width::rows(&attrs, styles);
        out.push(resolved.is_some().into());
        for a in resolved.unwrap_or_default() {
            out.extend(
                u32::try_from(refs.iter().position(|v| std::ptr::eq(*v, a)).unwrap())
                    .unwrap()
                    .to_le_bytes(),
            )
        }
        record(14, tree, &out);
        for name in ["class", "height", "gap", "width", "absent"] {
            let (tree, _) = Tree::refs(&input, &[], name);
            let answer = width::last(&input, name).map(|a| {
                u32::try_from(input.iter().position(|v| std::ptr::eq(*v, a)).unwrap())
                    .unwrap()
                    .to_le_bytes()
            });
            record(15, tree, answer.as_ref().map_or(&[], |x| x.as_slice()));
        }
    }
}

pub(super) fn rows<'a>(attrs: &'a [Attr], styles: &'a [StyleDecl]) -> Option<Vec<&'a Attr>> {
    let resolved = width::rows(attrs, styles);
    let (tree, refs) = Tree::refs(&attrs.iter().collect::<Vec<_>>(), styles, "");
    let mut out = vec![u8::from(resolved.is_some())];
    if let Some(attrs) = &resolved {
        for a in attrs {
            let i = refs.iter().position(|v| std::ptr::eq(*v, *a)).unwrap();
            out.extend(u32::try_from(i).unwrap().to_le_bytes());
        }
    }
    record(14, tree, &out);
    resolved
}
pub(super) fn last<'a>(rows: &[&'a Attr], name: &str) -> Option<&'a Attr> {
    let answer = width::last(rows, name);
    let (tree, _) = Tree::refs(rows, &[], name);
    let bytes = answer.map(|a| {
        u32::try_from(rows.iter().rposition(|v| std::ptr::eq(*v, a)).unwrap())
            .unwrap()
            .to_le_bytes()
    });
    record(15, tree, bytes.as_ref().map_or(&[], |x| x.as_slice()));
    answer
}
