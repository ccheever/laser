use super::*;
use std::io::Write;

pub(crate) fn record(op: u32, input: &[u8], reply: &[u8]) {
    fn hex(bytes: &[u8]) -> String {
        bytes.iter().map(|b| format!("{b:02x}")).collect()
    }
    let s = format!("{op}\t{}\t{}\n", hex(input), hex(reply));
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("CD_CAPTURE").unwrap())
        .unwrap()
        .write_all(s.as_bytes())
        .unwrap();
}

#[test]
fn harvest_authoring() {
    for bad in include!("events.rs") {
        let src = format!(include!("fixture.rs"), bad = bad);
        let file = contract_syntax::parse(&src).unwrap();
        let checked = contract_types::check(&file, crate::tags::style).unwrap();
        let analysis = contract_analyze::check(&checked).unwrap();
        let e = crate::lower(&checked, &analysis, None).unwrap_err();
        let Node::Element { tag, .. } = &file.components[0].view[0] else {
            panic!()
        };
        let mut d = u32::try_from(tag.len()).unwrap().to_le_bytes().to_vec();
        d.extend(tag.as_bytes());
        d.extend(bad.as_bytes());
        assert_eq!(crate::diagnostics_rows::call(1, &d), response(&e));
        record(1, &d, format!("{}\0{}", e.id, e.message).as_bytes());
    }
}

use crate::diagnostics_rows::{Tree, attribute, pair};
fn response(e: &LowerError) -> Vec<u8> {
    format!("{}\0{}", e.id, e.message).into_bytes()
}
fn attr(name: &str, text: Option<&str>, i: u32) -> Attr {
    let span = Span::at(1, i, i + 1, 7);
    Attr {
        name: name.into(),
        value: text.map_or_else(|| Expr::None(span), |s| Expr::Str(s.into(), span)),
        span,
        written: true,
    }
}
#[test]
fn repairs() {
    for tag in [
        "div", "textPath", "feImage", "mesh", "animate", "veiw", "tezt", "你好", "", "box",
        "unknown",
    ] {
        assert_eq!(
            crate::cd_lint::unknown_tag(tag, Span::default()),
            unknown_tag(tag, Span::default())
        );
        record(
            3,
            tag.as_bytes(),
            &response(&unknown_tag(tag, Span::default())),
        );
    }
    let names = "column-span page-break-before page-break-after page-break-inside paddingHorizontal paddingVertical marginHorizontal marginVertical shadowColor shadowOpacity shadowRadius shadowOffset elevation selectable inset-inline inset-block padding-y padding-x margin-y margin-x padding-block-start padding-block-end padding-inline-start padding-inline-end margin-block-start margin-block-end margin-inline-start margin-inline-end writing-mode contain-intrinsic-size contain-intrinsic-width contain-intrinsic-inline-size contain-intrinsic-block-size border-collapse word-break list-style list-style-any";
    for name in names.split_whitespace().chain("click change onChange onInput onClick background --v placeholder-color -exact-placeholder-color placeholderColor placeholderTextColor open -exact-press-foo -exact-press-scale -exact-press-color -exact-press-background-color allowsPictureInPicturePlayback entersFullScreenWhenPlaybackBegins pointercancel touchcancel lostpointercapture animationstart animationiteration animationend animationcancel transitionend className style style-width style-height aria-atomic aria-labl aria-zzyzx colro unknown zz".split_whitespace()).chain(["::placeholder margin","--",""]){
        let a=attr(name,None,0);
        assert_eq!(crate::cd_lint::unknown_attr("dialog",&a), unknown_attr("dialog",&a));
        record(2,&attribute("dialog",&a,None),&response(&unknown_attr("dialog",&a)));
        if names.split_whitespace().any(|n|name==n)||name=="zz" {
            assert_eq!(crate::cd_lint::css_hint(name),css_hint(name));
            assert_eq!(crate::cd_lint::fragmentation(name).as_deref(),fragmentation(name));
            assert_eq!(crate::cd_lint::react_native(name).as_deref(),react_native(name));
            record(4,name.as_bytes(),css_hint(name).unwrap_or_default().as_bytes());
            record(5,name.as_bytes(),fragmentation(name).unwrap_or_default().as_bytes());
            record(6,name.as_bytes(),react_native(name).unwrap_or_default().as_bytes());
        }
    }
    for (name, target) in [
        ("a", "press"),
        ("b", "input"),
        ("c", "change"),
        ("background", "background-color"),
        ("-exact-press-color", ":active color"),
        ("old", ":active :active scale"),
        ("new", "test"),
        ("", ""),
    ] {
        let a = attr(name, Some("v"), 1);
        assert_eq!(
            crate::cd_lint::attr_refusal("b", &a, Some(target)),
            attr_refusal("b", &a, Some(target))
        );
        assert_eq!(
            crate::cd_lint::active_migration_hint(name, target),
            active_migration_hint(name, target)
        );
        record(
            2,
            &attribute("b", &a, Some(Some(target))),
            &response(&attr_refusal("b", &a, Some(target))),
        );
        record(
            7,
            &pair(name, target),
            active_migration_hint(name, target).as_bytes(),
        );
    }
    for text in ["var(--exact-safe-area-inset-top)", "var(--unknown)", ""] {
        let a = attr("--x", Some(text), 0);
        record(
            2,
            &attribute("v", &a, Some(None)),
            &response(&attr_refusal("v", &a, None)),
        );
    }
}
#[test]
fn css() {
    for text in [
        "",
        "none",
        "if",
        "-_hello",
        " x ",
        "x-",
        "--a",
        "-",
        "_9",
        "p-1",
        "a--b",
        "é",
        "a:b;z:;--x:3;invalid",
        "padding: 8px; color: red",
        "font-family: \"A; B\"; url: url(data:;base64,…)",
        "n: 'a\\';b'; p: 2",
        "opacity: .5 ! important ; z: 1. ; color: blue !important",
        "x:1.2.3; y: 1  2; z:\u{2002}a\tb\u{7f}\u{9f}\0",
        "column-count:1;column-rule-width:2",
        "columns:0",
        "columns:1",
        "columns:65535",
        "columns:65536",
        "columns:2.0",
        "a:1;a:2",
        "border:1;border-top:0",
        "padding-left:1;padding-inline:0",
        "animation-name:a;animation-delay:2",
        "color:\n red ;margin: 2",
        "a:1);b:(3;",
        "a:1!important;_b:123.4",
        "z: !important",
    ] {
        style(text)
    }
    for (a, b) in [
        ("font", "line-height"),
        ("inset", "top"),
        ("gap", "row-gap"),
        ("columns", "column-count"),
        ("flex-flow", "flex-wrap"),
        ("place-items", "align-items"),
        ("place-content", "justify-content"),
        ("place-self", "align-self"),
        ("grid-area", "grid-row-start"),
        ("border-radius", "border-bottom-right-radius"),
        ("margin-left", "margin-block"),
        ("padding-inline", "padding-top"),
        ("border-left", "border-color"),
    ] {
        style(&format!("{a}:1;{b}:2"));
        style(&format!("{b}:2;{a}:1"));
    }
    let mut seed = 0x5abcd123u32;
    for _ in 0..32 {
        let mut s = String::from("a:");
        for _ in 0..22 {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            s.push(b"a(;):123\\-_ '!\" ."[(seed as usize >> 16) % 16] as char);
        }
        style(&s);
    }
}
fn style(text: &str) {
    let a = attr("style", Some(text), 0);
    record(
        2,
        &attribute("view", &a, None),
        &response(&unknown_attr("view", &a)),
    );
}
#[test]
fn edges() {
    for a in [
        "inset-block-start",
        "inset-block-end",
        "inset-inline-start",
        "inset-inline-end",
        "padding-inline",
        "padding-block",
        "margin-inline",
        "margin-block",
        "inset-bad",
    ] {
        for b in [
            "left",
            "right",
            "top",
            "bottom",
            "inset",
            "padding",
            "padding-left",
            "padding-right",
            "padding-top",
            "padding-bottom",
            "margin",
            "margin-top",
            "margin-bottom",
            "margin-left",
            "margin-right",
        ] {
            let mut list = [
                attr(b, None, 1),
                attr(a, None, 2),
                attr("padding-block", None, 3),
            ];
            for mask in [3, 0, 1, 2, 7] {
                for (i, x) in list.iter_mut().enumerate() {
                    x.written = mask & (1 << i) != 0;
                }
                assert_eq!(crate::cd_lint::inset_conflict(&list), inset_conflict(&list));
                let mut answer = vec![];
                if let Some(e) = inset_conflict(&list) {
                    answer.extend(e.span.col.to_le_bytes());
                    answer.extend(response(&e));
                }
                record(8, &Tree::inset(&list), &answer);
            }
        }
    }
}

fn file(src: &str) -> File {
    let f = contract_syntax::parse(src).unwrap_or_else(|e| panic!("{src:?} {e:?}"));
    let views = Default::default();
    assert_eq!(crate::cd_lint::lint(&f), lint(&f), "{src}");
    assert_eq!(crate::cd_lint::lint_unused(&f), lint_unused(&f), "{src}");
    assert_eq!(
        crate::cd_lint::lint_with_views(&f, &views),
        lint_with_views(&f, &views)
    );
    assert_eq!(
        crate::cd_lint::lint_unused_with_views(&f, Some(&views)),
        lint_unused_with_views(&f, Some(&views))
    );
    f
}
#[test]
fn lint_cases() {
    for s in [
        "button \"a\" click=go",
        "column margin-x=8",
        "div x=\"1\"",
        "column a11y-merge=1",
        "text \"x\" color=\"notacolor\"",
        "column flex=\"none\"",
        "column flex=\"x\"",
        "column border=\"bad\"",
        "column style=\"a:b\"",
        "column font-family=\"abc\"",
        "column padding=\"bad\"",
        "column gesture=1",
        "column data-id=1",
    ] {
        file(&format!("component App:\n  view:\n    {s}\n"));
    }
    for count in [0, 1, 19, 20, 21] {
        file(&format!(
            "component App:\n  view:\n    text \"root\"\ncomponent Spare:\n  view:\n{}    text \"x\" color=\"notacolor\"\n",
            "    column zz=1\n".repeat(count)
        ));
    }
    file(
        "component App:\n  view:\n    Other()\ncomponent Other:\n  view:\n    text \"x\" color=\"notacolor\"\n",
    );
    file(
        "component App:\n  view:\n    text \"root\"\ncomponent Spare:\n  derive choice = true ? \"bad\" : \"good\"\n  view:\n    column border=choice\n",
    );
}
#[test]
fn computed_rename() {
    let a = attr("old", None, 0);
    record(
        2,
        &attribute("view", &a, Some(Some("new"))),
        &response(&attr_refusal("view", &a, Some("new"))),
    );
}
#[test]
fn arm_budget() {
    for count in [1, 63, 64, 65] {
        let mut s = "component App:\n  view:\n    text \"root\"\ncomponent Spare:\n".to_string();
        for j in 0..count {
            s += &format!("  derive a{j} = a{}\n", j + 1)
        }
        s += "  view:\n    column border=a0\n";
        file(&s);
    }
    for body in [
        "font=\"16px sans-serif\"",
        "font=\"not a font\"",
        "padding=unknown",
        "border=\"1px solid red\"",
        "margin=\"5px 6px\"",
        "padding=\"calc(1px + 2px)\"",
    ] {
        file(&format!("component App:\n  view:\n    column {body}\n"));
    }
    file(
        "component App:\n  view:\n    text \"x\"\ncomponent Spare:\n  derive choice = \"bad\"\n  view:\n    for choice in [3] key=choice:\n      column border=choice\n",
    );
}

#[test]
fn imports_and_elided_arms() {
    file(
        "use dismiss as pick from \"@exact/keyboard\"\ncomponent App\n  view\n    column pick=3 mystery=1\n",
    );
    for arms in [
        "flag ? shade : \"bad\"",
        "flag ? \"bad\" : shade",
        "flag ? shade : shade",
    ] {
        file(&format!(
            "component App\n  view\n    text \"root\"\ncomponent Spare\n  props\n    shade: string\n  view\n    column border={arms}\n"
        ));
    }
}

#[test]
fn gap_overlap() {
    for s in ["gap:2;row-gap:1", "column-gap:5;gap:4", "gap:2;column:3"] {
        let a = attr("style", Some(s), 0);
        record(
            2,
            &attribute("view", &a, None),
            &response(&unknown_attr("view", &a)),
        );
    }
}

#[test]
fn match_arms() {
    for (yes, no) in [
        ("shade", "\"bad\""),
        ("\"bad\"", "shade"),
        ("shade", "shade"),
        ("x", "\"1px solid red\""),
        ("\"2px solid red\"", "\"bad\""),
    ] {
        file(&format!(
            "component App\n  view\n    text \"root\"\ncomponent Spare\n  props\n    shade: string\n  view\n    column border=(match some(1) {{ case some(x) => {yes}, case none => {no} }})\n"
        ));
    }
}

#[test]
fn close_parenthesis_and_column_saturation() {
    for s in [
        "top:calc(\n1; 0);line-height: ",
        "top:calc((1; 0));line-height: 3",
        "top:calc(1; 0;line-height: 3",
        "top:calc(1; 0));line-height: 3",
        "columns:65534",
        "columns:65535",
        "columns:65536",
        "columns:4294967295",
        "columns:4294967296",
        "columns:99999999999999999999",
    ] {
        style(s)
    }
    style(&format!("columns:{}", "9".repeat(400)));
}

#[test]
fn view_catalog() {
    let source = "component App\n  view\n    exact-camera color=\"notacolor\"\ncomponent Spare\n  view\n    exact-camera width=\"bad\"\n";
    let f = file(source);
    let mut view = crate::DeclaredView::default();
    view.props.insert("color".into(), "string".into());
    view.props.insert("width".into(), "string".into());
    let views = std::collections::BTreeMap::from([("exact-camera".to_string(), view)]);
    assert_ne!(lint(&f), lint_with_views(&f, &views));
    assert_ne!(lint_unused(&f), lint_unused_with_views(&f, Some(&views)));
    assert_eq!(
        crate::cd_lint::lint_with_views(&f, &views),
        lint_with_views(&f, &views)
    );
    assert_eq!(
        crate::cd_lint::lint_unused_with_views(&f, Some(&views)),
        lint_unused_with_views(&f, Some(&views))
    );
    // Keep the catalogue populated when the K mode ignores it.
    assert_eq!(crate::cd_lint::run(9, &f, Some(&views)), lint(&f));
    assert_eq!(crate::cd_lint::run(11, &f, Some(&views)), lint_unused(&f));
}
