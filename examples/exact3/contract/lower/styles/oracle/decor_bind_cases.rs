// The Rust binding method observes the empty table. Scope selection has
// separate vectors. The type service records the order of both requests.
use super::*;
use exact_kernel_style::PropId;
use std::collections::BTreeMap as Map;
type Scope = ();
#[derive(PartialEq)]
enum Ty {
    Record(String),
    Other,
}
enum Value {
    Object(Map<String, u32>),
}
impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let Self::Object(rows) = self;
        assert!(rows.is_empty());
        f.write_str("{}")
    }
}
#[derive(Default)]
struct Lowerer<'a> {
    decorations: Map<String, u32>,
    decoration_scopes: Map<u32, Vec<(String, String)>>,
    record: Option<&'a str>,
    failure: u8,
    calls: u8,
}
impl Lowerer<'_> {
    fn typed_code(&mut self, value: &Expr, _: &Scope, _: u16) -> Result<(Code, Ty), LowerError> {
        self.calls += 1;
        match self.calls {
            1 => assert!(matches!(value, Expr::Ident(..))),
            2 => assert!(matches!(value,Expr::Str(s,_) if s=="{}")),
            _ => panic!("extra typed code request"),
        };
        if self.failure == self.calls {
            return err("fixture-type-failure", "refusal", value.span());
        }
        let ty = self
            .record
            .map(|s| Ty::Record(s.into()))
            .unwrap_or(Ty::Other);
        Ok((
            Code {
                offset: 100 * u32::from(self.calls),
                len: 10 + u32::from(self.calls),
            },
            ty,
        ))
    }
}
include!("decor_bind_body.rs");
pub fn run() {
    let span = Span::point(18, 6);
    for tag in ["textarea", "input", "text", "textarea\0", ""] {
        for record in [
            Some("TextDecorations"),
            Some("Decorations"),
            Some("textdecorations"),
            None,
        ] {
            for failure in 0..=2 {
                for written in [true, false] {
                    let mut lower = Lowerer {
                        record,
                        failure,
                        ..Default::default()
                    };
                    let attr = Attr {
                        name: "decorations".into(),
                        value: Expr::Ident("d".into(), span),
                        span,
                        written,
                    };
                    let mut bindings = vec![];
                    let result = lower.bind_decorations(tag, &attr, &(), 0, &mut bindings);
                    let mut input = vec![u8::from(written), failure];
                    input.extend(record.unwrap_or_default().as_bytes());
                    let mut data = vec![lower.calls, bindings.len() as u8];
                    for row in bindings {
                        assert!(matches!(row.kind, BindingKind::Prop));
                        data.extend(row.id.to_le_bytes());
                        data.extend(row.expr.offset.to_le_bytes());
                        data.extend(row.expr.len.to_le_bytes());
                        data.push(u8::from(row.written));
                    }
                    let op = match result {
                        Ok(()) => 3,
                        Err(e) => {
                            assert_eq!(e.span, span);
                            if e.id == "fixture-type-failure" {
                                4
                            } else {
                                data.extend(format!("{}\0{}", e.id, e.message).as_bytes());
                                5
                            }
                        }
                    };
                    emit("decor_bind", tag, &input, op, &data);
                }
            }
        }
    }
}
