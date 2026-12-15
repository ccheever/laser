use contract_syntax::{Expr, Span, UnOp};
use contract_types::TypeError;
include!(env!("CT_LITERALS"));

fn hex(s: &str) -> String {
    s.bytes().map(|b| format!("{b:02x}")).collect()
}
fn emit(
    op: &str,
    name: &str,
    i: usize,
    a: &str,
    b: &str,
    form: u32,
    bits: u64,
    result: Result<(), TypeError>,
    span: Span,
) {
    let (tag, answer) = match result {
        Ok(()) => (0, String::new()),
        Err(e) => {
            assert_eq!(e.span, span);
            (
                match e.id {
                    "type-format-style" => 1,
                    "type-literal-digits" => 2,
                    _ => panic!("{}", e.id),
                },
                e.message,
            )
        }
    };
    println!(
        "{op}\t{}\t{i}\t{}\t{}\t{form}\t{bits}\t{tag}\t{}",
        hex(name),
        hex(a),
        hex(b),
        if answer.is_empty() {
            "-".into()
        } else {
            hex(&answer)
        }
    );
}
fn main() {
    let at = Span::point(7, 2);
    for (name, i, spec) in [
        ("formatDate", 1, "\"medium\" | \"month-year\""),
        ("toFixed", 1, "\"x\" | \"y\""),
        ("map", 0, "\"β\""),
        ("length", 0, "\"\""),
        ("formatNumber", 0, " | \"a\" | "),
        ("other", u32::MAX as usize, ""),
        ("n", 3, "\"a | b\""),
        ("at", 2, "\"a\" | \"x\" | \"abc\""),
    ] {
        for v in [
            None,
            Some("x"),
            Some("month-year"),
            Some("β"),
            Some(""),
            Some("long \"v\""),
        ] {
            let arg = v.map_or(Expr::None(at), |s| Expr::Str(s.into(), at));
            emit(
                "style",
                name,
                i,
                spec,
                v.unwrap_or(""),
                v.is_some() as u32,
                0,
                literals::literal_argument(name, i, spec, &arg),
                at,
            );
        }
    }
    for (name, i, lo, hi) in [
        ("toFixed", 1, "0", "100"),
        ("formatDecimal", 2, "1", "4"),
        ("foo", 0, "x", "bad"),
        ("length", 1, "-1.5", "3e1"),
    ] {
        for (form, v) in [
            (0, 0.0),
            (1, 0.0),
            (1, -0.0),
            (1, 1.0),
            (1, 4.0),
            (1, 100.0),
            (1, 101.0),
            (1, -1.0),
            (1, 1.25),
            (2, 0.0),
            (2, 3.5),
            (1, 9007199254740992.0),
            (1, f64::NAN),
            (1, f64::INFINITY),
            (1, f64::NEG_INFINITY),
        ] {
            let arg = match form {
                0 => Expr::Bool(true, at),
                1 => Expr::Number(v, at),
                _ => Expr::Unary(UnOp::Neg, Box::new(Expr::Number(v, at)), at),
            };
            emit(
                "digits",
                name,
                i,
                lo,
                hi,
                form,
                v.to_bits(),
                literals::digits_argument(name, i, (lo, hi), &arg),
                at,
            );
        }
    }
    let pos = Span::point(20, 1);
    for style in ["currency", "decimal", "compact", "percent", "Currency", ""] {
        for code in 0..3 {
            let mut args = vec![Expr::None(at), Expr::Str(style.into(), at)];
            if code == 1 {
                args.push(Expr::Number(3.0, pos));
            }
            if code == 2 {
                args.push(Expr::Str("USD".into(), pos));
            }
            emit(
                "currency",
                style,
                0,
                "",
                "",
                code,
                0,
                literals::currency_code(&args, at),
                if code == 0 { at } else { pos },
            );
        }
    }
    let words = ["", "a", "ab", "ba", "βx", "за", "e\u{301}", "é", "🙂", "👩‍💻"];
    for a in words {
        for b in words {
            println!(
                "distance\t{}\t0\t{}\t\t0\t0\t{}\t-",
                hex(a),
                hex(b),
                literals::edit_distance(a, b)
            );
        }
    }
    let mut seed = 947u32;
    for _ in 0..32 {
        let mut word = || {
            (0..7)
                .map(|_| {
                    seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                    ['α', 'b', 'c', '🦊'][(seed >> 30) as usize]
                })
                .collect::<String>()
        };
        let (a, b) = (word(), word());
        println!(
            "distance\t{}\t0\t{}\t\t0\t0\t{}\t-",
            hex(&a),
            hex(&b),
            literals::edit_distance(&a, &b)
        );
    }
}
