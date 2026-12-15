use crate::{Expr, Node};
use std::io::Write;

pub fn emit(line: String) {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = LOCK.lock().unwrap();
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(std::env::var("CS_CAPTURE").unwrap())
        .unwrap();
    writeln!(file, "{line}").unwrap();
}

pub fn hex(s: &str) -> String {
    use std::fmt::Write;
    let mut buf = String::new();
    for b in s.bytes() {
        write!(buf, "{b:02x}").unwrap();
    }
    buf
}

pub fn args(name: &str, a: &[Expr]) {
    let recv = if let Some(Expr::Ident(n, _)) = a.first() {
        hex(n)
    } else {
        "-".to_owned()
    };
    emit(format!("form\t{}\t{}\t{recv}", hex(name), a.len()));
}

pub fn words(a: &[u32]) -> String {
    a.iter()
        .map(|n| n.to_string())
        .collect::<Vec<_>>()
        .join(",")
}

pub fn view(view: &mut [Node]) -> Vec<crate::anatomy::Mark> {
    let v = crate::projection::project(view);
    let mut copy = view.to_vec();
    let marks = crate::anatomy::stock_marks(&mut copy);
    let mut result = vec![];
    for m in &marks {
        let a = v
            .original
            .iter()
            .position(|a| a.span == m.span && a.name == "part")
            .unwrap();
        let node = v.spans.iter().position(|s| *s == m.node).unwrap();
        result.extend([
            v.attrs[3 * a + 2],
            u32::try_from(a).unwrap(),
            u32::try_from(node).unwrap(),
            u32::from(m.own),
        ]);
    }
    emit(format!(
        "view\t{}\t{}\t{}\t{}\t{}",
        view.len(),
        words(&v.nodes),
        words(&v.attrs),
        hex(std::str::from_utf8(&v.text).unwrap()),
        words(&result)
    ));
    crate::anatomy::stock_marks(view)
}
