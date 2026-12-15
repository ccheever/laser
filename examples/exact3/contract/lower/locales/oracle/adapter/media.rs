use crate::{LowerError, Lowerer, expr, locales_projection::*};
use contract_syntax::{Attr, Expr, Span};
use contract_types::{Scope, Ty};
use exact_kernel_style::PropId;
use exact_plan::{BindingsRow, asm::Asm};
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Literal(u64);

pub(crate) fn literal(name: &str) -> Option<Literal> {
    match cl_ffi::cl_media_literal(name.as_bytes()).unwrap() {
        u64::MAX => None,
        x => Some(Literal(x)),
    }
}
pub(crate) fn check(kind: Literal, name: &str, value: &Expr, span: Span) -> Result<(), LowerError> {
    let mut data = vec![];
    crate::locales_projection::expr(&mut data, name, value);
    let mut dst = vec![0; data.len() + 128];
    result(
        cl_ffi::cl_media_check(kind.0, &data, &mut dst).unwrap(),
        &dst,
        |_| span,
    )
}
pub(crate) fn check_session(tag: &str, attrs: &[Attr]) -> Result<(), LowerError> {
    let data = pack(attrs);
    let mut dst = vec![0; data.len() + tag.len() + 256];
    result(
        cl_ffi::cl_media_check_session(tag.as_bytes(), &data, &mut dst).unwrap(),
        &dst,
        |i| attrs[i - 1].span,
    )
}
pub(crate) fn audio_rows(
    tag: &str,
    attrs: &[Attr],
    span: Span,
) -> Result<Option<Vec<Attr>>, LowerError> {
    let mut dst = [0; 160];
    let mut rows = vec![0; attrs.len() + 6];
    result(
        cl_ffi::cl_media_audio_rows(tag.as_bytes(), &pack(attrs), &mut rows, &mut dst).unwrap(),
        &dst,
        |i| attrs[i - 1].span,
    )?;
    if rows[0] == 0 {
        return Ok(None);
    }
    let [width, height, display, block, none] = AUDIO_NAMES;
    let implied = |name: &str, value| Attr {
        name: name.into(),
        value,
        span,
        written: crate::IMPLIED,
    };
    let hidden = || Expr::Str(none.into(), span);
    Ok(Some(
        rows[3..3 + rows[0] as usize]
            .iter()
            .map(|&op| match op {
                0xfffffffe => implied(width, Expr::Number(WIDTH, span)),
                0xfffffffd => implied(height, Expr::Number(HEIGHT, span)),
                0xfffffffc => implied(display, hidden()),
                0xfffffffb => {
                    let test = attrs[rows[1] as usize - 1].value.clone();
                    let shown = match rows[2] {
                        0 => Expr::Str(block.into(), span),
                        i => attrs[i as usize - 1].value.clone(),
                    };
                    implied(
                        display,
                        Expr::Ternary(Box::new(test), Box::new(shown), Box::new(hidden()), span),
                    )
                }
                i => attrs[i as usize - 1].clone(),
            })
            .collect(),
    ))
}
impl Lowerer<'_> {
    pub(crate) fn media_metadata(
        &mut self,
        a: &Attr,
        scope: &Scope,
        locals: u16,
        bindings: &mut Vec<BindingsRow>,
    ) -> Result<(), LowerError> {
        let ty = expr::compile(self, &mut Asm::new(), &a.value, scope, &mut { locals })?;
        let record = match &ty {
            Ty::Record(name) => name.as_str(),
            _ => "",
        };
        let (call, args): (&str, &[Expr]) = match &a.value {
            Expr::Call(n, v, _) => (n, v),
            _ => ("", &[]),
        };
        let mut data = vec![];
        for arg in args {
            match arg {
                Expr::NamedArg(n, ..) => row(&mut data, n, 4, &[]),
                _ => row(&mut data, "", 0, &[]),
            }
        }
        let mut rows = [0; 8];
        let text = ty.to_string();
        let mut dst = vec![0; text.len() + 256];
        result(
            cl_ffi::cl_media_metadata(
                record.as_bytes(),
                text.as_bytes(),
                call.as_bytes(),
                &data,
                &mut rows,
                &mut dst,
            )
            .unwrap(),
            &dst,
            |_| a.span,
        )?;
        for (i, pair) in rows.chunks_exact(2).enumerate() {
            let value = match pair[1] {
                0 => Expr::Member(Box::new(a.value.clone()), FIELDS[i].into(), a.span),
                j => match &args[j as usize - 1] {
                    Expr::NamedArg(_, v, _) => *v.clone(),
                    _ => unreachable!(),
                },
            };
            let (code, _) = self.typed_code(&value, scope, locals)?;
            bindings.push(crate::prop_row(
                PropId::from_wire(u16::try_from(pair[0]).expect("invalid prop ID")).unwrap(),
                code,
                a.written,
            ));
        }
        Ok(())
    }
}
