use super::*;
use exact_forma as forma;
use exact_plan::Value;

type Scope = ();
type FontUse = ();
struct Builder {
    marked: bool,
}
impl Builder {
    fn constant(&mut self, value: &Value) -> Code {
        assert!(!self.marked && matches!(value, Value::Bool(true)));
        self.marked = true;
        Code { offset: 31, len: 7 }
    }
}
struct Lowerer {
    b: Builder,
    cx: Option<Vec<StyleId>>,
    declared_fonts: (),
    element_children: bool,
    called: bool,
    fail: bool,
}
impl Lowerer {
    fn typed_code(&mut self, _: &Expr, _: &Scope, locals: u16) -> Result<(Code, ()), LowerError> {
        assert!(!self.called);
        self.called = true;
        if self.fail {
            return err("fixture-type-failure", "refusal", Span::default());
        }
        Ok((
            Code {
                offset: u32::from(locals),
                len: 23,
            },
            (),
        ))
    }
}

fn tokens_named(
    cx: &Option<Vec<StyleId>>,
    a: &Attr,
    kind: forma::Kind,
    _: &[FontUse],
    _: &(),
    _: bool,
) -> Result<Option<Vec<StyleId>>, LowerError> {
    assert_eq!(kind == forma::Kind::Type, a.name == "font");
    Ok(cx.clone())
}
include!("binding_body.rs");

pub fn run() {
    use StyleId::*;
    let all = [FontStyle, FontWeight, FontSize, LineHeight, FontFamily];
    for kind in [forma::Kind::Type, forma::Kind::Family] {
        let is_type = kind == forma::Kind::Type;
        for mask in 0..=if is_type { 32 } else { 1 } {
            let selected = mask != 0;
            let ids: Vec<_> = all
                .iter()
                .enumerate()
                .filter(|(i, _)| selected && ((mask - 1) & (1 << i)) != 0)
                .map(|(_, x)| *x)
                .collect();
            for written in [false, true] {
                for fail in [false, true] {
                    let mut lower = Lowerer {
                        b: Builder { marked: false },
                        cx: selected.then_some(ids.clone()),
                        declared_fonts: (),
                        element_children: false,
                        called: false,
                        fail,
                    };
                    let a = Attr {
                        name: if is_type { "font" } else { "font-family" }.into(),
                        value: Expr::None(Span::default()),
                        span: Span::default(),
                        written,
                    };
                    let mut out = vec![];
                    let result = if is_type {
                        lower.type_font(&a, &(), 65535, &[], &mut out)
                    } else {
                        lower.family_token(&a, &(), 65535, &mut out)
                    };
                    let status = match result {
                        Ok(false) => 0,
                        Ok(true) => 3,
                        Err(e) => {
                            assert_eq!(e.id, "fixture-type-failure");
                            4
                        }
                    };
                    let mut data = vec![
                        kind as u8,
                        u8::from(selected),
                        u8::from(written),
                        u8::from(fail),
                    ];
                    data.extend(ids.iter().map(|x| *x as u8));
                    let mut bytes = vec![u8::from(lower.called), u8::from(lower.b.marked)];
                    for row in out {
                        bytes.push(row.kind as u8);
                        bytes.extend(row.id.to_le_bytes());
                        bytes.extend(row.expr.offset.to_le_bytes());
                        bytes.extend(row.expr.len.to_le_bytes());
                        bytes.push(u8::from(row.written));
                    }
                    emit("type_bindings", "", &data, status, &bytes);
                }
            }
        }
    }
}
