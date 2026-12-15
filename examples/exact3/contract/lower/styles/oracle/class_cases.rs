use super::*;
use contract_syntax::state::state_of;
include!("class_body.rs");
include!("class_input.rs");

// Record whether by_row requests expansion independently of the projection.
fn longhands(_: &Attr) -> Option<Vec<Attr>> {
    Some(Vec::new())
}

fn attr(name: &str) -> Attr {
    let span = Span::point(81, 3);
    Attr {
        name: name.into(),
        value: Expr::Str("solid".into(), span),
        span,
        written: true,
    }
}

fn check(a: &Attr, peer: &Attr, defaults: &[(StyleId, u8)]) {
    let span = Span::point(93, 1);
    let peers = [a, peer, a];
    let mut input = vec![];
    let rows = ids(a);
    input.push(u8::try_from(rows.len()).unwrap());
    input.extend(rows);
    input.push(u8::try_from(defaults.len()).unwrap());
    for (row, _) in defaults {
        input.push(*row as u8);
    }
    for (_, value) in defaults {
        input.push(*value);
    }
    input.extend(pool(&peers));
    let values: Vec<_> = defaults
        .iter()
        .map(|(row, value)| {
            let expr = match *value {
                0 => Expr::None(a.span),
                1 => Expr::Str("first".into(), a.span),
                2 => Expr::Str("first".into(), span),
                _ => Expr::Str("other".into(), a.span),
            };
            (*row, expr)
        })
        .collect();
    let default = match absent(a, &values, span) {
        None => 0,
        Some(Expr::None(location)) if location == span => 1,
        Some(expr) => 2 + defaults[values.iter().position(|(_, v)| *v == expr).unwrap()].1,
    };
    let expanded = by_row(std::slice::from_ref(a), &peers, &values);
    if !expanded.is_empty() {
        assert_eq!(expanded, std::slice::from_ref(a));
    }
    emit(
        "class_defaults",
        &a.name,
        &input,
        default as u64,
        &[expanded.is_empty() as u8],
    );
}

pub fn run() {
    let all: Vec<_> = [
        "margin",
        "margin-top",
        "margin-bottom",
        "margin-inline",
        "margin-left",
        "padding",
        "padding-left",
        "border",
        "border-color",
        "border-top-color",
        "outline",
        "display",
        "color",
        "flex",
        "flex-basis",
        "font",
        "font-style",
        "text-decoration",
        "text-decoration-line",
        "id",
        "zz",
        ":active margin",
        ":active margin-top",
        ":hover margin-top",
        ":checked margin",
        ":checked margin-left",
        ":unknown margin",
        ":active color",
        ":focus-visible color",
        ":hover padding",
    ]
    .iter()
    .map(|name| attr(name))
    .collect();
    for a in &all {
        for b in &all {
            check(a, b, &[]);
        }
        let rows = crate::anatomy::rows_of(a);
        for value in 0..4 {
            let mut defaults: Vec<_> = rows.iter().map(|id| (*id, value)).collect();
            check(a, a, &defaults);
            for &id in &rows {
                check(a, a, &[(id, value)]);
                defaults.push((id, (value + 1) % 4));
                check(a, a, &defaults);
            }
            defaults.reverse();
            check(a, a, &defaults);
        }
    }
}
