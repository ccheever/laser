use crate::rec_wire as wire;
use crate::{records, Ref, Scope, Shapes, Ty, TypeError};
use contract_syntax::{Expr, Span};
fn at(i: u32) -> Span {
    Span::point(i + 1, 3)
}
fn hex(data: &[u8]) -> String {
    data.iter().map(|x| format!("{x:02x}")).collect()
}
fn bytes(x: &str) -> String {
    hex(x.as_bytes())
}
fn words(w: &[u32]) -> String {
    hex(&w.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
fn scope() -> Scope {
    let mut s = Scope::default();
    s.push(vec![
        ("r".into(), Ref::Param(0), Ty::Record("Row".into())),
        ("other".into(), Ref::Param(1), Ty::Record("Other".into())),
    ]);
    s
}
fn row() -> Shapes {
    let mut s = Shapes::default();
    for name in ["Row", "Other"] {
        s.declared.insert(name.into());
        s.map.insert(
            name.into(),
            vec![
                ("id".into(), Ty::Number),
                ("a".into(), Ty::Number),
                ("b".into(), Ty::Number),
            ],
        );
    }
    s
}
fn constructor(mode: u32, labels: &[&str]) {
    let scope = scope();
    let s = row();
    let args = labels
        .iter()
        .enumerate()
        .map(|(i, &name)| {
            let pos = 2 * i as u32 + 2;
            match name {
                "=" => Expr::Ident("r".into(), at(pos)),
                "!" => Expr::Ident("other".into(), at(pos)),
                "" => Expr::Bool(false, at(pos)),
                _ => {
                    let value = if name.ends_with('?') {
                        Expr::Bool(true, at(pos + 1))
                    } else {
                        Expr::Number(2.0, at(pos + 1))
                    };
                    Expr::NamedArg(name.trim_end_matches('?').into(), Box::new(value), at(pos))
                }
            }
        })
        .collect::<Vec<_>>();
    let kind = match mode {
        0 => records::Fields::Record,
        1 => records::Fields::Update,
        2 => records::Fields::Add("id"),
        3 => records::Fields::Put,
        4 => records::Fields::Set("id"),
        _ => unreachable!(),
    };
    let ans = records::infer_fields("Row", &args, at(0), &scope, &s, kind);
    let (code, location, message) = match ans {
        Ok(t) => {
            assert_eq!(t, Ty::Record("Row".into()));
            (0, 0, String::new())
        }
        Err(e) => {
            let code = match e.id {
                "type-record-base" => 3,
                "type-write-add-key" => 4,
                "type-write-key-change" => 5,
                "type-record-unknown-field" => 6,
                "type-record-duplicate" => 7,
                "type-argument" => 8,
                "type-legacy-record-copy" => 9,
                "type-record-missing" => 10,
                _ => panic!("{}", e),
            };
            (code, e.span.line - 1, e.message)
        }
    };
    let (data, rows) = wire::args(&args);
    let mut replies = Vec::<u8>::new();
    for x in &args {
        let v = wire::child(x);
        let t = crate::infer(v, &scope, &s).unwrap();
        replies.extend([
            wire::tag(&t) as u8,
            crate::checks::accepts_expr(&Ty::Number, v, &t, &scope, &s) as u8,
        ]);
        for txt in [wire::name(&t), &t.to_string()] {
            replies.push(txt.len() as u8);
            replies.extend(txt.as_bytes());
        }
    }
    println!(
        "ctor\t{mode}\t{}\t{}\t{}\t{}\t{code}\t{location}\t{}!",
        hex(&data),
        words(&rows),
        hex(&replies),
        records::base(&args).is_some() as u8,
        bytes(&message)
    );
}
fn updates() {
    let s = row();
    for t in [
        Ty::Unknown,
        Ty::Number,
        Ty::Record("Router".into()),
        Ty::Record("Row".into()),
        Ty::Record("Row".into()),
        Ty::Record("Other".into()),
    ] {
        let mut scope = Scope::default();
        scope.push(vec![("base".into(), Ref::Param(0), t.clone())]);
        let span = at(0);
        let prior = s.record_update_shape(span);
        let base = Expr::Ident("base".into(), at(1));
        let (tag, txt) = match records::infer_record_update(&base, &[], span, &scope, &s) {
            Ok(Ty::Unknown) => (1, String::new()),
            Ok(Ty::Record(name)) => {
                assert_eq!(s.record_update_shape(span).as_deref(), Some(name.as_str()));
                (if prior.is_some() { 0 } else { 5 }, String::new())
            }
            Err(e) => {
                assert_eq!(e.id, "type-record-base");
                let code = if e.span == span {
                    4
                } else if matches!(t, Ty::Record(_)) {
                    3
                } else {
                    2
                };
                (code, e.message)
            }
            _ => unreachable!(),
        };
        let name = wire::name(&t);
        let (d, f) = wire::membership(&s, name);
        println!(
            "update\t{}\t{d}\t{f}\t{}\t{}\t{}\t{tag}\t{}!",
            wire::tag(&t),
            bytes(name),
            bytes(&t.to_string()),
            bytes(&prior.unwrap_or_default()),
            bytes(&txt)
        );
    }
}
fn lookups() {
    for n in [0, 1, 4, 15, 16, 17, 32] {
        let mut s = Shapes::default();
        let mut fields = (0..n)
            .map(|i| (format!("f{i}"), Ty::Number))
            .collect::<Vec<_>>();
        if n > 2 {
            fields[n - 1].0 = "f0".into();
        }
        s.map.insert("X".into(), fields);
        let (text, entries) = wire::fields(&s.map["X"]);
        for query in ["f0", "f1", "f12", "f14", "f16", "f30", "absent", ""] {
            let got = s.field("X", query).map_or(u32::MAX, |(i, _)| i as u32);
            println!(
                "field\t{}\t{}\t{}\t{got}",
                hex(&text),
                words(&entries),
                bytes(query)
            );
        }
    }
    for name in records::COMPILER_RECORDS
        .iter()
        .copied()
        .chain(["Router", "Geometry", "P", "DOMRect!", ""])
    {
        for d in 0..2 {
            for f in 0..2 {
                let mut s = Shapes::default();
                if d == 1 {
                    s.declared.insert(name.into());
                }
                if f == 1 {
                    s.fns.insert(name.into(), (vec![], Ty::Bool));
                }
                println!(
                    "call\t{}\t{d}\t{f}\t{}",
                    bytes(name),
                    records::is_record_call(name, &s) as u8
                );
            }
        }
    }
}
fn nominal() {
    let mut s = row();
    s.map.get_mut("Other").unwrap().reverse();
    s.map
        .insert("Different".into(), vec![("x".into(), Ty::Bool)]);
    s.declared.insert("Different".into());
    let mut same_count = s.map["Row"].clone();
    same_count[1].0 = "q".into();
    s.map.insert("Renamed".into(), same_count);
    s.declared.insert("Renamed".into());
    s.declared.insert("Az09aZ_".into());
    s.map.insert("Az09aZ_".into(), s.map["Row"].clone());
    let mut file=contract_syntax::parse("type Row = { id: number, a: number, b: number }\ntype Other = { b: number, a: number, id: number }\n").unwrap();
    for locality in 0..4 {
        for (i, sh) in file.shapes.iter_mut().enumerate() {
            sh.span.source_id = (locality >> i) & 1;
        }
        let (data, names, fields, defs) = wire::nominal(&s, &file);
        for msg in [
            "Row Other",
            "`Az09aZ_` versus `Row`",
            "`Renamed` vs `Row`",
            "`Row`",
            "`Row` and `Row`",
            "`Different` and `Other`",
            "`Other` and `Row`",
            "`Row` vs `Other`",
            "`option<Row>` vs `list<Other>`",
            "`Different,Row+Other`",
        ] {
            let mut e = TypeError {
                id: "test",
                message: msg.into(),
                span: at(0),
            };
            records::nominal(&mut e, &s, &file);
            println!(
                "nominal\t{}\t{}\t{}\t{}\t{}\t{}\t{}!",
                bytes(msg),
                e.span.source_id,
                hex(&data),
                words(&names),
                words(&fields),
                words(&defs),
                bytes(e.message.strip_prefix(msg).unwrap())
            );
        }
    }
}
pub(crate) fn run() {
    lookups();
    updates();
    nominal();
    for mode in 0..5 {
        for args in [
            &[][..],
            &["a"],
            &["b", "a"],
            &["id", "a", "b"],
            &["b", "id", "a"],
            &["a", "a"],
            &["a", "a?"],
            &["unknown"],
            &["a?"],
            &["a", "b?"],
            &["id"],
            &["", "a"],
            &["a", ""],
            &["", ""],
            &["="],
            &["=", "a"],
            &["=", "a", "a"],
            &["=", "a?"],
            &["!", "b"],
            &["missing", ""],
        ] {
            constructor(mode, args);
        }
    }
}
