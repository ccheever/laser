// Run separately from the stock suites. Compare the same published
// values and refusal locations in the original and replaced modules.
use crate::theme::rows::*;
use contract_syntax::{Attr, Expr, Span};
use contract_types::Ty;

#[test]
fn retained_query() {
    let point = |line| Span::at(line, 2, 7, 0);
    let s = point(1);
    let choice = |a, b| Expr::Ternary(Box::new(Expr::Bool(true, s)), Box::new(a), Box::new(b), s);
    let number = Expr::Number(12., s);
    let var = Expr::Ident("x".into(), s);
    let local = Expr::Let {
        name: "x".into(),
        value: Box::new(number.clone()),
        body: Box::new(choice(var.clone(), number.clone())),
        span: s,
    };
    let typing = Typing::new(Default::default(), Default::default());
    assert_eq!(typed(&local, &typing), Some(Ty::Number));
    assert_eq!(typing, typing.clone());
    assert_ne!(typing, typing.pushed(|s| s.push_let("y", 0, Ty::String)));
    assert_eq!(typed(&var, &typing), None);
    assert_eq!(typed(&choice(number.clone(), local), &typing), None);
    assert_eq!(
        typed(&choice(number, Expr::Str("x".into(), s)), &typing),
        Some(Ty::Unknown)
    );

    // Exercise every closed type through the same retained write query
    // in the original module and in its K replacement. Compare the
    // resulting Ty, including each member and all nested parameters.
    use contract_syntax::IdCarrier;
    let types = [
        Ty::Unknown,
        Ty::String,
        Ty::Number,
        Ty::Bool,
        Ty::Unit,
        Ty::Id("Entity".into(), IdCarrier::Number),
        Ty::Id("Entity".into(), IdCarrier::String),
        Ty::Id("Other".into(), IdCarrier::String),
        Ty::TaggedEnum("T".into()),
        Ty::Record("R".into()),
        Ty::Enum(vec!["é".into(), "é".into()]),
        Ty::Enum(vec!["x".into(), "é".into()]),
        Ty::Option(Box::new(Ty::Unknown)),
        Ty::Option(Box::new(Ty::Number)),
        Ty::List(Box::new(Ty::String)),
        Ty::BoundedList(Box::new(Ty::String), 4),
        Ty::BoundedList(Box::new(Ty::String), 9),
        Ty::Action(None),
        Ty::Action(Some(vec![])),
        Ty::Action(Some(vec![Ty::Number, Ty::Unknown])),
        Ty::Action(Some(vec![Ty::Unknown, Ty::String])),
    ];
    let both = choice(var.clone(), Expr::Ident("y".into(), s));
    for left in &types {
        for right in &types {
            let frame = typing.pushed(|scope| {
                scope.push_let("x", 0, left.clone());
                scope.push_let("y", 1, right.clone());
            });
            assert_eq!(
                typed(&both, &frame),
                Some(left.unify(right).unwrap_or(Ty::Unknown))
            );
        }
    }

    let attr = |name: &str, value, span| Attr {
        name: name.into(),
        value,
        span,
        written: true,
    };
    let string = |name: &str, i| Expr::Str(name.into(), point(i));
    let family = attr("font-family", string("body", 1), s);
    assert!(font_row(&family.name));
    let mut attrs = vec![family, attr("color", string("red", 1), s)];
    let fonts = Fonts::of(&Default::default(), &attrs, false, &Default::default()).unwrap();
    let mut file = contract_syntax::parse("style A\n  font-family=\"Old\"\nstyle B\n  font-family=\"New\"\ncomponent App\n  view\n    input\n").unwrap();
    let class = |name: &str| attr("class", Expr::Ident(name.into(), s), s);
    let resolve =
        |file: &contract_syntax::File, a: &[Attr]| Fonts::of(file, a, false, &Default::default());
    let old = resolve(&file, &[class("A")]).unwrap();
    let new = resolve(&file, &[class("B")]).unwrap();
    assert_ne!(old, new);
    assert!(resolve(&file, &[class("missing")]).is_none());
    let paired = resolve(
        &file,
        &[attr("class", choice(class("A").value, class("B").value), s)],
    )
    .unwrap();
    file.styles[1].name = "A".into();
    assert_eq!(resolve(&file, &[class("A")]).unwrap(), new);
    let shadowed = resolve(&file, &[class("A"), attrs[0].clone()]).unwrap();
    assert_eq!(shadowed, fonts);
    let repeated = file.styles[1].attrs[0].clone();
    file.styles[1].attrs.push(repeated);
    let doubled = resolve(&file, &[class("A")]).unwrap();
    assert_ne!(doubled, new);
    file.styles[1].attrs.clear();
    assert_ne!(resolve(&file, &[class("A")]).unwrap(), old);
    let controls = crate::control_roles::Rows::of(&attrs, &[]);
    assert_eq!(controls.all().count(), 2);
    drop(controls);
    let offers = |name: &str, i, value| Said {
        attr: attr(name, value, point(i)),
        fonts: None,
        computed: None,
        within: None,
        element: 0,
        order: i as _,
        index: 0,
    };
    let mut input = vec![
        offers("padding", 10, string("gap", 11)),
        offers("padding", 20, string("gap", 21)),
    ];
    for a in &input {
        assert_eq!(kept(&a.attr), Some(false));
    }
    let rows = grouped(input.clone());
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].places.len(), 2);
    let design = exact_forma::parse("forma t\n\ntheme\n  gap = #333333\n").unwrap();
    let folded = exact_forma::check_design(design.clone(), &crate::theme::vocab()).unwrap();
    let left = Left {
        words: ["gap".to_string()].into_iter().collect(),
        ..Default::default()
    };
    assert!(left.reaches(&["gap"], &folded));
    let first = first_failing(&rows, &["gap"], &design, &folded, &[], &[]).unwrap();
    assert_eq!(first.row.span, point(10));
    let all = check(
        &rows,
        &["gap"],
        &design,
        &folded,
        || exact_forma::parse("forma t\n\ntheme\n  gap = 2px\n").ok(),
        &[],
        &[],
    );
    assert_eq!(all.len(), 2);
    let inputs = vec![
        ("missing".into(), false),
        ("2px".into(), true),
        ("alsoMissing".into(), true),
    ];
    let retried = first_failing(&rows, &["gap"], &design, &folded, &inputs, &[]);
    let refused = check(
        &rows,
        &["gap"],
        &design,
        &folded,
        || exact_forma::parse("forma t\n\ntheme\n  gap = missing\n").ok(),
        &inputs,
        &[],
    );
    assert!(refused.is_empty());
    assert_eq!(retried.as_ref().map(|r| r.row.span), Some(point(10)));
    input.push(offers(
        "padding",
        30,
        choice(string("gap", 31), string("gap", 32)),
    ));
    input.push(Said {
        fonts: Some(fonts),
        ..offers("font-family", 40, attrs.remove(0).value)
    });
    input.push(offers("border", 50, string("gap", 51)));
    input.push(offers("flex", 60, string("gap", 61)));
    input.push(Said {
        computed: Some((Ty::String, typing.clone())),
        ..offers("color", 61, choice(string("gap", 63), var.clone()))
    });
    let extra = grouped(input);
    let family_query = first_failing(&extra, &["body"], &design, &folded, &[], &[]);
    let expanded = first_failing(&extra, &["gap"], &design, &folded, &[], &[]);
    // Two aliases, distinct stack identities and a repeated ancestor.
    // The first folded declaration is the only one with a 400 ceiling.
    let declared = std::sync::Arc::new(Declared::new(
        [("Face", 400u16), ("face", 900u16)]
            .into_iter()
            .enumerate()
            .map(|(i, (key, weight))| {
                (
                    key.to_string(),
                    crate::DeclaredFont {
                        stack: exact_plan::StacksId(i as _),
                        faces: vec![(weight, false)],
                    },
                )
            })
            .collect(),
        vec![],
    ));
    let family = |value| {
        Fonts::of(
            &Default::default(),
            &[attr("font-family", value, s)],
            false,
            &declared,
        )
        .unwrap()
    };
    let own = family(string("fACE", 78));
    let dynamic = family(Expr::Number(12., s));
    let unreadable = family(string(r"Bad\Family", 78));
    let mut font_results = vec![];
    for (i, parents) in [
        vec![],
        vec![own.clone(), own.clone()],
        vec![own.clone(), dynamic],
        vec![own.clone(), unreadable],
    ]
    .into_iter()
    .enumerate()
    {
        let captured = grouped(vec![Said {
            within: Some(std::sync::Arc::new(parents)),
            fonts: Some(own.clone()),
            ..offers("font-weight", 80 + i as u32, string("gap", 79))
        }]);
        font_results.push(check(
            &captured,
            &["gap"],
            &design,
            &folded,
            || exact_forma::parse("forma t\n\ntheme\n  gap = 400\n").ok(),
            &[],
            &[],
        ));
    }
    assert_eq!(
        font_results.iter().map(Vec::len).collect::<Vec<_>>(),
        [1, 1, 1, 0]
    );
    let result = format!(
        "{font_results:?} {retried:?} {refused:?} {family_query:?} {paired:?} {doubled:?} {first:?}\n{all:?}\n{extra:?}\n{expanded:?}"
    );
    std::fs::write(std::env::var("DR_REPLY").unwrap(), result).unwrap();
}
