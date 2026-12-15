use contract_syntax::{Expr, Span};
use contract_types::{Ref, Scope, Shapes, Ty, TypeError};
use std::cell::RefCell;
use std::sync::Arc;
include!(env!("CT_STRINGS"));
#[path = "adapter/string_wire.rs"]
mod wire;

thread_local! {static TRACE:RefCell<Vec<(Span,Result<Ty,TypeError>)>>=RefCell::new(Vec::new());}
fn infer(e: &Expr, s: &Scope, t: &Shapes) -> Result<Ty, TypeError> {
    let answer = contract_types::infer(e, s, t);
    TRACE.with(|v| v.borrow_mut().push((e.span(), answer.clone())));
    answer
}
fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn pool(rows: &[u32]) -> String {
    hex(&rows
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .collect::<Vec<u8>>())
}
fn at(i: u32) -> Span {
    Span::point(i + 10, 3)
}
fn lit(s: &str) -> Expr {
    Expr::Str(s.into(), at(2))
}
fn named(name: &str, k: u32, i: u32) -> Expr {
    let s = at(i * 2 + 3);
    let x = match k {
        0 => Expr::Str("X".into(), s),
        1 => Expr::Number(1.0, s),
        2 => Expr::Bool(true, s),
        3 => Expr::None(s),
        4 => Expr::List(vec![], s),
        5 => Expr::Ident("absent".into(), s),
        _ => Expr::Ident("color".into(), s),
    };
    Expr::NamedArg(name.into(), Box::new(x), at(2 * i + 2))
}
fn emit(locale: bool, args: &[Expr], shapes: &Shapes) {
    let mut scope = Scope::default();
    scope.push(vec![(
        "color".into(),
        Ref::Param(0),
        Ty::Enum(vec!["red".into()]),
    )]);
    let call = at(0);
    let result = if locale {
        strings::set_locale_args(args, &scope, shapes, call)
    } else {
        strings::check_call(args, call, &scope, shapes).map(|ty| assert_eq!(ty, Ty::String))
    };
    let base = shapes.strings.as_ref().map_or("", |s| s.base.as_str());
    let mut w = wire::Wire::args(base, args);
    let mut present = if shapes.strings.is_some() { 2 } else { 0 };
    let print = |w: &wire::Wire, pres: u32, kind: u32, where_: u32, msg: &str| {
        println!(
            "{}\t{pres}\t{}\t{}\t{}\t{}\t{kind}\t{where_}\t{}!",
            if locale { "locale" } else { "call" },
            args.len(),
            base.len(),
            hex(&w.data),
            pool(&w.rows),
            hex(msg.as_bytes())
        );
    };
    for (s, t) in TRACE.with(|v| std::mem::take(&mut *v.borrow_mut())) {
        let i = args
            .iter()
            .position(|x| wire::child(x, locale).span() == s)
            .unwrap();
        print(&w, present, 1, i as u32 + 1, "");
        match t {
            Ok(ty) => w.typed(i, &ty),
            Err(e) => {
                assert_eq!(e, result.unwrap_err());
                return;
            }
        }
    }
    let (kind, where_, msg) = match result {
        Ok(()) => (0, 0, String::new()),
        Err(e) => {
            let kind = match e.id {
                "type-set-locale" if e.message.starts_with('"') => 3,
                "type-set-locale" => 2,
                "type-strings-missing" if locale => 4,
                "type-strings-missing" => 9,
                "type-strings-key" => 5,
                "type-strings-argument" if e.message.starts_with("a placeholder") => 6,
                "type-strings-argument" if e.message.contains("given twice") => 7,
                "type-strings-argument" if e.message.contains("fills in text") => 8,
                "type-strings-argument" => 13,
                "type-strings-unknown-key" if e.message.contains("did you mean") => 11,
                "type-strings-unknown-key" => 10,
                "type-strings-placeholder" => 12,
                id => panic!("{id}"),
            };
            let a = (0..=args.len() as u32 * 2 + 1)
                .find(|i| at(*i) == e.span)
                .unwrap();
            assert_eq!(wire::span(args, call, a), e.span);
            (kind, a, e.message)
        }
    };
    if !locale && present == 2 && matches!(kind, 0 | 10..=13) {
        print(&w, present, 16, 0, "");
        w.table(shapes.strings.as_ref().unwrap().base_table());
        present = 1;
    }
    print(&w, present, kind, where_, &msg);
}
fn shapes(entries: &[(&str, &str)]) -> Shapes {
    let table = entries.iter().map(|&(a, b)| (a.into(), b.into())).collect();
    let tables = [
        ("fr".into(), Default::default()),
        ("de".into(), table),
        ("ar".into(), Default::default()),
    ]
    .into();
    let mut shapes = Shapes::default();
    shapes.strings = Some(Arc::new(contract_types::strings::Strings {
        base: "de".into(),
        tables,
    }));
    shapes
}
fn main() {
    for name in ["t", "T", "", "text", "té", "t1"] {
        for r in [
            None,
            Some(Ref::Slot(1)),
            Some(Ref::Action(1)),
            Some(Ref::Prop(1)),
            Some(Ref::Bound(1)),
            Some(Ref::Param(1)),
        ] {
            let mut s = Scope::default();
            if let Some(x) = r {
                s.push(vec![(name.into(), x, Ty::String)]);
            }
            println!(
                "name\t{}\t{}\t{}",
                hex(name.as_bytes()),
                wire::binding(r),
                strings::is_text_call(name, &s) as u32
            );
        }
    }
    let table = strings::Strings {
        base: "de".into(),
        tables: shapes(&[("hey", "ok")]).strings.unwrap().tables.clone(),
    };
    for base in ["ar", "de", "fr"] {
        let mut t = table.clone();
        t.base = base.into();
        let idx = t
            .tables
            .values()
            .position(|x| std::ptr::eq(x, t.base_table()))
            .unwrap();
        println!("base\t{}\t{idx}", hex(base.as_bytes()));
    }
    let app = shapes(&[
        ("greeting", "Hi {$name}!"),
        ("zero", "no args"),
        ("wallet", "{z} {a} {z}"),
        ("escaped", r"\{name\} \\ { $x-y }"),
        ("雪", "{\u{2005}_n0\u{2005}}"),
    ]);
    for s in [&app, &Shapes::default()] {
        for tag in [
            "",
            "en",
            "pt-BR",
            "zh-Hant-TW",
            "zh-42",
            "12",
            "AbC",
            "-",
            "-de",
            "en-",
            "en--GB",
            "a_b",
            "sjé",
            "a b",
            "a.1",
            "4-5",
            "en\0",
            &"x".repeat(64),
            &"a".repeat(65),
        ] {
            emit(true, &[lit(tag)], s);
        }
        for arg in [
            Expr::Number(1., at(2)),
            Expr::Ident("color".into(), at(2)),
            Expr::Ident("absent".into(), at(2)),
        ] {
            emit(true, &[arg], s);
        }
        emit(true, &[], s);
        emit(true, &[lit(""), lit("de")], s);
        emit(false, &[], s);
        emit(false, &[Expr::Bool(false, at(2))], s);
        emit(false, &[lit("greeting"), Expr::Number(3., at(4))], s);
        for k in 0..7 {
            emit(false, &[lit("greeting"), named("name", k, 1)], s);
            emit(
                false,
                &[lit("greeting"), named("name", k, 1), named("name", 5, 2)],
                s,
            );
        }
        for key in [
            "zero",
            "wallet",
            "greeting",
            "greetin",
            "GreetING",
            "greating",
            "greetign",
            "ggreeting",
            "reeting",
            "geeting",
            "absent",
            "雪",
            "雨",
            "",
        ] {
            emit(false, &[lit(key)], s);
        }
    }
    for (key, name) in [("wallet", "z"), ("escaped", "x-y"), ("雪", "_n0")] {
        emit(false, &[lit(key), named(name, 1, 1)], &app);
    }
    emit(
        false,
        &[lit("wallet"), named("a", 0, 1), named("z", 1, 2)],
        &app,
    );
    emit(
        false,
        &[lit("zero"), named("z", 0, 1), named("a", 2, 2)],
        &app,
    );
    emit(false, &[lit("greeting"), named("unused", 0, 1)], &app);
    for key in [
        "cat", "Cat", "BAT", "cät", "cut", "acb", "ab", "abcd", "bcd", "x",
    ] {
        emit(
            false,
            &[lit(key)],
            &shapes(&[("CAT", ""), ("bat", ""), ("cAt", ""), ("abc", "")]),
        );
    }
    for msg in [
        "",
        "{{x}}",
        "{a} {b}",
        "{x} } {b}",
        r"\q {a}",
        ".match {z}",
        "{z:number} {a}",
        "{} {a}",
        "{a-b}",
        "{x1}",
        "{10} {a}",
    ] {
        emit(false, &[lit("g")], &shapes(&[("g", msg)]));
    }

    emit(
        false,
        &[lit("zero"), named("a", 0, 1), named("z", 2, 2)],
        &app,
    );
    for (key, candidate) in [
        ("abc", "bzc"),
        ("abc", "zac"),
        ("é", "xx"),
        ("xx", "é"),
        (&"a".repeat(64), &("b".to_owned() + &"a".repeat(63))),
        (&"a".repeat(64), &"a".repeat(63)),
        (&"a".repeat(63), &"a".repeat(64)),
        (&"a".repeat(65), &"a".repeat(64)),
        (&"a".repeat(64), &"a".repeat(65)),
    ] {
        emit(false, &[lit(key)], &shapes(&[(candidate, "")]));
    }
}
