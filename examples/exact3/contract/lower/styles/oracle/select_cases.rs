// Exercise the complete pinned function for first-match lookup, labels,
// simple inheritance, diagnostics and the order of both lookup requests.
// Empty ternary arms isolate these decisions from class row pairing.
use super::*;
mod wire {
    include!("select_input.rs");
}
struct Lowerer<'a>(&'a ());
impl Lowerer<'_> {
    fn class_with_sides(
        &self,
        _: &[Attr],
        rows: &[Attr],
        _: Span,
    ) -> Result<Vec<Attr>, LowerError> {
        Ok(rows.to_vec())
    }
}
pub mod grouped {
    use super::*;
    pub fn grouped_choice(_: &[Attr], _: &[Attr], _: &[Attr]) -> Result<bool, LowerError> {
        unreachable!()
    }
}
pub mod selection {
    use super::*;
    pub struct Choice(pub u8, pub u8);
    impl Choice {
        pub fn row(_: &Expr, span: Span) -> Self {
            Self((span.line - 120) as u8, 255)
        }
        pub fn unwritten(_: Span) -> Self {
            Self(255, 255)
        }
        pub fn choose(
            _: Expr,
            a: Self,
            b: Self,
            _: Option<Span>,
            _: Option<Span>,
        ) -> Result<Self, LowerError> {
            Ok(Self(a.0, b.0))
        }
    }
}
mod pair_wire {
    include!("pair_input.rs");
}
include!("pair_cases.rs");
include!("merge_cases.rs");
use contract_syntax::state::state_of;
include!("class_body.rs");
fn longhands(_: &Attr) -> Option<Vec<Attr>> {
    unreachable!()
}
include!("class_mapped.rs");

fn sample(mut attrs: Vec<Attr>, class: Attr, found: [bool; 2], present: bool) {
    let (kinds, left, right, at) = wire::input(&class);
    let pos = if present { attrs.len() + 1 } else { 0 };
    if present {
        attrs.push(class.clone());
        attrs.push(Attr {
            name: "class".into(),
            value: Expr::None(Span::default()),
            span: Span::point(94, 2),
            written: true,
        });
    }
    let names = wire::names(&attrs);
    let mut input = vec![
        pos as u8,
        kinds[0],
        kinds[1],
        kinds[2],
        right.len() as u8,
        names.len() as u8,
    ];
    input.extend(right.as_bytes());
    input.extend(names);
    let direct = matches!(class.value, Expr::Ident(..));
    let rows: Vec<_> = ["color", "width", "color", "é"]
        .iter()
        .enumerate()
        .map(|(i, name)| Attr {
            name: name.to_string(),
            value: Expr::None(Span::default()),
            span: Span::point(120 + i as u32, 1),
            written: true,
        })
        .collect();
    let calls = std::cell::RefCell::new(Vec::new());
    let lookup = |name: &str| {
        let mut calls = calls.borrow_mut();
        let i = calls.len();
        assert_eq!(name, [left, right][i]);
        calls.push(found[i] as u8);
        found[i].then_some(if direct { rows.as_slice() } else { &[] })
    };
    let result = rows_mapped(&attrs, &lookup, &[], None, None);
    input.extend(calls.into_inner());
    let mut mask = 0;
    let (status, out) = match result {
        Ok(None) => (0, vec![]),
        Ok(Some((label, items))) => {
            for item in items {
                mask |= 1u64 << (item.span.line - 120);
            }
            (if direct { 3 } else { 4 }, label.into_bytes())
        }
        Err(e) => {
            let i = at.iter().position(|&s| s == e.span).unwrap();
            (
                5 + i as u64,
                format!("{}\0{}", e.id, e.message).into_bytes(),
            )
        }
    };
    emit("class_select", left, &input, status | (mask << 8), &out);
}
pub fn run() {
    let attr = |name: &str, value| Attr {
        name: name.into(),
        value,
        span: Span::point(91, 1),
        written: true,
    };
    let expr = |i: usize, at: u32| {
        let span = Span::point(at, 3);
        match i {
            0 => Expr::None(span),
            1 => Expr::Ident("A".into(), span),
            2 => Expr::Ident("é/B".into(), span),
            3 => Expr::Ident("".into(), span),
            4 => Expr::Str("A".into(), span),
            _ => Expr::Ternary(
                Box::new(Expr::None(span)),
                Box::new(Expr::None(span)),
                Box::new(Expr::None(span)),
                span,
            ),
        }
    };
    let condition = || expr(1, 90);
    let pair = |a, b| {
        Expr::Ternary(
            Box::new(condition()),
            Box::new(expr(a, 92)),
            Box::new(expr(b, 93)),
            Span::point(90, 1),
        )
    };
    for own in [
        vec![],
        vec!["color"],
        vec!["width", "é"],
        vec!["Class", "color", "width", "é"],
    ] {
        let own: Vec<_> = own.iter().map(|n| attr(n, condition())).collect();
        sample(own.clone(), attr("class", expr(1, 92)), [true, true], false);
        for found in [[true, true], [false, false], [true, false]] {
            for i in 0..5 {
                sample(own.clone(), attr("class", expr(i, 92)), found, true);
            }
            for i in 0..6 {
                for j in 0..6 {
                    if i == j && (1..=3).contains(&i) && found == [true, false] {
                        continue;
                    }
                    sample(own.clone(), attr("class", pair(i, j)), found, true);
                }
            }
        }
    }
}
