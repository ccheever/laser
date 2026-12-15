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
    commands();
    payload_cases();
    resource_cases();
}

#[path = "command_input.rs"]
mod input;
fn commands() {
    use crate::{activities, frame_commands as frame, media, selection as se, Ref, Scope};
    let mut shapes = Shapes::default();
    let mut scope = Scope::default();
    let mut defs = vec![];
    for (name, ty) in [
        ("good", Ty::Record("Result".into())),
        ("state", Ty::Record("State".into())),
        ("rect", Ty::Record("DOMRect".into())),
        ("rect2", Ty::Record("DOMRectReadOnly".into())),
        ("os", Ty::Option(Box::new(Ty::String))),
        ("on", Ty::Option(Box::new(Ty::Number))),
        ("ob", Ty::Option(Box::new(Ty::Bool))),
        ("enum", Ty::Enum(vec!["a".into()])),
    ] {
        defs.push((name.into(), Ref::Param(defs.len() as u32), ty));
    }
    scope.push(defs);
    for (name, key, t) in [
        ("Result", "id", Ty::String),
        ("Wrong", "other", Ty::String),
        ("Bad", "id", Ty::Number),
    ] {
        shapes.map.insert(name.into(), vec![(key.into(), t)]);
    }
    let whole = Span::point(1, 1);
    let test = |mode: u32, name: &str, words: &str, ret: &Ty| {
        let mut args = vec![];
        for (i, word) in words.split_whitespace().enumerate() {
            let (key, v) = word.split_once('=').unwrap_or(("", word));
            let at = Span::point(i as u32 + 2, 1);
            let x = match v {
                "n" => Expr::Number(1., at),
                "b" => Expr::Bool(true, at),
                "s" | "window" | "panel" | "default" | "immediate" => Expr::Str(v.into(), at),
                _ => Expr::Ident(v.into(), at),
            };
            args.push(if key.is_empty() {
                x
            } else {
                Expr::NamedArg(key.into(), Box::new(x), at)
            });
        }
        let result = match mode {
            0 => se::range_text_args(&args, &scope, &shapes, whole),
            1 => se::selection_range_args(&args, &scope, &shapes, whole),
            2 => se::popover_args(name, &args, &scope, &shapes, whole),
            3 => frame::command_args(name, &args, &scope, &shapes, whole),
            4 => media::command_args(name, &args, &scope, &shapes, whole),
            _ => activities::send(name, &args, &scope, &shapes, ret, whole),
        };
        let (code, msg) = match result {
            Ok(()) => (0, String::new()),
            Err(e) => {
                let id = match e.id {
                    "type-set-range-text" => 3,
                    "type-set-selection-range" => 4,
                    "type-popover-command" => 5,
                    "type-frame-command" => 6,
                    "type-media-command" => 7,
                    "type-activity-result" => 8,
                    "type-activity-send" => 9,
                    _ => panic!("{e:?} {name} {words}"),
                };
                ((e.span.line - 1) * 16 + id, e.message)
            }
        };
        let mut loan = input::Projection::new(mode, &args, ret, &shapes);
        for (i, arg) in args.iter().enumerate() {
            let x = input::value(arg);
            let t = crate::infer(x, &scope, &shapes).unwrap();
            loan.reply(i, &t);
            if name == "endActivity" && i == 2 {
                loan.accepts(i, &t, x, &scope, &shapes);
            }
        }
        record(
            "command",
            &loan.words,
            name,
            &loan.pool,
            &loan.field,
            "",
            code,
            msg.as_bytes(),
        );
    };
    for name in crate::HANDLERS
        .into_iter()
        .chain(["framenavigate", "", "unknown"])
    {
        let r = crate::event_record(name).unwrap_or("");
        record(
            "record",
            &[],
            name,
            "",
            "",
            "",
            u32::from(!r.is_empty()),
            r.as_bytes(),
        );
    }
    let u = Ty::Unknown;
    for mode in [0, 1] {
        for a in [
            "",
            "s",
            "s s",
            "enum s",
            "s enum",
            "s n n",
            "enum n n",
            "s n n s",
            "s n n enum",
            "s n n n",
            "s s n n",
            "s s n n s",
            "s s n n enum",
            "s s n b",
            "s s b n",
            "n s n n",
            "n n n",
            "s s n n s s",
            "s b n",
            "s n s",
        ] {
            test(mode, "", a, &u);
        }
    }
    for name in ["hidePopover", "showPopover", "togglePopover"] {
        for args in [
            "",
            "s",
            "enum",
            "n",
            "s s",
            "s source=s",
            "s source=n",
            "n source=s",
            "s x=s",
            "s source=s source=s",
        ] {
            test(2, name, args, &u);
        }
    }
    for name in [
        "navigate",
        "traverseHistory",
        "reload",
        "openDevTools",
        "stopLoading",
        "captureScreenshot",
        "x",
    ] {
        record(
            "command",
            &[6, 0, 0, 0],
            name,
            "",
            "",
            "",
            frame::is(name) as u32,
            b"",
        );
        for args in [
            "",
            "s",
            "n",
            "enum",
            "s s",
            "s n",
            "b s",
            "s s s",
            "s ignoreCache=b",
            "s ignoreCache=s",
            "s clip=rect",
            "s s clip=rect",
            "s clip=rect2 s",
            "s s clip=n",
            "s s clip=good",
            "s other=b",
            "s s other=b",
            "s n other=s",
            "ignoreCache=b s",
        ] {
            test(3, name, args, &u);
        }
    }
    for name in [
        "requestPictureInPicture",
        "exitPictureInPicture",
        "load",
        "fastSeek",
    ] {
        for args in [
            "",
            "s",
            "n",
            "s n",
            "s s",
            "b n",
            "s n width=n",
            "s presentation=panel",
            "s title=n",
            "s width=s",
            "s title=s",
            "s title=s title=s",
            "s presentation=b",
            "s presentation=s",
            "s presentation=window width=n height=n title=enum",
            "s height=n presentation=panel",
            "s what=n",
            "title=s n",
            "s presentation=window height=b",
        ] {
            test(4, name, args, &u);
        }
    }
    let good = Ty::Record("Result".into());
    for name in ["startActivity", "updateActivity", "endActivity"] {
        for bad in ["State", "Wrong", "Bad"] {
            test(5, name, "s state", &Ty::Record(bad.into()));
        }
        test(5, name, "s state", &Ty::Bool);
        for args in [
            "",
            "s",
            "s state",
            "enum state",
            "b state",
            "s s",
            "s state s",
            "s state default",
            "s state immediate",
            "s state n",
            "s state os",
            "s state on",
            "s state ob",
            "s state os on",
            "s state os os",
            "s state os on s",
            "n state os",
            "s n os",
        ] {
            test(5, name, args, &good);
        }
        for i in 0..6 {
            let t = activities::option_type(name, i).map_or(0, |t| match t {
                Ty::Option(inner) => input::tag(&inner),
                _ => panic!(),
            });
            record("command", &[7, i as u32, 0, 0], name, "", "", "", t, b"");
        }
    }
}

include!("payload_cases.rs");

fn refusal(result: Result<(), TypeError>, id: &str) -> (u32, String) {
    match result {
        Ok(()) => (0, String::new()),
        Err(e) => {
            assert_eq!(e.id, id);
            (1, e.message)
        }
    }
}
include!("resource_cases.rs");
