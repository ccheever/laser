use super::*;
use exact_plan::Value;
use std::cell::{Cell, RefCell};
include!("declaration_project.rs");
include!("shorthand_font.rs");
type Scope = ();
type FontUse = ();
thread_local! {
    static TRACE:RefCell<Vec<u8>>=const{RefCell::new(Vec::new())};
    static STOP:Cell<usize>=const{Cell::new(0)};
    static CALLS:Cell<usize>=const{Cell::new(0)};
}
fn step(op: u8, bytes: &[u8]) -> Result<(), LowerError> {
    TRACE.with(|t| {
        let mut b = t.borrow_mut();
        b.push(op);
        b.extend(bytes);
    });
    CALLS.set(CALLS.get() + 1);
    if CALLS.get() == STOP.get() {
        return err("sentinel", "", Span::default());
    }
    Ok(())
}
fn handle(v: &Expr) -> u8 {
    match v {
        Expr::Number(n, _) => *n as u8 + 3,
        Expr::Str(s, _) if s == "inherit" => 1,
        Expr::Str(s, _) if s == "unset" => 2,
        _ => panic!(),
    }
}
fn component(v: &Expr, _: &str, index: usize) -> Result<Expr, LowerError> {
    step(3, &[index as u8])?;
    Ok(Expr::Number(index as f64, v.span()))
}
struct Lowerer {
    b: Builder,
    cx: (),
    types: Types,
    token: bool,
}
struct Builder;
struct Types {
    shapes: (),
}
impl Builder {
    fn constant(&mut self, v: &Value) -> Code {
        assert!(matches!(v, Value::Bool(true)));
        TRACE.with(|t| t.borrow_mut().push(7));
        Code { offset: 99, len: 1 }
    }
}
impl Lowerer {
    fn type_font(
        &mut self,
        _: &Attr,
        _: &Scope,
        _: u16,
        _: &[FontUse],
        _: &mut Vec<BindingsRow>,
    ) -> Result<bool, LowerError> {
        step(0, &[])?;
        Ok(self.token)
    }
    fn typed_code(&mut self, v: &Expr, _: &Scope, _: u16) -> Result<(Code, ()), LowerError> {
        step(4, &[handle(v)])?;
        Ok((
            Code {
                offset: handle(v) as u32,
                len: 1,
            },
            (),
        ))
    }
}
mod values {
    use super::*;
    pub(super) fn check_style_value(
        _: &(),
        a: &Attr,
        rows: &[StyleId],
        _: &(),
        _: &[FontUse],
        _: &Scope,
        _: &(),
    ) -> Result<(), LowerError> {
        let mut b = vec![handle(&a.value), rows.len() as u8];
        b.extend(rows.iter().map(|&id| id as u8));
        step(5, &b)
    }
}
include!("shorthand_bind_body.rs");

fn sample(name: &str, v: Expr, written: bool, token: bool, stop: usize) {
    STOP.set(stop);
    CALLS.set(0);
    let mut lower = Lowerer {
        b: Builder,
        cx: (),
        types: Types { shapes: () },
        token,
    };
    let mut bindings = vec![];
    let (text, nodes, _) = project(&v);
    let mut input = vec![written.into(), token.into(), stop as u8, nodes.len() as u8];
    input.extend(nodes.iter().map(|&n| n as u8));
    input.extend(text);
    let attr = Attr {
        name: name.into(),
        span: v.span(),
        value: v,
        written,
    };
    let out = lower.bind_shorthand(&attr, &(), 5, &[], &mut bindings);
    let mut expected = TRACE.with(|t| t.take());
    expected.push(255);
    for b in bindings {
        assert_eq!(b.expr.len, 1);
        expected.extend([
            u8::from(b.kind == BindingKind::Prop),
            b.id as u8,
            (b.id >> 8) as u8,
            b.expr.offset as u8,
            b.written.into(),
        ]);
    }
    emit(
        "shorthand_bind",
        name,
        &input,
        u64::from(out.is_err()),
        &expected,
    );
}
pub fn run() {
    let at = Span::point(99, 1);
    for name in [
        "font",
        "border",
        "border-left",
        "column-rule",
        "column-count",
        "outline",
        "text-box",
        "text-decoration",
        "columns",
        "vertical-align",
        "view-timeline",
        "scroll-timeline",
    ] {
        for token in [true, false] {
            for written in [true, false] {
                for stop in [0, 1, 2, 3, 4, 5, 6, 7, 9, 10, 20, 36] {
                    sample(
                        name,
                        Expr::Str("title.large".into(), at),
                        written,
                        token,
                        stop,
                    );
                    if name == "font" || name == "columns" {
                        for word in ["inherit", " UNset ", "\u{a0}InHeRiT\t"] {
                            sample(name, Expr::Str(word.into(), at), written, token, stop);
                        }
                        sample(name, Expr::None(at), written, token, stop);
                    }
                }
            }
        }
    }
}
