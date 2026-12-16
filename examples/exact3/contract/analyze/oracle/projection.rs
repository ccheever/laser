// Stock driver only. No part of this file is linked into contract-analyze.
use contract_syntax::{IdCarrier, Span, TypeExpr};
use contract_types::Ty;
#[derive(Default)]
pub struct SpanIds(std::collections::HashMap<Span, u32>);
impl SpanIds {
    pub fn id(&mut self, at: Span, spans: &mut Vec<Span>) -> u32 {
        *self.0.entry(at).or_insert_with(|| {
            let n = spans.len().try_into().unwrap();
            spans.push(at);
            n
        })
    }
}
pub fn checked(t: &Ty, param: bool) -> String {
    match t {
        Ty::Unknown => String::new(),
        Ty::Action(_) if !param => "action".into(),
        _ => t.to_string(),
    }
}
pub fn syntax(t: &TypeExpr) -> String {
    t.to_string()
}
pub fn number(n: f64) -> String {
    n.to_string()
}
pub fn boolean(n: bool) -> String {
    n.to_string()
}
pub fn cases() {
    use super::{hex, pack::Packet};
    fn emit(mode: u32, b: &Packet, expected: std::string::String) {
        let words = |ns: &[u32]| ns.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
        let cells = b
            .cells
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(",");
        println!(
            "{mode}:{}:{cells}:{}:{}:{}:{}",
            words(&b.p),
            words(&b.ranges),
            words(&b.edges),
            hex(&b.text),
            hex(expected.as_bytes())
        )
    }
    use Ty::*;
    let names = vec!["".into(), "λ\n\"\\\0".into(), "a\u{301}".into()];
    let mut ts = vec![
        Enum(names.clone()),
        Id("a".into(), IdCarrier::Number),
        Id("b".into(), IdCarrier::String),
        TaggedEnum("tag".into()),
        Number,
        String,
        Bool,
        Unit,
        Option(Box::new(Unknown)),
        List(Box::new(Bool)),
        BoundedList(Box::new(Number), u32::MAX),
        Record("r".into()),
        Action(None),
        Action(Some(vec![])),
        Unknown,
    ];
    ts.push(Action(Some(ts.clone())));
    ts.push(List(Box::new(ts.last().unwrap().clone())));
    for t in ts {
        let mut b = Packet::default();
        b.ty(&t);
        for param in [false, true] {
            emit(param as u32, &b, checked(&t, param))
        }
    }
    let s = Span::point(1, 1);
    use TypeExpr as T;
    let t = T::Named("n".into(), s);
    let mut ts = vec![
        T::Enum(names, s),
        T::Id("x".into(), IdCarrier::String, s),
        T::Id("y".into(), IdCarrier::Number, s),
        t.clone(),
        T::Option(Box::new(t.clone()), s),
        T::List(Box::new(t.clone()), s),
        T::BoundedList(Box::new(t), u32::MAX.try_into().unwrap(), s),
        T::Action(None, s),
        T::Action(Some(vec![]), s),
        T::Infer(s),
    ];
    ts.push(T::Action(Some(ts.clone()), s));
    for t in ts {
        let mut b = Packet::default();
        b.syntax(&t);
        emit(2, &b, syntax(&t))
    }
    for n in [
        0.,
        -0.,
        1.,
        0.5,
        0.1,
        -10.25,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NAN,
        -f64::NAN,
        f64::from_bits(1),
        f64::MAX,
        f64::MIN_POSITIVE,
    ] {
        emit(
            3,
            &Packet {
                cells: vec![n.to_bits()],
                ..Packet::default()
            },
            number(n),
        );
    }
    for n in [false, true] {
        emit(
            4,
            &Packet {
                cells: vec![n as u64],
                ..Packet::default()
            },
            boolean(n),
        )
    }
}
