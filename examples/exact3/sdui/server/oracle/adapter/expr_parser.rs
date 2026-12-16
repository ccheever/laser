use crate::template::span;
use ss_bindings::ffi;

fn materialize(t: &mut std::slice::Iter<'_, u64>, b: &[u8]) -> FormulaExpr {
    fn next(t: &mut std::slice::Iter<'_, u64>) -> u64 {
        *t.next().unwrap()
    }
    fn string(b: &[u8], s: u64) -> String {
        let i = s as u32 as usize;
        std::str::from_utf8(&b[i..i + (s >> 32) as usize])
            .unwrap()
            .into()
    }
    use FormulaExpr::*;
    match next(t) {
        0 => Lit(match next(t) {
            0 => ScalarValue::Number(f64::from_bits(next(t))),
            1 => ScalarValue::Bool(next(t) != 0),
            _ => ScalarValue::Str(string(b, next(t))),
        }),
        1 => Cell(next(t) as u16),
        2 => Calc(next(t) as u16),
        3 => LoopVar,
        4 => Unary(
            UnaryOp::from_tag(next(t) as u8).unwrap(),
            Box::new(materialize(t, b)),
        ),
        5 => Binary(
            BinaryOp::from_tag(next(t) as u8).unwrap(),
            Box::new(materialize(t, b)),
            Box::new(materialize(t, b)),
        ),
        6 => Ternary(
            Box::new(materialize(t, b)),
            Box::new(materialize(t, b)),
            Box::new(materialize(t, b)),
        ),
        7 => Math(
            MathFn::from_tag(next(t) as u8).unwrap(),
            (0..next(t)).map(|_| materialize(t, b)).collect(),
        ),
        8 => {
            let fmt = NumFmt::from_tag(next(t) as u8).unwrap();
            Format(Box::new(materialize(t, b)), fmt)
        }
        9 => Interp(
            (0..next(t))
                .map(|_| {
                    if next(t) == 0 {
                        InterpPart::Literal(string(b, next(t)))
                    } else {
                        InterpPart::Expr(materialize(t, b))
                    }
                })
                .collect(),
        ),
        10 => TableLookup {
            table: next(t) as u16,
            col: next(t) as u16,
            row_idx: Box::new(materialize(t, b)),
        },
        11 => TableCount {
            table: next(t) as u16,
            col: next(t) as u16,
            op: BinaryOp::from_tag(next(t) as u8).unwrap(),
            rhs: Box::new(materialize(t, b)),
        },
        _ => unreachable!(),
    }
}

fn parse(s: &str, c: &ParseCtx<'_>, interp: bool) -> Result<FormulaExpr, ParseError> {
    let mut ctx = vec![];
    let mut names = vec![];
    let mut row = |k: u64, id: u16, n: &str| ctx.extend([k, id as u64, span(&mut names, n)]);
    for (n, id) in c.cells {
        row(1, *id, n)
    }
    for (n, id) in c.calcs {
        row(2, *id, n)
    }
    if let Some(n) = c.loop_var {
        row(3, 0, n)
    }
    for (i, t) in c.tables.iter().enumerate() {
        row(4, i as u16, &t.name);
        for (j, n) in t.cols.iter().enumerate() {
            row(5 + i as u64, j as u16, n)
        }
    }
    let mut b = s.as_bytes().to_vec();
    let mut t = vec![0; ss_bindings::extent(4 * s.len() + 8)];
    let r = ffi::ss_parse_formula(&mut b, s.len() as u32, &names, &ctx, interp, &mut t).unwrap();
    match r as u32 {
        0 => Ok(materialize(&mut t[..(r >> 32) as usize].iter(), &b)),
        code => {
            let mut message = vec![0; ss_bindings::extent(s.len() * 10 + 128)];
            let n = ffi::ss_formula_error(code, &b, &t, &mut message).unwrap();
            assert_ne!(n, 0);
            message.truncate(n as usize);
            Err(ParseError(String::from_utf8(message).unwrap()))
        }
    }
}
pub fn parse_formula(input: &str, ctx: &ParseCtx<'_>) -> Result<FormulaExpr, ParseError> {
    parse(input, ctx, false)
}
pub fn parse_interp(template: &str, ctx: &ParseCtx<'_>) -> Result<FormulaExpr, ParseError> {
    parse(template, ctx, true)
}
