#[test]
fn design_retention_vectors() {
    use crate::{DeclaredView, StopMode};
    use contract_syntax::Span;
    let file = contract_syntax::parse("component App\n  view\n    text \"hello\"\n").unwrap();
    let root = &file.components[0];
    let design = exact_forma::Design::default();
    let blank = || rows::Typing::new(Default::default(), Default::default());
    for keep in [false, true] {
        for offer in 0..5 {
            for stop in [
                None,
                Some(StopMode::FirstRefusal),
                Some(StopMode::BeforeView),
                Some(StopMode::RetentionOnly),
            ] {
                let mut cx = LowerCx::default();
                cx.keep_design_scan = true;
                let fresh = Arc::new(rows::Declared::default());
                let previous = Arc::new(if offer == 2 {
                    rows::Declared::new(Default::default(), vec![("a".into(), "b".into(), 1, None)])
                } else {
                    rows::Declared::default()
                });
                if offer != 0 {
                    scan(
                        &mut cx,
                        &file,
                        root,
                        &design,
                        &previous,
                        blank,
                        &HashSet::new(),
                        &[],
                    );
                }
                if offer == 3 {
                    cx.declared_views
                        .insert("a".into(), DeclaredView::default());
                }
                let carried = [Attr {
                    name: "color".into(),
                    value: contract_syntax::Expr::Str("ink".into(), Span::default()),
                    span: Span::default(),
                    written: true,
                }];
                cx.keep_design_scan = keep;
                cx.stop = stop;
                cx.left.words.insert("sentinel".into());
                let mut calls = 0;
                scan(
                    &mut cx,
                    &file,
                    root,
                    &design,
                    &fresh,
                    || {
                        calls += 1;
                        blank()
                    },
                    &HashSet::new(),
                    if offer == 4 { &carried } else { &[] },
                );
                let stored = cx.design_scan.as_ref().map_or(0, |s| {
                    if Arc::ptr_eq(&s.declared, &previous) {
                        1
                    } else {
                        2
                    }
                });
                println!(
                    "DESIGN {}",
                    serde_json::json!([
                        "retain",
                        keep,
                        offer,
                        cx.stops_at_refusal(),
                        calls,
                        stored,
                        !cx.left.words.contains("sentinel")
                    ])
                );
            }
        }
    }
}

#[test]
fn design_carried() {
    use contract_syntax::{Expr, Span};
    let file = contract_syntax::parse("component App\n  view\n    text \"hello\"\n").unwrap();
    let root = &file.components[0];
    let d = exact_forma::Design::default();
    let blank = || rows::Typing::new(Default::default(), Default::default());
    let attr = Attr {
        name: "color".into(),
        value: Expr::Str("ink".into(), Span::default()),
        span: Span::point(3, 1),
        written: true,
    };
    for change in 0..6 {
        let mut cx = LowerCx::default();
        cx.keep_design_scan = true;
        let original = Arc::new(rows::Declared::default());
        let current = Arc::new(rows::Declared::default());
        let mut attrs = vec![attr.clone()];
        scan(
            &mut cx,
            &file,
            root,
            &d,
            &original,
            blank,
            &HashSet::new(),
            &attrs,
        );
        match change {
            1 => attrs[0].name = "other".into(),
            2 => attrs[0].span = Span::point(3, 2),
            3 => attrs[0].written = false,
            4 => attrs[0].value = Expr::Str("paper".into(), Span::default()),
            5 => attrs.clear(),
            _ => {}
        }
        scan(
            &mut cx,
            &file,
            root,
            &d,
            &current,
            blank,
            &HashSet::new(),
            &attrs,
        );
        let reused = Arc::ptr_eq(&cx.design_scan.unwrap().declared, &original);
        println!("DESIGN {}", serde_json::json!(["carry", change, reused]));
    }
}

#[test]
fn design_retained_defaults() {
    use serde_json::json;
    let file = contract_syntax::parse("component App\n  view\n    text \"hello\"\n").unwrap();
    let blank = || rows::Typing::new(Default::default(), Default::default());
    let design = exact_forma::Design::default();
    for (a,b) in [
        (json!(-0.0),json!(0.0)),
        (json!(1),json!(1.0)),
        (json!(false),json!(0)),
        (json!([true,null]),json!([null,true])),
        (json!({"a":-1,"b":["é",2]}),json!({"b":["é",2],"a":-1})),
        (json!({"k":[-1,2]}),json!({"k":[-1,3]})),
        (json!(u64::MAX),json!(-1)),
    ] {
        let mut cx = LowerCx::default();
        cx.keep_design_scan = true;
        let prior = Arc::new(rows::Declared::default());
        let current = Arc::new(rows::Declared::default());
        let same = a == b;
        for (declared, value) in [(&prior,a),(&current,b)] {
            cx.declared_views.entry("view".into()).or_default().defaults.insert("prop".into(),value);
            scan(&mut cx,&file,&file.components[0],&design,declared,blank,&HashSet::new(),&[]);
        }
        assert_eq!(Arc::ptr_eq(&cx.design_scan.unwrap().declared,&prior),same);
    }
}
