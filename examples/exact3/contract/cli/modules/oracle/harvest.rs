#![allow(dead_code)]
use contract::CompileError;
use contract_syntax::{IdCarrier, Span, TypeExpr as T};
mod cases;
mod fixture;
mod module_events;
mod modules;
#[cfg(check_adapter)]
mod output;
mod shape_schema;
mod store;
use store::Doc;
#[cfg(check_adapter)]
include!("ordered.rs");

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}
fn emit(op: &str, d: &Doc, a: u32, b: u32, answer: &[u8]) {
    let mut raw = vec![];
    for r in d.rows.chunks_exact(4) {
        for x in [r[0], r[1], r[3]] {
            raw.extend(x.to_le_bytes());
        }
        let start = r[2] as usize;
        let end = start + r[3] as usize;
        match (r[0], r[1]) {
            (0, 0) => raw.extend(r[2].to_le_bytes()),
            (0, 2) => {
                for x in &d.edges[start..end] {
                    raw.extend((*x as u64).to_le_bytes());
                }
            }
            _ => {
                for x in &d.cells[start..end] {
                    raw.extend(x.to_le_bytes());
                }
            }
        }
    }
    println!(
        "{op}\t{a}\t{b}\t{}\t{}\t{}",
        hex(&raw),
        hex(&d.bytes),
        hex(answer)
    );
}
fn types() -> Vec<T> {
    let s = Span::default();
    let input = include_str!("bounded.txt");
    let file = contract_syntax::parse(input).unwrap();
    let n = T::Named("number".into(), s);
    let list = T::List(Box::new(n.clone()), s);
    let mut all = vec![
        n.clone(),
        T::Named("string".into(), s),
        T::Named("Number".into(), s),
        T::Enum(vec!["é".into(), "B".into()], s),
        T::Enum(vec!["B".into(), "é".into()], s),
        T::Enum(vec!["é".into()], s),
        T::Enum(vec![], s),
        list.clone(),
        T::Option(Box::new(list), s),
        T::Option(Box::new(n.clone()), s),
        T::Id("Item".into(), IdCarrier::String, s),
        T::Id("N".into(), IdCarrier::Number, s),
        T::Infer(s),
        T::Action(None, s),
        T::Action(Some(vec![n]), s),
        file.shapes[0].fields[0].ty.clone(),
    ];
    let mut seed = 1133u32;
    for _ in 0..8 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let t = Box::new(all[seed as usize % all.len()].clone());
        all.push(if seed & 1 == 0 {
            T::List(t, s)
        } else {
            T::Option(t, s)
        });
    }
    all
}
fn main() {
    #[cfg(check_adapter)]
    if std::env::args().nth(1).as_deref() == Some("wide") {
        return cases::wide();
    }
    schemas();
    cases::run();
    fixture::run();
    let all = types();
    let mut d = Doc::default();
    let x = d.ty(&all[6]);
    let y = d.ty(&all[3]);
    emit("same", &d, x, y, &[modules::same(&all[6], &all[3]) as u8]);
    for (i, t) in all.iter().enumerate() {
        for j in [i, (i + 1) % all.len(), (i + 2) % all.len()] {
            let mut d = Doc::default();
            let a = d.ty(t);
            let b = d.ty(&all[j]);
            emit("same", &d, a, b, &[modules::same(t, &all[j]) as u8]);
        }
    }
    cases::nested_events();
    cases::duplicate_modules();
    // Field order controls required, but the properties object keeps
    // the last definition of a duplicate and sorts its unique keys.
    let mut duplicate =
        contract_syntax::parse("type Props = {\n  z: bool,\n  a: number,\n}\n").unwrap();
    let mut last = duplicate.shapes[0].fields[1].clone();
    last.name = "z".into();
    duplicate.shapes[0].fields.push(last);
    schema_case(&duplicate.shapes, "Props");
    cases::rounding_and_paths();
    #[cfg(check_adapter)]
    for op in 0..=6 {
        assert!(cli_k::calls(op) > 0, "no K call for op {op}");
    }
    #[cfg(check_adapter)]
    cli_k::check_written(|| {
        let mut d = Doc::default();
        let id = d.ty(&T::Named("word".into(), Span::default()));
        let (out, x, status) = d.run(3, id);
        assert_eq!(status, 0);
        out.string(x)
    });
}
fn schema_case(shapes: &[contract_syntax::ShapeDecl], name: &str) {
    let mut d = Doc::default();
    let a = d.text(name);
    let b = d.map(shapes, Doc::shape);
    let map = shapes.iter().map(|x| (x.name.clone(), x.clone())).collect();
    let response = shape_schema::schema(name, &map);
    let op = if response.is_ok() { "schema" } else { "reason" };
    let bytes = response.map(|v| v.to_string()).unwrap_or_else(|e| e);
    emit(op, &d, a, b, bytes.as_bytes());
    #[cfg(check_adapter)]
    {
        let root = d.row(0, 3, &[a, b]);
        let (actual, id, status) = d.run(5, root);
        assert_eq!(status, u32::from(op == "reason"));
        assert_eq!(actual.string(id), bytes);
        let mut typed = Doc::default();
        let key = typed.text(name);
        let list = typed.map(shapes, Doc::shape);
        let root = typed.row(0, 3, &[key, list]);
        let (actual, id, status) = typed.run(6, root);
        assert_eq!(status, u32::from(op == "reason"));
        match shape_schema::schema(name, &map) {
            Ok(expected) => assert_eq!(actual.schema_value(id), expected),
            Err(reason) => assert_eq!(actual.string(id), reason),
        }
    }
}
fn schemas() {
    use contract_syntax::{Field, ShapeDecl};
    let span = Span::default();
    let orig = contract_syntax::parse(include_str!("bounded.txt")).unwrap();
    schema_case(&orig.shapes, "Props");
    schema_case(&orig.shapes, "Missing");
    let mut set = types();
    set.push(T::Named("bool".into(), span));
    set.push(T::Named("Unit".into(), span));
    set.push(T::Named("strinG".into(), span));
    for n in [1, u32::MAX] {
        set.push(T::BoundedList(
            Box::new(T::Named("string".into(), span)),
            std::num::NonZeroU32::new(n).unwrap(),
            span,
        ));
    }
    set.push(T::Enum(vec!["\n\"\\\u{0}".into(), "\u{301}".into()], span));
    for t in set {
        let mut d = Doc::default();
        let a = d.ty(&t);
        emit("written", &d, a, 0, modules::written(&t).as_bytes());
        #[cfg(check_adapter)]
        {
            let (actual, id, status) = d.run(3, a);
            assert_eq!(status, 0);
            assert_eq!(actual.string(id), modules::written(&t));
        }
        let shape = ShapeDecl {
            name: "Props".into(),
            fields: vec![Field {
                name: "é".into(),
                ty: t,
                span,
            }],
            span,
        };
        schema_case(&[shape], "Props");
    }
    for value in ["number", "Inner[]", "option<Props>", "Missing", "string"] {
        let text = format!(
            "type Props = {{\n  z: Inner,\n  a: option<Inner[]>,\n  b: bool,\n}}\ntype Inner = {{\n  x: {value},\n}}\n"
        );
        let file = contract_syntax::parse(&text).unwrap();
        schema_case(&file.shapes, "Props");
    }
}
