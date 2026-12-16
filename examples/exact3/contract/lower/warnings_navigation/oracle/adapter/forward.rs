use super::{project::Tree, *};
use std::io::Write;
fn call(op: u32, a: &Tree) -> (Vec<u8>, Vec<u32>) {
    #[cfg(test)]
    if let Ok(disabled) = std::env::var("WN_BYPASS") {
        if disabled == op.to_string() {
            return (Vec::new(), Vec::new());
        }
    }
    let mut size = 2048;
    loop {
        let mut bytes = vec![0; size];
        let mut rows = vec![0; size / 4];
        let n = wn_ffi::cl_warnings_navigation(&a.w, &a.t, op, &mut bytes, &mut rows).unwrap();
        if n == u32::MAX {
            size = size.checked_mul(2).filter(|&n| u32::try_from(n).is_ok())
                .expect("navigation output exceeds u32");
            continue;
        }
        assert_ne!(n, u32::MAX - 1, "invalid warning input");
        assert!(n as usize <= rows.len() / 9);
        rows.truncate(n as usize * 9);
        if let Ok(file) = std::env::var("WN_TRACE") {
            std::fs::OpenOptions::new()
                .append(true)
                .create(true)
                .open(file)
                .unwrap()
                .write_all(&[u8::try_from(op).unwrap()])
                .unwrap();
        }
        return (bytes, rows);
    }
}
fn emit(op: u32, a: Tree, out: &mut Vec<LowerError>) {
    let (bytes, rows) = call(op, &a);
    for r in rows.chunks_exact(9) {
        let id = &bytes[r[0] as usize..r[1] as usize];
        let message = String::from_utf8(bytes[r[2] as usize..r[3] as usize].to_vec()).unwrap();
        let span = a.spans[r[8] as usize];
        assert_eq!([span.source_id, span.line, span.col, span.end_col], r[4..8]);
        out.push(LowerError {
            id: *IDS.iter().find(|s| s.as_bytes() == id).unwrap(),
            message,
            span,
        });
    }
}
pub(super) fn tab(op: u32, n: &Node, out: &mut Vec<LowerError>) {
    let mut a = Tree::new();
    a.node(n);
    emit(op, a, out);
}
pub(super) fn view(op: u32, n: &[Node], out: &mut Vec<LowerError>) {
    let mut a = Tree::new();
    a.list(n);
    emit(op, a, out);
}
pub(super) fn checked(op: u32, c: &Checked<'_>, out: &mut Vec<LowerError>) {
    let mut a = Tree::new();
    a.checked(c, op);
    emit(op, a, out);
}
pub(super) fn launch(op: u32, c: &Component, f: &[FnDecl], out: &mut Vec<LowerError>) {
    let mut a = Tree::new();
    a.app(c, f);
    emit(op, a, out);
}
pub(super) fn idents(e: &Expr, out: &mut Vec<String>) {
    let mut a = Tree::new();
    a.expr(e);
    let (bytes, rows) = call(11, &a);
    for r in rows.chunks_exact(9) {
        out.push(String::from_utf8(bytes[r[2] as usize..r[3] as usize].to_vec()).unwrap());
    }
}
