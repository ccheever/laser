use crate::{LowerError, lint};
use contract_syntax::{Attr, Expr, Span};
use std::hint::black_box;

fn k(tag: &str, a: &Attr) -> LowerError {
    let mut d = u32::try_from(tag.len()).unwrap().to_le_bytes().to_vec();
    d.extend(tag.as_bytes());
    d.extend(a.name.as_bytes());
    let mut buf = vec![0; 256];
    let n = cd_ffi::cl_diagnostics(1, &d, &mut buf).unwrap() as usize;
    let (id, body) = buf[..n].split_at(b"lower-unknown-attr\0".len());
    assert_eq!(id, b"lower-unknown-attr\0");
    LowerError {
        id: "lower-unknown-attr",
        message: String::from_utf8(body.to_vec()).unwrap(),
        span: a.span,
    }
}
#[test]
fn paired_diagnostics() {
    let span = Span::at(6, 17, 25, 0);
    let attrs = ["click", "on-click", "tap", "onTap", "on-tap"].map(|s| Attr {
        name: s.into(),
        value: Expr::Ident("go".into(), span),
        span,
        written: true,
    });
    for a in &attrs {
        assert_eq!(k("button", a), lint::unknown_attr("button", a));
    }
    let arm: fn(&str, &Attr) -> LowerError = match std::env::var("CD_ARM").unwrap().as_str() {
        "rust" => lint::unknown_attr,
        "k" => k,
        _ => unreachable!(),
    };
    let start = std::time::Instant::now();
    for _ in 0..10000 {
        for a in &attrs {
            black_box(arm(black_box("button"), black_box(a)));
        }
    }
    println!("elapsed_ns={}", start.elapsed().as_nanos());
}
