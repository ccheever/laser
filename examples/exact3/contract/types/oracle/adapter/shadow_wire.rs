use crate::Shapes;
use contract_syntax::{File, Span};
pub(crate) type Row<'a> = (&'a str, &'a str, &'static str, Span);
pub(crate) fn entries<'a>(shapes: &'a Shapes, file: Option<&'a File>) -> Vec<Row<'a>> {
    let mut rows: Vec<Row> = shapes
        .shadows
        .iter()
        .map(|((c, n), (kind, s))| (c.as_str(), n.as_str(), *kind, *s))
        .collect();
    if let Some(f) = file {
        for c in &f.components {
            for a in &c.actions {
                rows.push((&c.name, &a.name, "action", a.span));
            }
        }
        for f in &f.fns {
            rows.push(("", &f.name, "`fn`", f.span));
        }
    }
    rows
}
pub(crate) fn pack(rows: &[Row]) -> (Vec<u8>, Vec<u32>) {
    let mut data = Vec::new();
    let mut words = Vec::new();
    for &(c, n, k, s) in rows {
        for text in [c, n, k] {
            words.push(u32::try_from(data.len()).unwrap());
            words.push(u32::try_from(text.len()).unwrap());
            data.extend_from_slice(text.as_bytes());
        }
        words.push(s.line);
    }
    (data, words)
}
