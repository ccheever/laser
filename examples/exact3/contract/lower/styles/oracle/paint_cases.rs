// Observe the pinned declaration method at its component and validation
// boundaries. The map only needs the row IDs to observe publication.
use super::*;
use contract_syntax::{File, StyleDecl};
use std::collections::BTreeMap;
enum Ty {
    String,
    Number,
}
#[derive(Default)]
struct Scope;
enum Value {
    Array(Vec<u16>),
}
macro_rules! json {
    ([$id:expr, $value:expr]) => {{
        let _ = $value;
        $id
    }};
    ($value:ident) => {{
        let _ = $value;
    }};
}
#[derive(Default)]
struct Lowerer<'a> {
    decorations: BTreeMap<String, Value>,
    requests: Vec<(u8, StyleId)>,
    marker: std::marker::PhantomData<&'a ()>,
}
impl Lowerer<'_> {
    fn check_style(
        &mut self,
        _: &Attr,
        ids: &[StyleId],
        ty: &Ty,
        _: &[()],
        _: &Scope,
    ) -> Result<(), LowerError> {
        assert_eq!(ids.len(), 1);
        self.requests.push((
            match ty {
                Ty::String => 1,
                Ty::Number => 2,
            },
            ids[0],
        ));
        Ok(())
    }
}
mod shorthands {
    pub(super) use super::super::rows;
    use super::*;
    thread_local! {pub static REQUEST:std::cell::Cell<bool>=const{std::cell::Cell::new(false)};}
    pub fn component(v: &Expr, key: &str, i: usize) -> Result<Expr, LowerError> {
        assert_eq!((key, i), ("text-decoration", 0));
        REQUEST.with(|r| assert!(!r.replace(true)));
        Ok(v.clone())
    }
}
include!("paint_body.rs");

pub fn run() {
    for style in ["S", "é\0s", ""] {
        for name in [
            "color",
            "background-color",
            "text-decoration",
            "text-decoration-line",
            "text-shadow",
            "text-decoration-style",
            "padding",
            "Color",
            "",
            "x\0y",
            ":active color",
            "色",
        ] {
            let at = Span::point(2, 7);
            for (kind, value) in [
                Expr::Ident("x".into(), at),
                Expr::Str("underline".into(), at),
                Expr::Number(3., at),
            ]
            .into_iter()
            .enumerate()
            {
                let mut file = File::default();
                file.decorations.push(StyleDecl {
                    name: style.into(),
                    base: None,
                    params: vec![],
                    reduced_motion: vec![],
                    attrs: vec![Attr {
                        name: name.into(),
                        value,
                        span: at,
                        written: true,
                    }],
                    span: Span::point(7, 3),
                });
                let mut cx = Lowerer::default();
                for duplicate in [false, true] {
                    let result = cx.declare_decorations(&file);
                    let component = shorthands::REQUEST.with(|r| r.take());
                    let mut reply = kind as u8;
                    if component {
                        emit("paint", style, name.as_bytes(), 3 << 32, &[reply]);
                        reply += 3;
                    }
                    if let Some((ty, id)) = cx.requests.pop() {
                        let Value::Array(rows) = &cx.decorations[style];
                        assert_eq!(rows, &[id as u16]);
                        emit(
                            "paint",
                            style,
                            name.as_bytes(),
                            (u64::from(ty) << 32) | id as u64,
                            &[reply],
                        );
                        reply = 6 + u8::from(duplicate);
                    }
                    match result {
                        Err(e) => {
                            assert_eq!(e.span, if duplicate { Span::point(7, 3) } else { at });
                            let mut bytes = vec![reply];
                            bytes.extend(format!("{}\0{}", e.id, e.message).as_bytes());
                            emit(
                                "paint",
                                style,
                                name.as_bytes(),
                                (5 << 32) | (bytes.len() - 1) as u64,
                                &bytes,
                            );
                            break;
                        }
                        Ok(()) => {
                            assert!(!duplicate);
                            emit("paint", style, name.as_bytes(), 4 << 32, &[reply]);
                        }
                    }
                }
            }
        }
    }
}
