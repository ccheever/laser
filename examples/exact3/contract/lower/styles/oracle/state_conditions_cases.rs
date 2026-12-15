use super::*;
use contract_lower::tags;
use contract_syntax::BinOp;
mod media {
    include!("state_media.rs");
}
mod values {
    use super::{media, tags, Expr};
    use exact_kernel_style::PropId;
    include!("state_words.rs");
    mod prop_syntax {
        include!("state_syntax.rs");
    }
    pub(crate) use prop_syntax::{prop_syntax, PropSyntax};
}

struct Lowerer {
    result: u8,
    request: Option<Span>,
}
enum Ty {
    Bool,
    Other,
}
struct Asm;
impl Asm {
    fn new() -> Self {
        Self
    }
}
mod expr {
    use super::*;
    pub(super) fn compile(
        cx: &mut Lowerer,
        _: &mut Asm,
        v: &Expr,
        _: (),
        _: &mut (),
    ) -> Result<Ty, LowerError> {
        assert!(cx.request.replace(v.span()).is_none());
        match cx.result {
            1 => Ok(Ty::Bool),
            2 => Ok(Ty::Other),
            _ => err("sentinel", "compile service", v.span()),
        }
    }
}
impl Lowerer {
    fn conditions(
        &mut self,
        base: &[Attr],
        first: &Attr,
    ) -> Result<(Option<Expr>, Option<Expr>), LowerError> {
        let locals = ();
        let scope = ();
        include!("state_conditions_body.rs")
    }
}
fn sample(words: &[(&str, u8)], result: u8) {
    let base: Vec<_> = words
        .iter()
        .enumerate()
        .map(|(i, &(s, k))| {
            let sp = Span::point(i as u32 + 1, 5);
            let value = match k {
                0 => Expr::Bool(false, sp),
                1 => Expr::Bool(true, sp),
                2 => Expr::Str("false".into(), sp),
                3 => Expr::Str("true".into(), sp),
                4 => Expr::Str("mixed".into(), sp),
                5 => Expr::Str("TRUE".into(), sp),
                6 => Expr::None(sp),
                _ => Expr::Number(42., sp),
            };
            Attr {
                name: s.into(),
                value,
                span: sp,
                written: i % 2 == 0,
            }
        })
        .collect();
    let span = Span::point(99, 2);
    let first = Attr {
        name: ":checked color".into(),
        value: Expr::None(span),
        span,
        written: true,
    };
    let index = |sp| base.iter().position(|a| a.span == sp).unwrap() as u8 + 1;
    let mut cx = Lowerer {
        result,
        request: None,
    };
    let answer = cx.conditions(&base, &first);
    let request = cx.request.map(index).unwrap_or(0);
    let mut input = vec![result];
    input.extend(Stream::attrs(&base).data);
    let mut out = vec![];
    match answer {
        Err(e) => {
            assert_eq!(e.id, "sentinel");
            assert_eq!(index(e.span), request);
        }
        Ok((disabled, checked)) => {
            out.push(disabled.map(|v| index(v.span())).unwrap_or(0));
            let mut rows = vec![];
            let mut term = checked.as_ref();
            while let Some(v) = term {
                let (expr, combine) = match v {
                    Expr::Binary(BinOp::Or, a, b, sp) => {
                        assert_eq!(*sp, span);
                        term = Some(a);
                        (b.as_ref(), 8)
                    }
                    _ => {
                        term = None;
                        (v, 0)
                    }
                };
                let n = index(expr.span());
                let raw = &base[n as usize - 1].value;
                let op = match expr {
                    Expr::Bool(b, _) if !matches!(raw, Expr::Bool(..)) => 2 + u8::from(*b),
                    Expr::Binary(BinOp::Eq, a, b, sp) => {
                        assert_eq!(a.span(), *sp);
                        assert!(matches!(b.as_ref(),Expr::Str(s,at) if s=="true" && at==sp));
                        4
                    }
                    _ => 1,
                };
                rows.push([n, op + combine]);
            }
            out.extend(rows.into_iter().rev().flatten());
        }
    }
    emit("state_conditions", "", &input, request.into(), &out);
}
pub fn run() {
    let names = [
        "disabled",
        "checked",
        "aria-checked",
        "aria-selected",
        "aria-pressed",
        "other",
    ];
    sample(&[], 1);
    for name in names {
        for k in 0..8 {
            for result in 1..=3 {
                sample(&[(name, k)], result);
                sample(
                    &[
                        ("aria-pressed", 7),
                        ("aria-selected", 3),
                        ("disabled", 1),
                        ("checked", 2),
                        ("aria-checked", 2),
                        (name, k),
                    ],
                    result,
                );
                sample(
                    &[(name, k), ("aria-pressed", 3), (name, (k + 1) % 8)],
                    result,
                );
            }
        }
    }
}
