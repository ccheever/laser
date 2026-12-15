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

use crate::checks::*;
use contract_syntax::IdCarrier;
use exact_plan::Stdlib;
#[path = "ck_input.rs"]
pub(crate) mod input;
pub fn run() {
    crate::checks::probes();
    graph_cases::run();
    region_cases::run();
    command::run();
    let site = Span::at(3, 9, 2, 4);
    let number = || Box::new(Ty::Number);
    let open = Ty::List(number());
    let short = Ty::BoundedList(number(), 2);
    let long = Ty::BoundedList(number(), 8);
    let text = Ty::BoundedList(Box::new(Ty::String), 2);
    let mut types = vec![
        Ty::Number,
        Ty::Unknown,
        Ty::String,
        Ty::Bool,
        Ty::Unit,
        Ty::Record("R".into()),
        Ty::TaggedEnum("R".into()),
        Ty::Id("i".into(), IdCarrier::String),
        Ty::Id("i".into(), IdCarrier::Number),
        Ty::Id("j".into(), IdCarrier::String),
        Ty::Enum(vec![]),
        Ty::Enum(vec!["A".into()]),
        Ty::Enum(vec!["B".into(), "A".into()]),
        Ty::Enum(vec!["A".into(), "A".into()]),
        Ty::Action(None),
        Ty::Action(Some(vec![])),
        Ty::Action(Some(vec![Ty::Unknown, open.clone()])),
        Ty::Action(Some(vec![Ty::Number, long.clone()])),
        Ty::Option(number()),
        Ty::Option(Box::new(Ty::Unknown)),
        open.clone(),
        long.clone(),
        short.clone(),
        text.clone(),
    ];
    let accept = |a: &Ty, b: &Ty| {
        let t = input::pair(a, b);
        record(
            "accept",
            &t.words,
            &t.pool,
            "",
            "",
            "",
            can_unify(a, b) as u32,
            &[],
        )
    };
    for wrap in [
        |x: Ty| x,
        |x| Ty::Option(Box::new(x)),
        |x| Ty::List(Box::new(x)),
    ] {
        for (want, have) in [
            (&open, &short),
            (&short, &open),
            (&long, &short),
            (&short, &long),
            (&short, &short),
            (&short, &text),
        ] {
            accept(&wrap(want.clone()), &wrap(have.clone()))
        }
    }
    for a in &types {
        for b in &types {
            accept(a, b);
            if matches!(a, Ty::Option(_)) || matches!(b, Ty::Option(_)) || a == b {
                let q = input::compare(a, b);
                let e = option_compare_error(a, b, site);
                assert_eq!(e.id, "type-operand");
                assert_eq!(e.span, site);
                record(
                    "option",
                    &q.words,
                    &a.to_string(),
                    &b.to_string(),
                    &q.pool,
                    "",
                    0,
                    e.message.as_bytes(),
                )
            }
        }
    }
    types.push(Ty::Record("Entry".into()));
    for f in [
        Stdlib::Length,
        Stdlib::IsEmpty,
        Stdlib::At,
        Stdlib::First,
        Stdlib::FormatNumber,
        Stdlib::ToString,
    ] {
        for spec in [
            "any",
            "number",
            "list<number>",
            "\"USD\" | \"EUR\"",
            "\"USD",
            "\"USD\"",
            "invalid",
        ] {
            let t = input::roster(f, None);
            record(
                "roster",
                &t.words,
                spec,
                "",
                "",
                "",
                0,
                roster_spelling(f, spec).as_bytes(),
            );
            for ty in types
                .iter()
                .take(if spec == "any" { types.len() } else { 4 })
            {
                let t = input::roster(f, Some(ty));
                record(
                    "roster",
                    &t.words,
                    spec,
                    &t.pool,
                    "",
                    "",
                    roster_accepts(f, spec, ty) as u32,
                    &[],
                )
            }
        }
    }
    for n in [0, 1, 2, 11, 4294967297usize, usize::MAX] {
        for name in ["slice", "isEmpty", "custom"] {
            for args in [
                &[][..],
                &["s"],
                &["string", "number", "number?"],
                &["number | string", "x?"],
                &["?", ""],
                &["", "x", "y"],
            ] {
                let t = input::strings(&[n as u32, (n as u64 >> 32) as u32], args);
                record(
                    "arity",
                    &t.words,
                    name,
                    &t.pool,
                    "",
                    "",
                    0,
                    call_arity(name, n, args).as_bytes(),
                );
            }
        }
    }
    for names in [
        &[][..],
        &["number", "a", "Foo"],
        &["number", "string", "bool", "action", "unit", "read"],
        &["FOO", "food", "fob", "foo"],
        &["β", "π", "abc", "abcd"],
    ] {
        let mut s = Shapes::default();
        s.map.insert(
            "R".into(),
            names.iter().map(|n| (n.to_string(), Ty::Number)).collect(),
        );
        for key in names {
            s.map.insert(key.to_string(), vec![]);
        }
        for n in [
            "", "boolean", "foo", "Foo", "fo", "fod", "ABc", "bac", "a", "β",
        ] {
            let t = input::strings(&[0], s.map.keys());
            let e = s.unknown_type(n, site);
            assert_eq!((e.id, e.span), ("type-unknown", site));
            record(
                "unknown",
                &t.words,
                n,
                &t.pool,
                "",
                "",
                0,
                e.message.as_bytes(),
            );
            let t = input::strings(&[1], names);
            let e = s.unknown_field("R", n, site);
            assert_eq!((e.id, e.span), ("type-unknown-field", site));
            record(
                "unknown",
                &t.words,
                n,
                &t.pool,
                "R",
                "",
                0,
                e.message.as_bytes(),
            );
            for ty in [Ty::Record("R".into()), Ty::Bool] {
                let opt = Ty::Option(Box::new(ty.clone()));
                let e = option_field_error(&opt, &ty, n, &s, site);
                let q = input::field(&ty, &s);
                assert_eq!((e.id, e.span), ("type-not-a-record", site));
                record(
                    "option",
                    &q.words,
                    &opt.to_string(),
                    n,
                    &q.pool,
                    "",
                    0,
                    e.message.as_bytes(),
                )
            }
        }
    }

    let mut app = contract_syntax::parse("component App\n  view\n    text \"ok\"\n").unwrap();
    for props in [
        &[][..],
        &["name", "age"],
        &["Name", "name", "neam", "naem"],
        &["style", "text", "color", "caption"],
    ] {
        app.components[0].props = props
            .iter()
            .map(|s| contract_syntax::Param {
                name: s.to_string(),
                ty: None,
                span: site,
            })
            .collect();
        for args in [
            &[][..],
            &["NAME"],
            &["name", "Name", "nAme"],
            &["age", "age", "nme"],
            &["extra", "unknown", "extra"],
            &["agn"],
            &["colour", "text"],
            &["txt", "text"],
            &["age", "name"],
            &["caption", "Caption"],
        ] {
            let actual = args
                .iter()
                .map(|s| contract_syntax::Attr {
                    name: s.to_string(),
                    value: Expr::Bool(true, site),
                    span: site,
                    written: true,
                })
                .collect::<Vec<_>>();
            let e = unknown_props(&app.components[0], &actual, site);
            assert_eq!((e.id, e.span), ("type-unknown-prop", site));
            let t = input::strings(&[2, props.len() as u32], props.iter().chain(args.iter()));
            record(
                "unknown",
                &t.words,
                &app.components[0].name,
                &t.pool,
                "",
                "",
                0,
                e.message.as_bytes(),
            );
        }
    }
}

pub(crate) use input as ck_input;
#[path = "arg_input.rs"]
pub(crate) mod arg_input;
#[path = "cmd_cases.rs"]
mod command;
#[path = "graph_cases.rs"]
mod graph_cases;
#[path = "graph_input.rs"]
mod graph_input;
#[path = "region_cases.rs"]
pub(crate) mod region_cases;
