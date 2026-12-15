use super::*;
include!("component_body.rs");
include!("component_input.rs");

// Each service returns distinguishable row values at the original
// span. The border width is real so Rust performs its unit conversion.
fn pair(op: u8, at: Span) -> [Expr; 2] {
    [0, 1].map(|i| Expr::Str(format!("{op}-{i}"), at))
}
fn columns_longhand(_: &str, _: &str, at: Span) -> Result<Expr, LowerError> {
    Ok(Expr::Str("1-0".into(), at))
}
fn vertical_align(_: &str, at: Span) -> Result<[Expr; 2], LowerError> {
    Ok(pair(2, at))
}
fn font(s: &str, at: Span) -> Result<[Expr; 2], LowerError> {
    if s.is_empty() {
        return err("font-empty", "", at);
    }
    Ok(pair(4, at))
}
fn timeline(_: &str, _: &str, _: Span) -> Result<Vec<String>, LowerError> {
    Ok(vec!["5-0".into(), "5-1".into(), "5-2".into()])
}
fn columns(_: &str, at: Span) -> Result<[Expr; 2], LowerError> {
    Ok(pair(8, at))
}
fn text_box(_: &str, _: &str, _: Span) -> Result<[String; 2], LowerError> {
    Ok(["9-0".into(), "9-1".into()])
}
fn decoration(_: &str, _: Span) -> Result<String, LowerError> {
    Ok("10-0".into())
}
fn border(_: &str, text: &str, _: Span) -> Result<[String; 3], LowerError> {
    Ok([text.into(), "11-1".into(), "11-2".into()])
}

fn encode(v: &Expr, refs: &[&Expr], index: usize, data: &mut Vec<u8>) {
    let i = refs.iter().position(|a| a.span() == v.span()).unwrap();
    let mut op = 0;
    let mut pick = index as u8;
    let mut width = None;
    match v {
        Expr::Ternary(c, a, b, _) => {
            assert!(matches!(refs[i],Expr::Ternary(original,..) if c==original));
            encode(a, refs, index, data);
            encode(b, refs, index, data);
            op = 14;
        }
        Expr::Match {
            subject,
            var,
            some,
            none,
            ..
        } => {
            assert!(matches!(refs[i],Expr::Match{subject:s,var:n,..} if subject==s && var==n));
            encode(some, refs, index, data);
            encode(none, refs, index, data);
            op = 15;
        }
        Expr::Let {
            name, value, body, ..
        } => {
            assert!(matches!(refs[i],Expr::Let{name:n,value:e,..} if name==n && value==e));
            encode(body, refs, index, data);
            op = 16;
        }
        Expr::Str(s, _) if s == "baseline" => op = 3,
        Expr::Str(s, _) if s.starts_with("-exact-") => {
            op = 11;
            pick = 0;
        }
        Expr::Str(s, _) => {
            let (code, part) = s.split_once('-').unwrap();
            op = code.parse().unwrap();
            pick = part.parse().unwrap();
        }
        Expr::Number(n, _) if matches!(refs[i], Expr::Str(..)) => {
            op = 11;
            pick = 0;
            width = Some(n.to_bits());
        }
        Expr::Number(n, _) => {
            assert!(matches!(refs[i],Expr::Number(m,_) if m.to_bits()==n.to_bits()))
        }
        _ => assert_eq!(refs[i], v),
    }
    data.extend([i as u8, op, pick]);
    if op == 11 && pick == 0 {
        data.push(width.is_some().into());
        if let Some(bits) = width {
            data.extend(bits.to_le_bytes());
        }
    }
}
fn sample(name: &str, index: usize, width: &str, expr: &Expr) {
    let (refs, kinds, values) = component_inputs(expr);
    let mut input = vec![index as u8, refs.len() as u8];
    input.extend(kinds);
    for v in values {
        input.extend(v.to_le_bytes());
    }
    input.extend(width.as_bytes());
    let mut data = vec![];
    let status = match component(expr, name, index) {
        Ok(v) => {
            encode(&v, &refs, index, &mut data);
            0
        }
        Err(e) => {
            let i = refs.iter().position(|a| a.span() == e.span).unwrap();
            data.push(i as u8);
            let op = match e.id {
                "font-empty" => 6,
                "lower-attr-value" => 7,
                "lower-css-shorthand" if matches!(refs[i], Expr::Number(..)) => 12,
                "lower-css-shorthand" => 13,
                _ => unreachable!(),
            };
            if op != 6 {
                data.extend(format!("{}\0{}", e.id, e.message).as_bytes());
            }
            op
        }
    };
    emit("component", name, &input, status, &data);
}
fn nested(left: Expr, right: Expr) -> Expr {
    let at = |line| Span::point(line, 1);
    let test = || Box::new(Expr::Bool(false, at(100)));
    Expr::Let {
        name: "local".into(),
        value: test(),
        body: Box::new(Expr::Match {
            subject: test(),
            var: "v".into(),
            some: Box::new(Expr::Ternary(
                test(),
                Box::new(Expr::None(at(4))),
                Box::new(left),
                at(3),
            )),
            none: Box::new(right),
            span: at(2),
        }),
        span: at(1),
    }
}
pub fn run() {
    for (name, count) in [
        ("border", 12),
        ("border-top", 3),
        ("border-left", 3),
        ("border-bottom", 3),
        ("border-right", 3),
        ("column-rule", 3),
        ("outline", 3),
        ("column-count", 1),
        ("column-rule-width", 1),
        ("vertical-align", 2),
        ("font", 2),
        ("scroll-timeline", 2),
        ("view-timeline", 3),
        ("columns", 2),
        ("text-box", 2),
        ("text-box-edge", 1),
        ("text-decoration", 1),
    ] {
        for index in 0..count {
            let at = Span::point(5, 1);
            let other = Span::point(6, 1);
            for width in [
                "1px",
                "1.25pt",
                "-exact-hairline",
                "1e-100px",
                "0",
                "-0.00pt",
            ] {
                let v = Expr::Str(width.into(), at);
                sample(name, index, width, &v);
                sample(
                    name,
                    index,
                    width,
                    &nested(v, Expr::Str(width.into(), other)),
                );
            }
            for n in [
                -0.,
                0.,
                1.,
                -1.,
                0.5,
                1e75,
                f64::INFINITY,
                f64::NEG_INFINITY,
                f64::NAN,
                f64::MIN_POSITIVE,
            ] {
                sample(name, index, "", &Expr::Number(n, at));
            }
            sample(name, index, "", &Expr::None(at));
            sample(name, index, "", &Expr::Ident("x".into(), at));
            sample(
                name,
                index,
                "",
                &nested(Expr::Ident("x".into(), at), Expr::Number(-2., other)),
            );
            sample(
                name,
                index,
                "",
                &nested(Expr::Number(0., at), Expr::Ident("y".into(), other)),
            );
        }
    }
}
