// The two private visitors are verbatim. The generated trees contain no
// classes. The receiver supplies only their profile and the no-class input.
use contract_lower::Profile;
use contract_syntax::{Node, TemplatePart};
mod overflow;
mod tree;
struct Lowerer<'a> {
    profile: Profile,
    class: Option<&'a str>,
}
impl Lowerer<'_> {
    fn class_rows(&self, attrs: &[Attr]) -> Result<Option<(String, Vec<Attr>)>, LowerError> {
        assert!(self.class.is_none() && !attrs.iter().any(|a| a.name == "class"));
        Ok(None)
    }
}
fn words(bytes: &[u32]) -> String {
    hex(&bytes
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .collect::<Vec<_>>())
}

fn trees() {
    let at = Span::point(1, 1);
    let lit = |s: &str| Expr::Str(s.into(), at);
    let id = || Expr::Ident("r".into(), at);
    let element =
        |name: &str, line: u32, attrs: Vec<(&str, Expr)>, children: Vec<Node>| Node::Element {
            tag: name.into(),
            positional: vec![],
            attrs: packet(&attrs).1,
            children,
            span: Span::point(line, 1),
            instance: 0,
        };
    let leaf = |tag: &str, line: u32| element(tag, line, vec![], vec![]);
    let each = |body| Node::Each {
        tag: 1,
        var: "row".into(),
        index: None,
        list: id(),
        key: id(),
        body,
        span: at,
    };
    let region = |then, otherwise| Node::When {
        tag: 1,
        cond: id(),
        then,
        otherwise,
        span: at,
    };
    let lower = Lowerer {
        profile: Profile::Web,
        class: None,
    };
    let host = |nodes: &[Node]| {
        let trace = tree::tree(nodes, Some(&lower));
        let keys = private::host_transform_recipients(&lower, nodes);
        let selected = keys
            .iter()
            .map(|key| trace.keys.iter().position(|k| k == key).unwrap() as u32)
            .collect::<Vec<_>>();
        println!(
            "host\t{}\t{}\t{}",
            hex(&trace.data),
            words(&trace.rows),
            words(&selected)
        );
    };
    host(&[]);
    let preview = |value| element("view", 4, vec![("contextTarget", value)], vec![]);
    for (panel, attrs) in [
        ("view", vec![]),
        ("dialog", vec![]),
        ("view", vec![("position", id())]),
        ("dialog", vec![("position", lit("relative"))]),
        (
            "view",
            vec![("position", lit("relative")), ("position", lit("absolute"))],
        ),
    ] {
        for target in [id(), lit("test"), lit("other")] {
            let branch = element(
                panel,
                9,
                attrs.clone(),
                vec![
                    leaf("row", 8),
                    each(vec![preview(target)]),
                    leaf("view", 3),
                    leaf("view", 8),
                ],
            );
            let source = element("view", 6, vec![("id", lit("test"))], vec![]);
            let dynamic = element("view", 11, vec![("id", id())], vec![]);
            let wrapper = element("row", 7, vec![], vec![source]);
            let scroll = element("scroll", 1, vec![], vec![wrapper, dynamic]);
            let root = element("view", 14, vec![], vec![scroll, branch, leaf("image", 2)]);
            host(&[root]);
        }
    }
    let duplicate = element(
        "view",
        12,
        vec![("id", lit("test")), ("id", lit("different"))],
        vec![],
    );
    host(&[
        element("scroll", 1, vec![], vec![duplicate]),
        element("dialog", 5, vec![], vec![preview(lit("test"))]),
    ]);
    let source = element("view", 10, vec![("id", lit("test"))], vec![]);
    let scroller = element("view", 1, vec![("overflow-y", lit("scroll"))], vec![source]);
    let opaque = Node::Use {
        name: "X".into(),
        args: vec![],
        children: vec![preview(id())],
        span: at,
    };
    host(&[element(
        "dialog",
        5,
        vec![],
        vec![opaque.clone(), leaf("text", 1)],
    )]);
    host(&[
        scroller,
        element(
            "dialog",
            5,
            vec![],
            vec![region(vec![preview(id())], vec![]), leaf("image", 1)],
        ),
    ]);
    host(&[element(
        "dialog",
        5,
        vec![],
        vec![each(vec![element("view", 2, vec![], vec![preview(id())])])],
    )]);
    let link =
        |tag: &str, parent: &str, items: &[(&str, Expr)], children: &[Node], terminal: bool| {
            let lower = Lowerer {
                profile: if terminal {
                    Profile::Terminal
                } else {
                    Profile::Web
                },
                class: None,
            };
            let (s, mut a) = packet(items);
            for (row, &index) in a.iter_mut().zip(&s.offsets) {
                let span = Span::point(index + 1, 1);
                match &mut row.value {
                    Expr::Str(_, v)
                    | Expr::Ident(_, v)
                    | Expr::Call(_, _, v)
                    | Expr::Template(_, v) => *v = span,
                    _ => unreachable!(),
                }
            }
            let result = lower.link_colour(tag, Some(parent), &a, children);
            let code = if let Some(choice) = result {
                let span = choice.span();
                let offset = if span == Span::default() {
                    s.data.len() as u32
                } else {
                    span.line - 1
                };
                let word = |s: &str| Expr::Str(s.into(), span);
                let kind = if choice == word("LinkText") {
                    1
                } else {
                    let to = a[s.offsets.binary_search(&offset).unwrap()].value.clone();
                    let cond = Expr::Binary(
                        contract_syntax::BinOp::Eq,
                        Box::new(to),
                        Box::new(word("")),
                        span,
                    );
                    assert_eq!(
                        choice,
                        Expr::Ternary(
                            Box::new(cond),
                            Box::new(word("inherit")),
                            Box::new(word("LinkText")),
                            span
                        )
                    );
                    2
                };
                (u64::from(offset) << 32) | kind
            } else {
                0
            };
            let trace = tree::tree(children, None);
            println!(
                "link\t{}\t{}\t{}\t{}\t{}\t{terminal}\t{code}",
                hex(tag.as_bytes()),
                hex(parent.as_bytes()),
                hex(&s.data),
                hex(&trace.data),
                words(&trace.rows)
            );
        };
    for value in [
        lit(""),
        lit("x"),
        id(),
        Expr::Call("path".into(), vec![], at),
        Expr::Call("other".into(), vec![], at),
        Expr::Template(
            vec![TemplatePart::Text("".into()), TemplatePart::Expr(id())],
            at,
        ),
        Expr::Template(vec![TemplatePart::Text("x".into())], at),
    ] {
        let items = [("href", id()), ("href", value)];
        for parent in ["text", "p", "row"] {
            link("text", parent, &items, &[], true);
        }
        link("link", "", &items, &[leaf("text", 2)], false);
    }
    for tag in ["text", "p", "image", "strong", "em", "view", "link"] {
        link(
            "link",
            "",
            &[],
            &[region(vec![leaf(tag, 2)], vec![leaf("text", 3)])],
            false,
        );
    }
    link("link", "", &[], &[leaf("text", 1)], true);
    link(
        "link",
        "",
        &[("role", lit("button"))],
        &[leaf("text", 1)],
        false,
    );
    link("link", "", &[], &[opaque], false);
    let empty_slot = Node::Use {
        name: "X".into(),
        args: vec![],
        children: vec![],
        span: at,
    };
    link("link", "", &[], &[empty_slot], false);
    link("link", "", &[], &[Node::Children { span: at }], false);
    link(
        "link",
        "",
        &[],
        &[element("text", 1, vec![], vec![leaf("view", 2)])],
        false,
    );
    link("link", "", &[], &[], false);
    link("text", "p", &[], &[], false);
}
