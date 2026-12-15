use super::*;
use contract_lower::tags;
include!("state_rules.rs");

pub fn run() {
    emit("press", "", &[], 0, PRESS_OPACITY_TO.as_bytes());
    for &id in StyleId::ALL.iter() {
        emit(
            "row_name",
            "",
            &[],
            id as u64,
            row_name(id).unwrap_or_default().as_bytes(),
        );
    }
    let span = Span::point(2, 1);
    let ident = Expr::Ident("c".into(), span);
    let text = |s: &str| Expr::Str(s.into(), span);
    let mut names = vec!["", "width", "Color", "border-inline-color", "λ"];
    names.extend(RUNNER_ROWS);
    names.extend(HOST_ROWS);
    names.extend(ACTIVE_ROWS.iter().map(|(key, _)| *key));
    names.extend(SIDES);
    names.sort_unstable();
    names.dedup();
    for name in names {
        let target = match active_target(name) {
            Some(tags::AttrTarget::Styles([id])) => *id as u64,
            None => u32::MAX as u64,
            _ => unreachable!(),
        };
        emit("target", name, &[], target, &[]);
        for state in [
            "disabled",
            "checked",
            "active",
            "hover",
            "focus-visible",
            "other",
            "",
        ] {
            let flags = u64::from(admitted(name, state)) | (u64::from(literal_rows(state)) << 1);
            emit(
                "state",
                state,
                name.as_bytes(),
                flags,
                checked_as(state, name).as_bytes(),
            );
            let mut values = vec![(false, ident.clone()), (true, ident.clone())];
            if name == "color" || name == "background-color" {
                for value in [
                    text("inherit"),
                    text("INHERIT\t"),
                    text("\u{2003}CurrentColor "),
                    text("red"),
                    text(""),
                    text("inherited"),
                    text("currenTcolor!"),
                    Expr::Bool(true, span),
                    Expr::Bool(false, span),
                    Expr::Number(0., span),
                    Expr::None(span),
                    Expr::Call("color".into(), vec![], span),
                    Expr::Unary(
                        contract_syntax::UnOp::Neg,
                        Box::new(Expr::Number(1., span)),
                        span,
                    ),
                ] {
                    values.push((true, value.clone()));
                    values.push((false, value));
                }
            }
            for (check_values, value) in values {
                let attr = Attr {
                    name: name.into(),
                    value,
                    span: Span::point(1, 1),
                    written: true,
                };
                let (code, bytes) = match refusal(state, &attr, check_values) {
                    Some(err) => {
                        let bytes = format!("{}\0{}", err.id, err.message).into_bytes();
                        ((u64::from(err.span.line) << 32) | bytes.len() as u64, bytes)
                    }
                    None => (0, vec![]),
                };
                emit(
                    if check_values { "value" } else { "lint" },
                    state,
                    &Stream::attrs(&[attr]).data,
                    code,
                    &bytes,
                );
            }
        }
    }
}

include!("state_choices.rs");
