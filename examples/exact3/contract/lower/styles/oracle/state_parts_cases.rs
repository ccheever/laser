use super::*;
use std::cell::RefCell;

// Give every selected expression a unique numeric handle. These two
// services record order and allow deterministic failure at a request.
thread_local! {
    static TRACE: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static STOP: RefCell<usize> = const { RefCell::new(0) };
    static SPLIT: RefCell<bool> = const { RefCell::new(false) };
}
fn handle(e: &Expr) -> u8 {
    if let Expr::Number(n, _) = e {
        *n as u8
    } else {
        unreachable!()
    }
}
fn request(e: &Expr, step: u8) -> Result<(), LowerError> {
    let calls = TRACE.with(|trace| {
        let mut bytes = trace.borrow_mut();
        bytes.extend([handle(e) / 16, step]);
        bytes.len() / 2
    });
    if STOP.with(|at| *at.borrow() == calls) {
        return err("fixture-stop", "stopped", e.span());
    }
    Ok(())
}
mod shorthands {
    use super::*;
    pub(super) use crate::rows;
    pub(super) fn sides(name: &str, e: &Expr) -> Result<Option<Vec<Expr>>, LowerError> {
        assert_eq!(name, "border-color");
        request(e, 1)?;
        Ok(SPLIT.with(|split| {
            split.borrow().then(|| {
                (1..=4)
                    .map(|i| Expr::Number((handle(e) + i) as f64, e.span()))
                    .collect()
            })
        }))
    }
    pub(super) fn component(e: &Expr, _: &str, i: usize) -> Result<Expr, LowerError> {
        request(e, 2 + i as u8)?;
        Ok(Expr::Number((handle(e) + i as u8 + 1) as f64, e.span()))
    }
}

include!("state_parts_body.rs");

fn sample(key: &str, names: &[&str], split: bool, stop: u8, base: bool) {
    STOP.with(|s| *s.borrow_mut() = stop as usize);
    SPLIT.with(|s| *s.borrow_mut() = split);
    let mut input = vec![base.into(), split.into(), stop];
    let mut attrs = vec![];
    for (i, &name) in names.iter().enumerate() {
        let span = Span::point(22, i as u32 + 1);
        input.extend((name.len() as u32).to_le_bytes());
        input.extend(name.as_bytes());
        attrs.push(Attr {
            name: name.into(),
            span,
            value: Expr::Number((i * 16) as f64, span),
            written: true,
        });
    }
    let mut result = vec![];
    let status = if base {
        match base_of(&attrs, key) {
            Ok(Some((e, i))) => {
                result.extend([i as u8, handle(&e)]);
                1
            }
            Ok(None) => 0,
            Err(e) => {
                assert_eq!(e.id, "fixture-stop");
                2
            }
        }
    } else {
        match longhands(&attrs[0]) {
            Ok(entries) => {
                for (name, value) in entries {
                    result.push(handle(&value));
                    result.push(name.len() as u8);
                    result.extend(name.as_bytes());
                }
                1
            }
            Err(e) => {
                assert_eq!(e.id, "fixture-stop");
                2
            }
        }
    };
    let trace = TRACE.with(|t| t.take());
    let mut answer = vec![trace.len() as u8];
    answer.extend(trace);
    answer.extend(result);
    emit("state_parts", key, &input, status, &answer);
}

pub fn run() {
    for name in [
        "outline",
        "border-color",
        "border",
        "border-left-color",
        "opacity",
        "",
        "σ",
        "Outline",
        "x\0y",
    ] {
        for split in [true, false] {
            for stop in 0..=4 {
                sample(name, &[name], split, stop, false);
            }
        }
    }
    for key in [
        "border-top-color",
        "border-bottom-color",
        "border-left-color",
        "border-right-color",
        "border-color",
        "opacity",
        "border",
        "outline",
        "σ",
        "",
    ] {
        for names in [
            &["border", "border-color", key][..],
            &[
                key,
                "x",
                "border-right",
                "border-bottom",
                "border-top",
                "border-left",
            ],
            &["border-color", "border-right", "border", "border-color"],
            &["border", "border-inline", "outline", "border-top-color"],
            &["border-color"],
            &["border-left", "border-right", "border-bottom", "border-top"],
            &["opacity", "opacity", "opacity"],
            &[],
        ] {
            for split in [true, false] {
                for stop in 0..=4 {
                    sample(key, names, split, stop, true);
                }
            }
        }
    }
}
