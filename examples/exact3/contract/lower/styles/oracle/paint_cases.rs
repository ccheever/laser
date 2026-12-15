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
thread_local! {
    static EVENTS: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

#[derive(Default)]
struct Published(BTreeMap<String, Value>);
impl Published {
    fn insert(&mut self, name: String, value: Value) -> Option<Value> {
        let Value::Array(rows) = &value;
        EVENTS.with(|log| log.borrow_mut().extend([2, self.0.len() as u8, rows.len() as u8]));
        self.0.insert(name, value)
    }
}
impl std::ops::Deref for Published {
    type Target = BTreeMap<String, Value>;
    fn deref(&self) -> &Self::Target { &self.0 }
}
#[derive(Default)]
struct Lowerer<'a> {
    decorations: Published,
    stop: usize,
    requests: Vec<(u8, StyleId)>,
    marker: std::marker::PhantomData<&'a ()>,
}
impl Lowerer<'_> {
    fn check_style(
        &mut self,
        attr: &Attr,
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
        EVENTS.with(|log| log.borrow_mut().extend([1, attr.span.line as u8, attr.span.col as u8]));
        if self.requests.len() == self.stop {
            return err("check-refused", "style", attr.span);
        }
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

fn batch(counts: &[u8], stop: u8) {
    let mut file = File::default();
    for (i, &count) in counts.iter().enumerate() {
        let duplicate = stop == 255 && i + 1 == counts.len();
        let name = if duplicate { "0".into() } else { i.to_string() };
        let attrs = (0..count).map(|j| {
            let at = Span::point(i as u32, j.into());
            Attr {
                name: "color".into(),
                value: Expr::Number(3., at),
                span: at,
                written: true,
            }
        }).collect();
        file.decorations.push(StyleDecl {
            name, attrs, base: None, params: vec![], reduced_motion: vec![],
            span: Span::point(i as u32, 99),
        });
    }
    let mut cx = Lowerer { stop: stop as usize, ..Default::default() };
    EVENTS.with(|log| log.borrow_mut().clear());
    let result = cx.declare_decorations(&file);
    let events = EVENTS.with(|log| log.take());
    match result {
        Ok(()) => assert_eq!(stop, 0),
        Err(error) => {
            let last = &events[events.len() - 3..];
            if stop == 255 {
                assert_eq!(error.id, "lower-decoration-duplicate");
                assert_eq!(error.span, file.decorations.last().unwrap().span);
                assert_eq!(last[0], 2);
            } else {
                assert_eq!(error.id, "check-refused");
                assert_eq!(error.span, Span::point(last[1].into(), last[2].into()));
                assert_eq!(last[0], 1);
            }
        }
    }
    emit("paint_batch", "", counts, stop.into(), &events);
}

pub fn run() {
    batch(&[], 0);
    for a in 0..4 {
        for b in 0..4 {
            for c in 0..4 {
                for stop in 0..=a + b + c {
                    batch(&[a, b, c], stop);
                }
                batch(&[a, b, c], 255);
            }
        }
    }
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
