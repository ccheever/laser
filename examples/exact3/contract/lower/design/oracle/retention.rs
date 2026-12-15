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
