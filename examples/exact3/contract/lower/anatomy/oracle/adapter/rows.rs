pub(crate) fn rows_of(a: &Attr) -> Vec<StyleId> {
    let mut text = Vec::new();
    let mut nodes = Vec::new();
    let mut pending = vec![&a.value];
    while let Some(expr) = pending.pop() {
        let start = u32::try_from(text.len()).unwrap();
        let kind = match expr {
            Expr::None(_) => 0,
            Expr::Str(word, _) => {
                text.extend_from_slice(word.as_bytes());
                1
            }
            Expr::Ident(..) => 2,
            Expr::Call(..) => 3,
            Expr::Ternary(_, yes, no, _)
            | Expr::Match {
                some: yes,
                none: no,
                ..
            } => {
                pending.extend([no.as_ref(), yes.as_ref()]);
                4
            }
            Expr::Let { body, .. } => {
                pending.push(body);
                5
            }
            _ => 6,
        };
        nodes.extend([kind, start, u32::try_from(text.len()).unwrap()]);
    }
    let mut bytes = [0; 256];
    let count = cl_ffi::cl_anatomy_rows_of(a.name.as_bytes(), &text, &nodes, &mut bytes).unwrap();
    if let Some(path) = std::env::var_os("ANATOMY_TRACE") {
        use std::io::Write;
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
            .unwrap()
            .write_all(b"R")
            .unwrap();
    }
    bytes[..count as usize]
        .iter()
        .map(|&i| StyleId::ALL[i as usize])
        .collect()
}
