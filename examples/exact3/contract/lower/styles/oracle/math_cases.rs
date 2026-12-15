use super::*;
use contract_syntax::{BinOp, UnOp};

fn check(op: u8, a: f64, b: f64, expr: Expr) {
    let mut budget = Budget::new();
    let value = fold::<false>(&expr, &|_| None, &mut Vec::new(), 0, &mut budget).unwrap();
    let mut input = vec![op];
    input.extend(a.to_bits().to_le_bytes());
    input.extend(b.to_bits().to_le_bytes());
    let mut expected = Vec::new();
    match &value {
        Constant::Bool(flag) => {
            expected.push(2);
            expected.extend(u64::from(*flag).to_le_bytes());
        }
        Constant::Number(v) => {
            expected.push(1);
            expected.extend(v.to_bits().to_le_bytes());
        }
        Constant::Str(_) => unreachable!(),
    }
    expected.extend(text(value).into_string().as_bytes());
    emit("fold_math", "", &input, 0, &expected);
}

pub fn run() {
    let at = Span::point(14, 23);
    let num = |n| Box::new(Expr::Number(n, at));
    let operands = [
        -0.0, 0.0, 1.0, -2.0, 0.5, 3.25, 1.0e-7, 1.0e21,
        f64::MAX, f64::from_bits(1), f64::INFINITY, f64::NEG_INFINITY, f64::NAN,
    ];
    for a in operands {
        check(1, a, 0.0, Expr::Unary(UnOp::Neg, num(a), at));
        for b in operands {
            for (i, op) in [
                BinOp::Add, BinOp::Sub, BinOp::Mul, BinOp::Div, BinOp::Rem, BinOp::Eq,
                BinOp::Ne, BinOp::Lt, BinOp::Le, BinOp::Gt, BinOp::Ge,
            ].into_iter().enumerate() {
                check(2 + i as u8, a, b, Expr::Binary(op, num(a), num(b), at));
            }
        }
    }
}
