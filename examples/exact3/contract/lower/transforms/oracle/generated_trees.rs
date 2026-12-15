// Test-only modules installed after the stock suites. Compare the entire
// mutated syntax tree and all errors, including their order and spans.
#[path = "reference_chrome.rs"]
mod reference_chrome;
#[path = "reference_swipe.rs"]
mod reference_swipe;

#[test]
fn generated_trees() {
    use contract_syntax::BinOp;
    let span = Span::default();
    let s = |v: &str| Expr::Str(v.into(), span);
    let id = |v: &str| Expr::Ident(v.into(), span);
    let attr = |name: &str, value| Attr {
        name: name.into(),
        value,
        span,
        written: true,
    };
    let el = |name: &str, attrs, children| Node::Element {
        tag: name.into(),
        attrs,
        children,
        span,
        positional: vec![],
        instance: 1,
    };
    let files: Vec<_> = ["true", "false", "visible"].iter().map(|tab| {
        contract_syntax::parse(&format!("routes nav\n  page \"/\" Page\n\ncomponent Page:\n  chrome:\n    title = \"Hello\"\n    scroll-edge = primary\n    tab-bar = {tab}\n  view:\n    text(\"hi\")\n")).unwrap()
    }).collect();
    let mut seed = 0xb9a7_3d18u32;
    let mut counts = [0usize; 3];
    let mut errors = [0usize; 3];
    for i in 0..8192 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let bit = |b: u32| (seed >> b) & 1 != 0;
        let item = format!("item-{i}");
        let mut attrs = vec![];
        if bit(0) {
            attrs.push(attr("id", s(&item)));
        }
        if bit(1) {
            attrs.push(attr("delete", id("remove")));
        }
        if bit(2) {
            attrs.push(attr("disabled", Expr::Bool(bit(3), span)));
        }
        if bit(4) {
            attrs.push(attr("testId", if bit(5) { s(&item) } else { id("key") }));
        }
        if bit(6) {
            attrs.push(attr("aria-label", s("name")));
        }
        if bit(7) {
            attrs.push(attr("display", s("none")));
        }
        let text = Node::Element {
            tag: "text".into(),
            positional: vec![if bit(8) { s(&item) } else { id("v") }],
            attrs: vec![],
            children: vec![],
            span,
            instance: 2,
        };
        let row = el(
            if bit(9) { "row" } else { "button" },
            attrs,
            if bit(10) { vec![text] } else { vec![] },
        );
        let mut children = vec![row];
        if bit(11) {
            children.push(el("row", vec![attr("delete", id("other"))], vec![]));
        }
        let list = vec![el(
            if bit(12) { "list" } else { "column" },
            vec![],
            children.clone(),
        )];
        let swipe = crate::swipe_rows::unplaced(&list, &[]);
        let expected = reference_swipe::unplaced(&list, &[]);
        let result = (
            swipe,
            crate::swipe_rows::cells(&children),
            crate::swipe_rows::expand_row_deletes(&list, &[]),
        );
        let want = (
            expected,
            reference_swipe::cells(&children),
            reference_swipe::expand_row_deletes(&list, &[]),
        );
        assert_eq!(
            format!("{result:?}"),
            format!("{want:?}"),
            "swipe {i} {list:?}"
        );
        counts[0] += 1;
        errors[0] += usize::from(!want.0.is_empty());

        let mut merge = vec![attr(
            "a11y-merge",
            if bit(13) {
                Expr::Bool(true, span)
            } else {
                Expr::Bool(bit(14), span)
            },
        )];
        if bit(15) {
            merge.push(attr("aria-label", s("duplicate")));
        }
        let mut a = vec![el("column", merge, children)];
        let mut b = a.clone();
        assert_eq!(
            crate::a11y_merge::needs_pass(&a),
            reference_a11y::needs_pass(&b)
        );
        let got = crate::a11y_merge::lower_a11y_merge(&mut a);
        let want = reference_a11y::lower_a11y_merge(&mut b);
        assert_eq!(
            format!("{a:?} {got:?}"),
            format!("{b:?} {want:?}"),
            "a11y {i} {seed}"
        );
        counts[1] += 1;
        errors[1] += usize::from(want.is_err());

        let file = &files[i % files.len()];
        assert_eq!(
            crate::chrome::needs_pass(file),
            reference_chrome::needs_pass(file)
        );
        let mut props = vec![];
        if bit(16) {
            props.push(attr("id", s(&item)));
        }
        if bit(17) {
            props.push(attr(
                "overflow-y",
                s(if bit(18) { "hidden" } else { "auto" }),
            ));
        }
        let mut nodes = vec![el(if bit(19) { "scroll" } else { "list" }, props, list)];
        if bit(20) {
            nodes.push(el("scroll", vec![], vec![]));
        }
        if bit(21) {
            nodes = vec![el("column", vec![], nodes)];
        }
        let member = Expr::Member(Box::new(id("e")), "name".into(), span);
        let cond = Expr::Binary(
            BinOp::Eq,
            Box::new(member),
            Box::new(s(if bit(22) { "page" } else { "other" })),
            span,
        );
        let arm = Node::When {
            tag: 2,
            cond,
            then: nodes,
            otherwise: vec![],
            span,
        };
        let mut a = vec![Node::Each {
            tag: 1,
            var: "e".into(),
            index: None,
            list: Expr::Call("stack".into(), vec![id("nav")], span),
            key: id("e"),
            body: vec![arm],
            span,
        }];
        if bit(23) {
            let display = if bit(24) { s("grid") } else { id("vis") };
            let mut tab = el(
                "row",
                vec![attr("role", s("tablist")), attr("display", display)],
                vec![],
            );
            if let Node::Element { instance, .. } = &mut tab {
                *instance = 0;
            }
            a.push(tab);
        }
        let mut b = a.clone();
        let got = crate::chrome::lower_chrome(&mut a, file);
        let want = reference_chrome::lower_chrome(&mut b, file);
        assert_eq!(
            format!("{a:?} {got:?}"),
            format!("{b:?} {want:?}"),
            "chrome {i} {seed}"
        );
        counts[2] += 1;
        errors[2] += usize::from(want.is_err());
    }
    let mut summary = String::new();
    for (i, name) in ["swipe_rows", "a11y_merge", "chrome"].iter().enumerate() {
        assert!(
            errors[i] > 0 && errors[i] < counts[i],
            "{name} {errors:?} {counts:?}"
        );
        summary.push_str(&format!("{name} {} {}\n", counts[i], errors[i]));
    }
    std::fs::write(std::env::var("TRANSFORM_TREES").unwrap(), summary).unwrap();
}
