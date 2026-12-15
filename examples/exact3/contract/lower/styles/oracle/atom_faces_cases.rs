use super::*;
use exact_kernel_style::PropId;
type Scope = ();

#[derive(PartialEq)]
enum Ty {
    Record(String),
    List(Box<Ty>),
    BoundedList(Box<Ty>, u32),
    Other,
}
struct Lowerer<'a> {
    result: Option<Ty>,
    calls: &'a mut usize,
}
impl Lowerer<'_> {
    fn typed_code(&mut self, value: &Expr, _: &Scope, _: u16) -> Result<(Code, Ty), LowerError> {
        *self.calls += 1;
        match self.result.take() {
            None => err("fixture-type-failure", "refusal", value.span()),
            Some(t) => Ok((
                Code {
                    offset: 0x20001,
                    len: 17,
                },
                t,
            )),
        }
    }
}
include!("atom_faces_body.rs");

pub fn run() {
    let span = Span::point(14, 7);
    for mode in 0..=2 {
        for name in ["AtomFace", "atomFace", "AtomFace\0", "Other", ""] {
            for fail in [false, true] {
                for written in [false, true] {
                    let mut calls = 0;
                    let item = if name.is_empty() {
                        Ty::Other
                    } else {
                        Ty::Record(name.into())
                    };
                    let ty = match mode {
                        1 => Ty::List(Box::new(item)),
                        2 => Ty::BoundedList(Box::new(item), 3),
                        _ => item,
                    };
                    let mut lower = Lowerer {
                        result: (!fail).then_some(ty),
                        calls: &mut calls,
                    };
                    let mut rows = vec![];
                    let attr = Attr {
                        name: "atomFaces".into(),
                        value: Expr::Ident("list".into(), span),
                        span,
                        written,
                    };
                    let result = lower.bind_atom_faces(&attr, &(), 0, &mut rows);
                    assert_eq!(calls, 1);
                    let mut data = vec![];
                    let code = match result {
                        Ok(()) => {
                            assert_eq!(rows.len(), 1);
                            let row = &rows[0];
                            assert!(matches!(row.kind, BindingKind::Prop));
                            data.extend(row.id.to_le_bytes());
                            data.extend(row.expr.offset.to_le_bytes());
                            data.extend(row.expr.len.to_le_bytes());
                            data.push(row.written.into());
                            3
                        }
                        Err(e) => {
                            assert_eq!(span, e.span);
                            assert!(rows.is_empty());
                            if e.id == "fixture-type-failure" {
                                4
                            } else {
                                data.extend(format!("{}\0{}", e.id, e.message).as_bytes());
                                5
                            }
                        }
                    };
                    emit(
                        "atom_faces",
                        name,
                        &[mode, fail.into(), written.into()],
                        code,
                        &data,
                    );
                }
            }
        }
    }
}
