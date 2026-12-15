use crate::{Shapes, Ty, TypeError};
use contract_syntax::{Expr, Span};
use std::fmt::Write;

fn hex(s: &[u8]) -> String {
    let mut text = String::new();
    for x in s {
        write!(text, "{x:02x}").unwrap();
    }
    text
}
pub(crate) fn record(
    op: &str,
    p: &[u32],
    a: &str,
    b: &str,
    c: &str,
    d: &str,
    code: u32,
    output: &[u8],
) {
    let words = p.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
    println!(
        "{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}!",
        op,
        hex(&words),
        hex(a.as_bytes()),
        hex(b.as_bytes()),
        hex(c.as_bytes()),
        hex(d.as_bytes()),
        code,
        hex(output)
    )
}

pub(crate) fn site(i: u32) -> Span {
    Span::at(i, 1, i + 1, i % 3)
}
use crate::ho_input as io;
fn field(dst: &mut Vec<u8>, s: &str) {
    dst.extend((s.len() as u32).to_le_bytes());
    dst.extend(s.as_bytes())
}
fn parse(s: &str) {
    let info = crate::HoleInfo::from_message(s);
    let mut out = vec![];
    if let Some(x) = &info {
        field(&mut out, &x.context);
        field(&mut out, &x.expected);
        for c in &x.candidates {
            field(&mut out, c)
        }
        out.extend(u32::MAX.to_le_bytes());
        for (n, t) in &x.in_scope {
            field(&mut out, n);
            field(&mut out, t)
        }
    }
    record("parse", &[], s, "", "", "", info.is_some() as u32, &out)
}
fn messages() {
    for context in ["", "state x", "☃", "a): expected `b", "$a\t\u{0}"] {
        for expected in ["", "number", "option<action(x, y)>", "a`; candidates: [b"] {
            for n in 0..=3 {
                let x = crate::HoleInfo {
                    context: context.into(),
                    expected: expected.into(),
                    candidates: ["", "a", "two, words"][..n]
                        .iter()
                        .map(|s| s.to_string())
                        .collect(),
                    in_scope: [
                        ("state", "string"),
                        ("a", "action(number, string)"),
                        ("é", "<U,V>"),
                    ][..(3 - n)]
                        .iter()
                        .map(|(a, b)| (a.to_string(), b.to_string()))
                        .collect(),
                };
                let t = io::message(&x.candidates, &x.in_scope);
                let msg = x.format_message();
                record(
                    "format",
                    &t.p,
                    context,
                    expected,
                    &t.a,
                    "",
                    0,
                    msg.as_bytes(),
                );
                parse(&msg);
                if n == 0 && expected == "number" && context == "state x" {
                    for (i, _) in msg.char_indices() {
                        parse(&msg[..i])
                    }
                }
            }
        }
    }
    for cand in ["", "(none)", " ", ", ", ", a, b, ", "a,b", "(none), x"] {
        for scope in [
            "",
            "(none)",
            ",",
            "bad, x: a: b, y: z,",
            "a: (a,b),b: [a,b], c: <a,b>",
            "a: ), b: ], c: >, z: 2",
            "a: \"(x,y\", b: \"y, y\", c: a",
            "λ: α,\u{2000}\tβ: \u{a0}τ\u{3000}, δ: z\n",
            "a: [t, b: y",
            "a: \", b: y",
            ", : , ,: n,x: ,",
            "a: >[x), b: <z], c: c",
            "a: a,b: b,c: c, d: \"a,b\", e: b",
        ] {
            parse(&format!(
                "typed hole `?` (): expected ``; candidates: [{cand}]; in scope: {scope}"
            ))
        }
    }
}
pub fn run() {
    messages();
    crate::vnext::verify_cases();
    crate::holes::site_cases();
    crate::holes::expect_cases();
    diagnostic_cases();
    crate::holes::scope_cases();
}
fn diagnostic_cases() {
    use crate::{HoleInfo, Sink, Types};
    let mut f = contract_syntax::parse(
        "component App:\n  state x: number = 1\n  view:\n    text(\"ok\")\n",
    )
    .unwrap();
    let types = Types::default();
    let mut ex = contract_syntax::expand(&f).unwrap();
    let info = |i: usize| HoleInfo {
        context: i.to_string(),
        expected: "any".into(),
        in_scope: vec![],
        candidates: vec![],
    };
    let sites = [
        site(2),
        site(1),
        site(3),
        Span::at(1, 1, 2, 7),
        Span::at(1, 1, 3, 0),
        Span::at(1, 2, 2, 0),
        Span::at(u32::MAX, 0, 0, 0),
    ];
    for i in 0..=sites.len() {
        for j in 0..=sites.len() {
            let visited = &sites[..i];
            let inputs: Vec<_> = sites[..j]
                .iter()
                .rev()
                .chain(sites[..j].iter())
                .copied()
                .collect();
            let mut s = Sink::default();
            for (k, &sp) in visited.iter().enumerate() {
                s.holes.insert(sp, info(k));
            }
            crate::holes::collect_and_report(&f, &types, &ex, &inputs, &mut s);
            let mut out = vec![];
            for err in &s.errors {
                assert_eq!(err.id, "type-hole");
                let ctx = &s.holes[&err.span].context;
                let index = ctx
                    .parse::<usize>()
                    .unwrap_or_else(|_| i + inputs.iter().position(|&sp| sp == err.span).unwrap());
                out.extend((index as u32).to_le_bytes());
            }
            record(
                "publish",
                &io::publication(visited, &inputs),
                "",
                "",
                "",
                "",
                0,
                &out,
            );
        }
    }
    f.components[0].states[0].span = site(7);
    f.components[0].states[0].expr =
        Expr::List(vec![Expr::Hole(site(9)), Expr::Hole(site(2))], site(8));
    ex.root.states[0].span = site(11);
    ex.root.states[0].expr = Expr::Some(Box::new(Expr::Hole(site(3))), site(12));
    let decls: Vec<_> = f
        .components
        .iter()
        .chain([&ex.root])
        .flat_map(|c| c.states.iter().map(|st| (st.span, &st.expr)))
        .collect();
    for requested in [&[][..], &sites[..1], &sites[1..3], &sites[..3]] {
        for id in [
            "type-cannot-infer",
            "type-condition",
            "type-template-part",
            "type-operand",
            "type-prop",
            "type-mismatch",
            "type-action-arg",
            "type-action-arity",
            "type-other",
        ] {
            for span in [
                site(2),
                site(3),
                site(7),
                site(8),
                site(11),
                site(12),
                site(40),
            ] {
                let mut s = Sink::default();
                if requested.is_empty(){s.holes.insert(site(2),info(0));}
                s.errors.push(TypeError {
                    id,
                    message: "source".into(),
                    span,
                });
                crate::holes::collect_and_report(&f, &types, &ex, requested, &mut s);
                let known: Vec<_> = s.holes.keys().copied().collect();
                let t = io::suppression(id, span, requested, &known, &decls);
                record(
                    "suppress",
                    &t.p,
                    id,
                    "",
                    "",
                    "",
                    (!s.errors.iter().any(|x| x.message == "source")) as u32,
                    &[],
                );
            }
        }
    }
}
