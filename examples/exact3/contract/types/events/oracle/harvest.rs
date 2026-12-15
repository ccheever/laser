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
fn record(op: &str, p: &[u32], a: &str, b: &str, c: &str, d: &str, code: u32, output: &[u8]) {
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
fn ty(t: &Ty) -> String {
    match t {
        Ty::Number => "n".into(),
        Ty::String => "s".into(),
        Ty::Bool => "b".into(),
        Ty::Record(s) => format!("@{s}"),
        Ty::Enum(names) => format!("={}", names.join("|")),
        Ty::List(t) => format!("*{}", ty(t)),
        Ty::Option(t) => format!("?{}", ty(t)),
        _ => panic!("unexpected {t:?}"),
    }
}
fn declarations() {
    let providers: [fn(&mut Shapes); 5] = [
        crate::decorations::declare,
        crate::geometry::declare,
        crate::selection::declare,
        crate::selection::declare_host_shapes,
        crate::failure::declare,
    ];
    for (mode, declare) in providers.into_iter().enumerate() {
        let mut empty = Shapes::default();
        declare(&mut empty);
        let mut keys = empty.map.keys().cloned().collect::<Vec<_>>();
        keys.sort();
        for occupied in [false, true] {
            let mut s = Shapes::default();
            if occupied {
                for name in &keys {
                    s.map.insert(name.clone(), vec![]);
                }
            }
            declare(&mut s);
            for (i, name) in keys.iter().enumerate() {
                let fields = &s.map[name];
                let mut line = name.clone();
                for (field, t) in fields {
                    write!(line, " {field}:{}", ty(t)).unwrap();
                }
                record(
                    "declare",
                    &[mode as u32, i as u32, occupied as u32],
                    "",
                    "",
                    "",
                    "",
                    if fields.is_empty() { 2 } else { 1 },
                    line.as_bytes(),
                );
            }
            record(
                "declare",
                &[mode as u32, keys.len() as u32, occupied as u32],
                "",
                "",
                "",
                "",
                0,
                b"",
            );
        }
    }
}
fn layout(f: exact_plan::Stdlib, action: bool, args: &[Expr]) -> (u32, String) {
    let mut scope = crate::Scope::default();
    if action {
        scope.enter_action();
    }
    let span = Span::point(1, 1);
    match crate::geometry::check_call(f, args, &scope, span) {
        Ok(()) => (0, String::new()),
        Err(e) => {
            let k = match e.id {
                "type-geometry-outside-action" => 1,
                "type-measure-literal-id" => 2,
                "type-data-selector" => 3,
                _ => panic!(),
            };
            assert_eq!(e.span, if k == 1 { span } else { args[0].span() });
            (k, e.message)
        }
    }
}
fn geometry() {
    use exact_plan::Stdlib;
    let at = Span::point(3, 2);
    for f in [
        Stdlib::Measure,
        Stdlib::QuerySelectorAll,
        Stdlib::Frame,
        Stdlib::RangeFrame,
        Stdlib::ElementFromPoint,
        Stdlib::ElementsFromPoint,
        Stdlib::Length,
    ] {
        for action in [false, true] {
            let mut inputs = vec![vec![], vec![Expr::Number(3., at)]];
            for s in [
                "[data-ab~=\"\"]",
                "[data-z9~=\"\"]",
                "[data-b~=\"0\"]",
                "[data-0a~=\" \"]",
                "[data-abc~=\"x\\x\"]",
                "[data-abc~=\"xx\nx\"]",
                "[data-abc~=\"xx\ry\"]",
                "[data-aA~=\"xx\"]",
                "[data-aa~=\"xx\"]",
                "[data-0~=\"xxxx\"]",
                "[data-A~=\"xxx\"]",
                "[data--~=\"xxx\"]",
                "[data-ab-~=\"a\"]",
                "[data-a---~=\"b\"]",
                "[data-a~=\"xxx']",
                "[data-aa~=\"x\"x",
                "[data-ab~=\"x\"]",
                "[data-b-zz9~=\"x\"]",
                "[data-~=\"xyz\"]",
                "",
                "[data-a~=\"b\"]",
                "[data-az0-a2~=\"一\"]",
                "[data-a~=\"\"]",
                "[data-A~=\"a\"]",
                "[data-aA~=\"a\"]",
                "[data-a-~=\"b\"]",
                "[data--z~=\"b\"]",
                "[data-a--z~=\"b\"]",
                "[data-1~=\"b\"]",
                "[data-a9~=\"b\"]",
                "[data-z~=\"b\"]",
                "[data-~=\"b\"]",
                "[data-a~=\"~=\"]",
                "[data-a~=\"\\\"]",
                "[data-a~=\"\r\"]",
                "[data-a~=\"a\n\"]",
                "[data-a~=\"\"\"]",
                "[data-a~=\"x\"",
                "[data-a~=\"x\"}",
                "[data-a~=\"x\"]x",
                "[data-z~=\"]",
                "[data-z~=\"",
                "[data-",
                "[data-0~=\"a\"]",
                "[data-a@~=\"x\"]",
                "[data-a:~=\"x\"]",
                "[data-a{~=\"x\"]",
                "[data-`~=\"x\"]",
                "[data-{~=\"b\"]",
                "[data-a/~=\"b\"]",
                "[data-a=\"x\"]",
            ] {
                if f != Stdlib::QuerySelectorAll && !s.is_empty() {
                    continue;
                }
                inputs.push(vec![Expr::Str(s.into(), at)]);
            }
            for args in inputs {
                let (form, s) = match args.first() {
                    None => (0, ""),
                    Some(Expr::Str(s, _)) => (1, s.as_str()),
                    _ => (2, ""),
                };
                let (k, msg) = layout(f, action, &args);
                record(
                    "geometry",
                    &[action as u32, form],
                    f.name(),
                    s,
                    "",
                    "",
                    k,
                    msg.as_bytes(),
                );
            }
        }
    }
}
pub fn run() {
    declarations();
    geometry();
}
