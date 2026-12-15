use contract_syntax::{Expr, Span};

pub(crate) fn string(e: &Expr) -> (u32, &[u8]) {
    match e {
        Expr::Str(s, _) => (1, s.as_bytes()),
        Expr::None(_) => (0, &[]),
        _ => (6, &[]),
    }
}

pub(crate) fn error(bytes: &[u8], span: Span) -> Result<(), crate::LowerError> {
    if bytes.is_empty() { return Ok(()); }
    let (id, message) = std::str::from_utf8(bytes).unwrap().split_once('\0').unwrap();
    let id = match id {
        "lower-attr-value" => "lower-attr-value",
        "lower-attr-tag" => "lower-attr-tag",
        "lower-css-position-area" => "lower-css-position-area",
        "lower-paragraph-dirs-field" => "lower-paragraph-dirs-field",
        _ => panic!("unknown K diagnostic {id}"),
    };
    crate::err(id, message, span)
}

pub(crate) fn trace(name: &str) {
    use std::io::Write;
    if let Ok(path) = std::env::var("CL_VALUES_TRACE") {
        let mut f = std::fs::OpenOptions::new().append(true).create(true).open(path).unwrap();
        f.write_all(format!("{name}\n").as_bytes()).unwrap();
    }
}
