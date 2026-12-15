use contract_syntax::{Expr, IdCarrier, Span, TemplatePart, UnOp};
use contract_types::placeholder::{materialize, zero};
use contract_types::{Shapes, Ty};
use exact_plan::Value;
#[path = "adapter/ph_wire.rs"]
mod wire;
fn hex(s: &[u8]) -> String {
    s.iter().map(|b| format!("{b:02x}")).collect()
}
fn bytes(out: &mut Vec<u8>, s: &str) {
    out.extend(wire::n(s.len()).to_le_bytes());
    out.extend(s.as_bytes());
}
fn words(xs: &[u32]) -> String {
    hex(&xs.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>())
}
fn encode(out: &mut Vec<u8>, v: &Value) {
    match v {
        Value::Number(x) => {
            out.push(0);
            out.extend(x.to_bits().to_le_bytes());
        }
        Value::InlineStr(_) | Value::HeapStr(_) => {
            out.push(1);
            bytes(out, v.as_str().unwrap());
        }
        Value::Bool(x) => out.extend([2, *x as u8]),
        Value::Unit => out.push(3),
        Value::Option(None) => out.push(4),
        Value::Option(Some(x)) => {
            out.push(5);
            encode(out, x);
        }
        Value::List(xs) | Value::Record(xs) => {
            out.push(if matches!(v, Value::List(_)) { 6 } else { 7 });
            out.extend(wire::n(xs.len()).to_le_bytes());
            for x in xs.iter() {
                encode(out, x);
            }
        }
    }
}
fn at(i: u32) -> Span {
    Span::point(i + 1, 2)
}
fn emit(s: &Shapes, t: &Ty, args: &[Expr], only_zero: bool) {
    let path = "🌍.resource";
    let w = wire::Wire::pack(t, args, s, path, at(0));
    let spans: Vec<_> = w.spans.iter().map(|x| x.line).collect();
    let answer = if only_zero {
        zero(t, s).ok_or(vec![])
    } else {
        materialize(t, args, s, path, at(0))
    };
    let mut out = vec![];
    let status = match answer {
        Ok(v) => {
            encode(&mut out, &v);
            0
        }
        Err(es) => {
            for e in es {
                let tag = match e.id {
                    "type-placeholder-type" => 1,
                    "type-placeholder-fields" => 2,
                    "type-placeholder-field" => 3,
                    "type-placeholder-duplicate" => 4,
                    "type-placeholder-value" => 5,
                    _ => panic!(),
                };
                out.push(tag);
                out.extend(e.span.line.to_le_bytes());
                bytes(&mut out, &e.message);
            }
            1
        }
    };
    println!(
        "{}\t{}\t{}\t{}\t{status}\t{}!",
        if only_zero { "zero" } else { "build" },
        hex(&w.data),
        words(&w.rows),
        words(&spans),
        hex(&out)
    );
}
fn named(name: &str, x: Expr, i: u32) -> Expr {
    Expr::NamedArg(name.into(), Box::new(x), at(i))
}
fn num() -> Expr {
    Expr::Number(9.5, at(4))
}
fn string() -> Expr {
    Expr::Str("α".into(), at(5))
}
fn none() -> Expr {
    Expr::None(at(6))
}
fn app(t: Ty) -> Shapes {
    let mut s = Shapes::default();
    s.map
        .insert("Row".into(), vec![("x".into(), t), ("y".into(), Ty::Bool)]);
    s
}
fn main() {
    let empty = Shapes::default();
    let row = Ty::Record("Row".into());
    let option = Ty::Option(Box::new(Ty::Number));
    let list = Ty::List(Box::new(Ty::Number));
    let bounded = Ty::BoundedList(Box::new(Ty::Number), 1);
    let color = Ty::Enum(vec!["α".into(), "β".into()]);
    let types = vec![
        Ty::Number,
        Ty::String,
        Ty::Bool,
        Ty::Unit,
        Ty::Enum(vec![]),
        color.clone(),
        Ty::Id("Row".into(), IdCarrier::Number),
        Ty::Id("K".into(), IdCarrier::String),
        Ty::TaggedEnum("Event".into()),
        Ty::Unknown,
        Ty::Action(None),
        Ty::Action(Some(vec![Ty::Number])),
        row.clone(),
        option.clone(),
        list.clone(),
        bounded.clone(),
    ];
    for ty in types {
        emit(&empty, &ty, &[], true);
        emit(&empty, &ty, &[], false);
        emit(&empty, &ty, &[num()], false);
        let s = app(ty.clone());
        if ty != row {
            emit(&s, &row, &[], true);
            emit(&s, &row, &[], false);
        }
    }
    let mut s = app(Ty::TaggedEnum("Event".into()));
    s.tagged_enums.insert(
        "Event".into(),
        vec![
            ("Done".into(), vec![]),
            ("More".into(), vec![("n".into(), Ty::Number)]),
        ],
    );
    emit(&s, &row, &[], true);
    emit(&s, &row, &[], false);
    emit(&s, &Ty::TaggedEnum("Event".into()), &[], false);
    let yes = Expr::Bool(true, at(7));
    let computed = Expr::Ident("counter".into(), at(9));
    let neg = |x| Expr::Unary(UnOp::Neg, Box::new(x), at(11));
    let some = |x| Expr::Some(Box::new(x), at(12));
    let many = |xs| Expr::List(xs, at(13));
    let build = |xs| Expr::Call("empty".into(), xs, at(14));
    let template = |xs| Expr::Template(xs, at(15));
    for (ty, x) in [
        (Ty::Number, num()),
        (Ty::Number, neg(num())),
        (Ty::Number, neg(Expr::Number(0., at(3)))),
        (Ty::Number, neg(string())),
        (Ty::Number, computed.clone()),
        (Ty::Bool, yes.clone()),
        (Ty::String, string()),
        (
            Ty::String,
            Expr::Str("long text across the inline limit".into(), at(8)),
        ),
        (
            Ty::String,
            template(vec![
                TemplatePart::Text("β".into()),
                TemplatePart::Text("!".into()),
            ]),
        ),
        (
            Ty::String,
            template(vec![TemplatePart::Expr(computed.clone())]),
        ),
        (option.clone(), none()),
        (option.clone(), some(num())),
        (option.clone(), some(string())),
        (color.clone(), string()),
        (color.clone(), Expr::Str("γ".into(), at(6))),
        (bounded.clone(), many(vec![num()])),
        (bounded.clone(), many(vec![num(), num()])),
        (list.clone(), many(vec![])),
        (list.clone(), many(vec![num(), neg(num())])),
        (list.clone(), many(vec![num(), string(), none()])),
        (
            Ty::List(Box::new(option.clone())),
            many(vec![none(), some(num())]),
        ),
        (Ty::List(Box::new(Ty::Unknown)), many(vec![num()])),
    ] {
        emit(&app(ty), &row, &[named("x", x, 2)], false);
    }
    for x in [
        num(),
        string(),
        yes.clone(),
        none(),
        some(num()),
        many(vec![]),
        build(vec![]),
        Expr::Call("notEmpty".into(), vec![], at(4)),
        computed.clone(),
    ] {
        emit(&app(Ty::Unit), &row, &[named("x", x, 1)], false);
    }
    let s = app(Ty::Number);
    emit(
        &s,
        &row,
        &[named("y", yes.clone(), 1), named("x", num(), 2)],
        false,
    );
    emit(
        &s,
        &row,
        &[
            num(),
            named("bad", string(), 3),
            named("x", none(), 2),
            named("x", num(), 7),
            named("y", num(), 8),
        ],
        false,
    );
    let child = Ty::Record("Child".into());
    for (ty, x) in [
        (child.clone(), build(vec![named("n", num(), 9)])),
        (
            child.clone(),
            build(vec![named("n", none(), 9), named("n", num(), 10)]),
        ),
        (
            Ty::List(Box::new(child.clone())),
            many(vec![build(vec![]), build(vec![named("n", num(), 3)])]),
        ),
        (
            Ty::Option(Box::new(child.clone())),
            some(build(vec![named("n", none(), 2)])),
        ),
    ] {
        let mut s = app(ty);
        s.map.insert("Child".into(), vec![("n".into(), Ty::Number)]);
        emit(&s, &row, &[named("x", x, 1)], false);
    }
    emit(
        &app(Ty::List(Box::new(child))),
        &row,
        &[named("x", many(vec![build(vec![])]), 2)],
        false,
    );
}
