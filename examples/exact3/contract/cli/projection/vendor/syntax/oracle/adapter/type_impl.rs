mod type_rows {
    use super::TypeExpr as T;
    include!("type_rows.rs");

    impl std::fmt::Display for T {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            let mut doc = Doc::default();
            let root = doc.ty(self);
            let mut stack = vec![0; doc.rows.len() / 2];
            let mut dst = vec![0; 128];
            loop {
                let n = syntax_ffi::cs_type_expr_fmt(
                    root,
                    &doc.rows,
                    &doc.cells,
                    &doc.ranges,
                    &doc.edges,
                    &doc.bytes,
                    &mut stack,
                    &mut dst,
                )
                .unwrap();
                if n != u32::MAX {
                    return f.write_str(std::str::from_utf8(&dst[..n as usize]).unwrap());
                }
                dst.resize(dst.len() * 2, 0);
            }
        }
    }
}

/// Select the payload event for a control.
pub fn typed_event<'a>(event: &'a str, control: Option<&str>) -> &'a str {
    let mut bytes = vec![0; event.len().max(16)];
    let n = syntax_ffi::cs_typed_event(
        event.as_bytes(),
        control.unwrap_or("").as_bytes(),
        &mut bytes,
    )
    .unwrap();
    let result = &bytes[..n as usize];
    if result == event.as_bytes() {
        return event;
    }
    match result {
        b"beforeinput" => "beforeinput",
        b"framenavigate" => "framenavigate",
        _ => unreachable!(),
    }
}
