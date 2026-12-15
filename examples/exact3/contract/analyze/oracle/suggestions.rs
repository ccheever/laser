use super::{ca::*, hex, Doc};
use contract_syntax::*;
use PropertyValue as V;
fn probe(f: &File, e: &Expanded, ps: &[PropertyDecl]) {
    let mut d = Doc::expanded(f, e);
    d.add_properties(ps);
    let mut out = vec![];
    for check in check_suggestions(e, f, ps) {
        match check {
            SuggestionCheck::Keep => out.push(0),
            SuggestionCheck::Widen(v) => {
                out.push(1);
                for n in v {
                    out.push(1);
                    out.extend(n.as_bytes());
                    out.push(0)
                }
                out.push(0)
            }
            SuggestionCheck::Drop { rule, reason } => {
                out.push(2);
                out.extend(rule.as_bytes());
                out.push(0);
                out.extend(reason.as_bytes());
                out.push(0)
            }
        }
    }
    println!("22:{}:{}", hex(&d.data), hex(&out))
}
fn prop(kind: PropertyKind, form: PropertyForm) -> PropertyDecl {
    let span = Span::point(1, 1);
    PropertyDecl {
        name: "case".into(),
        span,
        kind,
        lines: vec![PropertyLine { form, span }],
    }
}
pub fn cases() {
    let f=parse("component App\n  state mode = \"a\"\n  action go\n    mode = \"b\u{301}\u{200b}\"\n  view\n    text mode\n").unwrap();
    let e=expand(&f).unwrap();
    probe(&f,&e,&[prop(PropertyKind::Always,PropertyForm::Hold{name:"mode".into(),test:PropertyTest::In(vec![V::String("a".into()),V::String("c".into())])})]);

    for (initial, expr) in [
        ("0", "n + 1"),
        ("0", "identity(x)"),
        ("0", "n"),
        ("0", "-1"),
        ("0", "-0"),
        ("0.1", "42"),
        ("0", "performanceNow()"),
        ("0", "floor(performanceNow())"),
        ("0", "[1, 2].length"),
        ("0", "max(0, n)"),
        ("0", "n * 2"),
        ("true", "n == false"),
        ("none", "some(0)"),
        ("\"a\"", "\"hello\""),
        ("0", "true ? 1 : 2"),
        ("0", "x"),
        ("0", "missing"),
        ("0", "n - 1"),
    ] {
        let src=format!("component App\n  state n = {initial}\n  derive mirror = n\n  action write(x: number)\n    n = {expr}\n  view\n    button \"run\" press=write(1)\n");
        let src=if expr.starts_with("identity") {format!("fn identity(a: number) -> number = a\n{src}")} else {src};
        let f = parse(&src).unwrap();
        let e = expand(&f).unwrap();
        let mut ps = vec![];
        for name in ["n", "mirror", "missing"] {
            for test in [
                PropertyTest::Whole,
                PropertyTest::In(vec![
                    V::Number(0.),
                    V::Number(1.),
                    V::Bool(true),
                    V::String("a".into()),
                    V::None,
                ]),
                PropertyTest::Stays(V::Number(1.)),
            ] {
                ps.push(prop(
                    PropertyKind::Always,
                    PropertyForm::Hold {
                        name: name.into(),
                        test,
                    },
                ))
            }
        }
        probe(&f, &e, &ps)
    }
    for body in [
        "n = 1",
        "n = 1\n    m = 2",
        "copyText(\"ok\")",
        "absent()",
        "send saved = keep(1)",
        "other()",
    ] {
        let src=format!("component App\n  state n = 0\n  state m = 0\n  action go\n    {body}\n  action other\n    n = 0\n  view\n    button \"run\" press=go\n");
        let f = parse(&src).unwrap();
        let mut e = expand(&f).unwrap();
        let mut ps = vec![];
        for k in [
            PropertyKind::After("go".into()),
            PropertyKind::Clock,
            PropertyKind::Always,
            PropertyKind::After("missing".into()),
        ] {
            for names in [vec![], vec!["n".into()], vec!["z".into()]] {
                ps.push(prop(k.clone(), PropertyForm::OnlyWrites(names)))
            }
        }
        probe(&f, &e, &ps);
        e.root.actions[0].body.insert(
            0,
            Stmt::Command {
                name: "go".into(),
                args: vec![],
                span: e.root.span,
            },
        );
        probe(&f, &e, &ps)
    }
}
