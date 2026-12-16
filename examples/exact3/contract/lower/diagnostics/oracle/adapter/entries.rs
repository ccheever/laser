// This same fixture runs against the original and the replacement entry points.
use super::*;
use crate::lint;

#[test]
fn entries() {
    let file = contract_syntax::parse("component App\n  view\n    column top=2 inset-block-start=4 mystery=1\ncomponent Spare\n  view\n    text \"spare\" color=\"notacolor\"\n").unwrap();
    let Node::Element { attrs, .. } = &file.components[0].view[0] else {
        panic!()
    };
    assert_eq!(lint::inset_conflict(attrs).unwrap().id, "lower-attr-value");
    let views = Default::default();
    let all = lint::lint(&file);
    assert!(all.iter().any(|e| e.id == "lower-unknown-attr"));
    assert_eq!(all, lint::lint_with_views(&file, &views));
    let unused = lint::lint_unused(&file);
    assert!(unused.iter().any(|e| e.id == "lower-attr-value"));
    assert_eq!(unused, lint::lint_unused_with_views(&file, Some(&views)));

    let file = contract_syntax::parse("component App\n  view\n    text \"label\" color=\"red\"\n")
        .unwrap();
    let c = contract_types::check(&file, crate::tags::style).unwrap();
    let simple = warnings(&c);
    assert!(simple.iter().any(|e| e.id == "lower-colour-one-scheme"));
    let web = LowerError {
        id: "lower-symbol-platform",
        message: "x is blank on web too".into(),
        span: Span::default(),
    };
    let other = LowerError {
        id: "lower-count-plural",
        message: "count".into(),
        span: Span::default(),
    };
    let prior = vec![web.clone(), other.clone(), other.clone()];
    let out = with_text_styles(&Default::default(), &c, &TextStyles::new(), prior);
    assert_eq!(out, [vec![other, web], simple].concat());
}
