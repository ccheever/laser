// Added after all stock tests. The same source and scope were compiled
// through the pinned Rust lowerer to obtain the property rows and JSON.
#[test]
fn lower_adapter_decorations_probe() {
    let source = r#"decoration mark color="red" text-decoration="underline"
component App:
  view:
    textarea aria-label="Comment" decorations=TextDecorations(value="abc", spans=[])
"#;
    let mut file = contract_syntax::parse(source).unwrap();
    file.decoration_scopes
        .insert(0, vec![("alias".to_owned(), "mark".to_owned())]);
    let checked = contract_types::check(&file, crate::tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let plan = crate::lower(&checked, &analysis, None).unwrap();
    let rows: Vec<_> = plan
        .bindings
        .iter()
        .filter(|b| b.kind == exact_plan::BindingKind::Prop && (b.id == 277 || b.id == 278))
        .map(|b| (b.id, b.written))
        .collect();
    assert_eq!(rows, [(277, true), (278, false)]);
    let expected = r#"{"alias":[[75,"red"],[71,"underline"]]}"#;
    assert!(plan.strings.iter().any(|entry| entry == expected));
}

// Obtain the binding flags and both JSON strings from the stock lowerer.
#[test]
fn lower_adapter_atom_form_probe() {
    let source = r#"atom mention prefix="@" role="button"
atom citation link="T3-CitAtIon:" role="link"
component App:
  view:
    text "Hello @A" markup="markdown" atoms="citation mention"
"#;
    let file = contract_syntax::parse(source).unwrap();
    let checked = contract_types::check(&file, crate::tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let plan = crate::lower(&checked, &analysis, None).unwrap();
    let rows: Vec<_> = plan
        .bindings
        .iter()
        .filter(|b| b.kind == exact_plan::BindingKind::Prop && (b.id == 286 || b.id == 287))
        .map(|b| (b.id, b.written))
        .collect();
    assert_eq!(rows, [(286, false), (287, false)]);
    let expected = r#"[{"link":"t3-citation:","name":"citation","role":"link"},{"name":"mention","prefix":"@","role":"button"}]"#;
    assert!(plan.strings.iter().any(|entry| entry == expected));
    assert!(
        plan.strings
            .iter()
            .any(|entry| entry == r#"{"citation":[],"mention":[]}"#)
    );
}

#[test]
fn lower_adapter_atom_style_probe() {
    let source = r#"atom mention prefix="@" role="button" padding-inline="2px" color="red" border="1px solid red"
atom citation link="T3-CitAtIon:" role="link"
component App:
  view:
    text "Hello @A" markup="markdown" atoms="citation mention"
"#;
    let file = contract_syntax::parse(source).unwrap();
    let checked = contract_types::check(&file, crate::tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let plan = crate::lower(&checked, &analysis, None).unwrap();
    let rows: Vec<_> = plan
        .bindings
        .iter()
        .filter(|b| b.kind == exact_plan::BindingKind::Prop && (b.id == 286 || b.id == 287))
        .map(|b| (b.id, b.written))
        .collect();
    assert_eq!(rows, [(286, false), (287, false)]);
    assert!(plan.strings.iter().any(|entry| entry == r#"[{"link":"t3-citation:","name":"citation","role":"link"},{"border":1.0,"name":"mention","padding":"2px","prefix":"@","role":"button"}]"#));
    assert!(plan.strings.iter().any(|entry| entry == r#"{"citation":[],"mention":[[75,"red"],[53,"red"],[54,"red"],[55,"red"],[56,"red"]]}"#));
}

#[test]
fn lower_adapter_atom_faces_probe() {
    let source = r#"atom mention prefix="@" role="button" padding-inline="2px" color="red" border="1px solid red"
atom citation link="T3-CitAtIon:" role="link"
component App:
  view:
    text "Hello @A" markup="markdown" atoms="citation mention" atomFaces=[AtomFace(source="@A",label="A",icon="",title="",color="",backgroundColor="",direction="",ariaLabel="")]
"#;
    let file = contract_syntax::parse(source).unwrap();
    let checked = contract_types::check(&file, crate::tags::style).unwrap();
    let analysis = contract_analyze::check(&checked).unwrap();
    let plan = crate::lower(&checked, &analysis, None).unwrap();
    let rows: Vec<_> = plan
        .bindings
        .iter()
        .filter(|b| b.kind == exact_plan::BindingKind::Prop && (286..=288).contains(&b.id))
        .map(|b| (b.id, b.written))
        .collect();
    assert_eq!(rows, [(286, false), (287, false), (288, true)]);
    assert!(plan.strings.iter().any(|entry| entry == "@A"));
}

#[test]
fn lower_adapter_states_probe() {
    use exact_kernel_style::StyleId;
    for _ in 0..2 {
        assert_eq!(crate::states::row_name(StyleId::TextColor), Some("color"));
        assert_eq!(crate::states::row_name(StyleId::BorderColorLeft), Some("border-left-color"));
        assert_eq!(crate::states::row_name(StyleId::Width), None);
    }
    use sha2::{Digest, Sha256};
    let source = r#"style Tint
  color="gray"
  :disabled
    color="red"
  :checked
    color="blue"
  :hover
    color="green"

component App
  state pressed = "mixed"
  state muted = true
  view
    div class=Tint aria-pressed=pressed aria-selected="true" disabled=muted
      :checked
        color="orange"
        background-color="yellow"
      :focus-visible
        outline="1px solid red"
      :hover
        color="purple"
      :active
        opacity=0.8
      :disabled
        background-color="gray"
"#;
    let file = contract_syntax::parse(source).unwrap();
    for mapped in [false, true] {
        let checked = contract_types::check_all(&file, mapped, crate::tags::style, None).unwrap();
        let analysis = contract_analyze::check(&checked).unwrap();
        let (plan, _) =
            crate::lower_all(&checked, &analysis, None, mapped, crate::Profile::Web, None).unwrap();
        assert_eq!(
            format!("{:x}", Sha256::digest(plan.encode())),
            "eeb638a84c822eee09455ea08036a5813364ee1241d81f722313e6880d527d86"
        );
    }
}

#[test]
fn lower_adapter_style_values_probe() {
    use contract_syntax::{Expr, Span};
    use exact_kernel_style::StyleId::*;
    let at = Span::point(34, 9);
    let border = Expr::Str("3pt SoLiD red".into(), at);
    let rows = crate::style_values("border", &border).unwrap();
    let ids = [
        BorderWidthTop,
        BorderStyleTop,
        BorderColorTop,
        BorderWidthRight,
        BorderStyleRight,
        BorderColorRight,
        BorderWidthBottom,
        BorderStyleBottom,
        BorderColorBottom,
        BorderWidthLeft,
        BorderStyleLeft,
        BorderColorLeft,
    ];
    let components = [
        Expr::Number(4.0, at),
        Expr::Str("solid".into(), at),
        Expr::Str("red".into(), at),
    ];
    assert_eq!(rows.len(), ids.len());
    for (i, (id, value)) in rows.into_iter().enumerate() {
        assert_eq!((id, value), (ids[i], components[i % 3].clone()));
    }
    // Two live subtrees and a third leaf exercise result reuse.
    let nested = |baseline: bool| {
        let leaf = |line: u32| {
            let span = Span::point(line, 5);
            if baseline {
                Expr::Str("baseline".into(), span)
            } else {
                Expr::Number(f64::from(line), span)
            }
        };
        Expr::Ternary(
            Box::new(Expr::Ident("choose".into(), at)),
            Box::new(Expr::Let {
                name: "x".into(),
                value: Box::new(Expr::Number(12., at)),
                body: Box::new(leaf(35)),
                span: at,
            }),
            Box::new(Expr::Match {
                subject: Box::new(Expr::Ident("opt".into(), at)),
                var: "y".into(),
                some: Box::new(leaf(36)),
                none: Box::new(leaf(37)),
                span: at,
            }),
            at,
        )
    };
    for part in 0..2 {
        let result = crate::shorthands::component(&nested(false), "vertical-align", part).unwrap();
        assert_eq!(result, nested(part == 0));
    }
    let invalid = Expr::Str("solid secondary-label".into(), at);
    let hint = crate::style_values("border", &invalid).unwrap_err();
    assert_eq!(hint.id, "lower-css-shorthand");
    assert_eq!(hint.span, at);
    assert_eq!(
        hint.message,
        "write `border=\"solid -exact-secondary-label\"`: a role is spelled `-exact-<role>` (LLP 1081; the roles: `contract vocab color`)"
    );
    let failure = crate::style_values("column-count", &Expr::Number(0.0, at)).unwrap_err();
    assert_eq!(failure.id, "lower-attr-value");
    assert_eq!(failure.span, at);
    assert_eq!(
        failure.message,
        "`column-count` is a positive integer or `auto`"
    );
    let values = crate::style_values("padding", &Expr::Str("1px 2px".into(), at)).unwrap();
    assert_eq!(values.len(), 4);
    assert_eq!(values[0].1, values[2].1);
    assert_eq!(values[1].1, values[3].1);
    assert_ne!(values[0].1, values[1].1);
    let branch = Expr::Ternary(
        Box::new(Expr::Ident("wide".into(), at)),
        Box::new(Expr::Str("1px 2px".into(), at)),
        Box::new(Expr::Str("3px 4px".into(), at)),
        at,
    );
    let other = crate::style_values("padding", &Expr::Str("3px 4px".into(), at)).unwrap();
    let projected = crate::style_values("padding", &branch).unwrap();
    assert_eq!(projected.len(), 4);
    for (i, (row, value)) in projected.iter().enumerate() {
        assert_eq!(*row, values[i].0);
        let Expr::Ternary(cond, yes, no, span) = value else {
            panic!()
        };
        assert_eq!(**cond, Expr::Ident("wide".into(), at));
        assert_eq!(**yes, values[i].1);
        assert_eq!(**no, other[i].1);
        assert_eq!(*span, at);
    }
}

#[test]
fn lower_adapter_class_probe() {
    use contract_syntax::{Attr, Expr, Span};
    let span = Span::point(62, 3);
    let attr = |name: &str, value| Attr {
        name: name.into(),
        span,
        value,
        written: true,
    };
    let ident = |name: &str| Box::new(Expr::Ident(name.into(), span));
    let choice = Expr::Ternary(ident("flag"), ident("Left"), ident("Right"), span);
    let left = [attr("padding", Expr::Str("4px 8px".into(), span))];
    let right = [attr("padding-left", Expr::Number(12., span))];
    let mut registry = crate::lower_index_k::Classes::default();
    registry.store("Right", 2, vec![], left.to_vec());
    registry.store("Left", 1, left.to_vec(), vec![]);
    assert!(registry.has_omissions());
    assert_eq!(registry.omitted("Right").unwrap()[0].name, "padding");
    assert!(registry.omitted("Left").is_none());
    registry.store("Right", 1, right.to_vec(), vec![]);
    assert!(!registry.has_omissions());
    assert!(registry.omitted("Right").is_none());
    assert!(registry.get("right").is_none());
    {
        use crate::lower_index_k::{encode, index, publish};
        use contract_syntax::{Param, StyleDecl};
        let mut declarations = ["Fresh", "Fresh", "Right", "Fresh"].map(|name| StyleDecl {
            name: name.into(),
            base: None,
            params: Vec::new(),
            attrs: Vec::new(),
            reduced_motion: Vec::new(),
            span,
        });
        declarations[0].params.push(Param { name: "p".into(), span, ty: None });
        let (_, bytes) = encode(std::iter::empty(), &declarations);
        let mut cursor = [0; 4];
        for (ordinal, duplicate) in [(1, 0), (2, 1), (3, 1)] {
            let item = index(&registry, &bytes, &mut cursor).unwrap();
            assert_eq!(item, (ordinal, duplicate));
            let style = &declarations[ordinal];
            let (action, error) = publish(style, item.1, 0);
            assert_eq!(action, 1);
            if duplicate == 0 {
                assert!(error.is_none());
            } else {
                let error = error.unwrap();
                assert_eq!(error.id, "lower-style-duplicate");
                assert_eq!(error.span, span);
                assert_eq!(error.message, format!("`style {}` is declared twice", style.name));
            }
            registry.store(&style.name, action, right.to_vec(), Vec::new());
        }
        assert_eq!(index(&registry, &bytes, &mut cursor), None);
    }
    let styles = |name: &str| registry.get(name).map(Vec::as_slice);
    let attrs = [
        attr("class", choice),
        attr("padding-bottom", Expr::Number(7., span)),
    ];
    let (label, rows) = crate::class::rows(&attrs, &styles, &[]).unwrap().unwrap();
    assert_eq!(label, "Left/Right");
    let names = |rows: &[Attr]| rows.iter().map(|a| a.name.clone()).collect::<Vec<_>>();
    assert_eq!(
        names(&rows),
        ["padding-top", "padding-right", "padding-left"]
    );
    let Expr::Ternary(_, _, other, _) = &rows[2].value else {
        panic!()
    };
    assert_eq!(**other, Expr::Number(12., span));
    let sheet = |attrs: &[Attr]| crate::class::scroll_sheet(attrs, &right, span);
    assert_eq!(names(&sheet(&[])), ["padding-right"]);
    let horizontal = attr("overflow-x", Expr::Str("scroll".into(), span));
    assert!(sheet(&[horizontal]).is_empty());
}

#[test]
fn lower_adapter_limits_probe() {
    use crate::keyframes::Limit;
    let mut defs =
        contract_syntax::parse("fn paint() -> string = \"blue\"\nfn other() -> string = \"red\"\n")
            .unwrap()
            .fns;
    defs[1].name = defs[0].name.clone();
    let call = |name: &str| {
        let expr = contract_syntax::Expr::Call(
            name.into(),
            Vec::new(),
            contract_syntax::Span::point(2, 1),
        );
        crate::keyframes::constant(&expr, &defs)
    };
    assert_eq!(call("paint").as_deref(), Some("blue"));
    assert_eq!(call("Paint"), None);
    assert_eq!(call("other"), None);
    let file = contract_syntax::parse(concat!(
        "fn a() -> string = \"a\"\nfn b() -> string = \"b\"\n",
        "fn c() -> string = \"c\"\nfn d() -> string = \"d\"\n",
        "fn e() -> string = \"e\"\nfn repeat() -> string = a() + b() + c() + d() + e() + a()\n",
        "fn cycle() -> string = cycle()\n",
    )).unwrap();
    let seen = std::cell::RefCell::new(Vec::new());
    let lookup = |name: &str| {
        seen.borrow_mut().push(name.to_owned());
        file.fns.iter().find(|f| f.name == name).map(|f| (f, &f.body))
    };
    assert_eq!(
        crate::keyframes::computed_string(&file.fns[5].body, &lookup).as_deref(),
        Some("abcdea")
    );
    assert_eq!(&*seen.borrow(), &["a", "e", "d", "c", "b"]);
    seen.borrow_mut().clear();
    assert_eq!(crate::keyframes::computed_string(&file.fns[6].body, &lookup), None);
    assert_eq!(&*seen.borrow(), &["cycle"]);
    seen.borrow_mut().clear();
    let missing = contract_syntax::parse("fn missed() -> string = m() + m()\n").unwrap();
    assert_eq!(crate::keyframes::computed_string(&missing.fns[0].body, &lookup), None);
    assert_eq!(&*seen.borrow(), &["m"]);
    let body = |name: &str| lookup(name).map(|(_, expr)| expr);
    for (expr, expected) in [
        (&file.fns[5].body, vec!["a", "e", "d", "c", "b"]),
        (&missing.fns[0].body, vec!["m"]),
    ] {
        seen.borrow_mut().clear();
        crate::shorthands::computed_list("padding", expr, &body).unwrap();
        assert_eq!(&*seen.borrow(), &expected);
    }
    // A recursive shorthand exceeds the pinned eight-call search limit.
    // The Rust computed vector for padding rejects it at the outer call.
    seen.borrow_mut().clear();
    let cycle = &file.fns[6].body;
    let error = crate::shorthands::computed_list("padding", cycle, &body).unwrap_err();
    assert_eq!(&*seen.borrow(), &["cycle"]);
    assert_eq!(error.span, cycle.span());
    assert_eq!(error.id, "lower-css-shorthand");
    assert_eq!(
        error.message,
        concat!(
            "`padding` is computed here as a list of values, which no host splits at run time; ",
            "write `padding-top`/`padding-right`/`padding-bottom`/`padding-left` ",
            "(each may be computed), or a literal `padding`",
        ),
    );
    for (limit, label) in [
        (Limit::Visits, "visits"),
        (Limit::Depth, "depth"),
        (Limit::Bytes, "bytes"),
    ] {
        let span = contract_syntax::Span::point(812, 9);
        let text = format!(
            "condition at 812:9 exceeded the SVG fold budget (spent {label}; limits: 4096 visits, 16 active function bodies, {} bytes per string result)",
            exact_plan::strings::MAX_STRING,
        );
        assert_eq!(limit.diagnostic(span), text);
    }
}
