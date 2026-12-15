use super::projection::{Tree, IDS};
use super::{Attr, Checked, LowerError, Node, StyleDecl, StyleId, TextStyles};

fn next_capacity(current: usize) -> Option<usize> {
    // The top two return values are retry and malformed input.
    let max = (u32::MAX - 2) as usize;
    (current < max).then(|| current.saturating_mul(2).min(max))
}
fn call(op: u32, d: &[u8]) -> Vec<u8> {
    if std::env::var("WL_BYPASS")
        .ok()
        .and_then(|v| v.parse::<u32>().ok())
        == Some(op)
    {
        return vec![];
    }
    let mut result = vec![0; 256];
    loop {
        let n = wl_ffi::cl_warnings_layout(d, op, &mut result).unwrap();
        if n == u32::MAX {
            result.resize(
                next_capacity(result.len()).expect("layout reply exceeds ABI"),
                0,
            );
            continue;
        }
        assert!(n as usize <= result.len(), "projection refused for {op}");
        result.truncate(n as usize);
        if let Ok(path) = std::env::var("WL_TRACE") {
            use std::io::Write;
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(&[u8::try_from(op).unwrap()])
                .unwrap();
        }
        return result;
    }
}
fn word(buf: &[u8]) -> usize {
    u32::from_le_bytes(buf[..4].try_into().unwrap()) as usize
}
fn emit(op: u32, mut t: Tree, out: &mut Vec<LowerError>) {
    let spans = std::mem::take(&mut t.spans);
    let bytes = call(op, &t.finish());
    let mut left = &bytes[..];
    while !left.is_empty() {
        let (row, rest) = left.split_at(word(left));
        let span = spans[word(&row[24..])];
        out.push(LowerError {
            id: IDS[word(&row[4..])],
            span,
            message: String::from_utf8(row[28..].to_vec()).unwrap(),
        });
        left = rest;
    }
}
pub(super) fn multiplier(attrs: &[Attr], out: &mut Vec<LowerError>) {
    let mut t = Tree::new();
    t.attrs(attrs);
    emit(1, t, out);
}
pub(super) fn view(op: u32, nodes: &[Node], styles: &[StyleDecl], out: &mut Vec<LowerError>) {
    let mut t = Tree::new();
    t.styles(styles);
    t.view(nodes);
    emit(op, t, out);
}
pub(super) fn fixed_beside(route: (&str, &[Attr]), children: &[Node], out: &mut Vec<LowerError>) {
    let mut t = Tree::new();
    t.route(route, children, out);
    emit(5, t, out);
}
pub(super) fn unnamed(c: &Checked<'_>, out: &mut Vec<LowerError>) {
    emit(6, Tree::checked(c, 6), out)
}
pub(super) fn text_px_width(
    nodes: &[Node],
    styles: &[StyleDecl],
    lowered: &TextStyles,
    out: &mut Vec<LowerError>,
) {
    let mut t = Tree::new();
    t.styles(styles);
    t.nodes(nodes, Some(lowered));
    emit(7, t, out);
}
pub(super) fn row_lookup(c: &Checked<'_>) -> Vec<LowerError> {
    let mut out = vec![];
    emit(8, Tree::checked(c, 8), &mut out);
    out
}
pub(super) fn owners(c: &Checked<'_>, out: &mut Vec<LowerError>) {
    emit(11, Tree::checked(c, 11), out)
}
pub(super) fn check(view: &[Node], styles: &[StyleDecl], out: &mut Vec<LowerError>) {
    fn order(class: &[Attr], attrs: &[Attr]) -> Vec<Attr> {
        let reply = call(16, &Tree::drag_input(class, attrs).finish());
        reply
            .chunks_exact(4)
            .map(|row| {
                let i = word(row);
                if i < attrs.len() {
                    attrs[i].clone()
                } else {
                    class[i - attrs.len()].clone()
                }
            })
            .collect()
    }
    emit(12, Tree::drag(view, styles, order), out);
}
pub(crate) fn horizontal_flex(defaults: &[(StyleId, &str)], attrs: &[Attr]) -> Option<bool> {
    match call(13, &Tree::axis(defaults, attrs).finish())[..] {
        [0] => None,
        [1] => Some(false),
        [2] => Some(true),
        _ => unreachable!(),
    }
}
pub(super) fn rows<'a>(attrs: &'a [Attr], styles: &'a [StyleDecl]) -> Option<Vec<&'a Attr>> {
    let (t, refs) = Tree::refs(&attrs.iter().collect::<Vec<_>>(), styles, "");
    let bytes = call(14, &t.finish());
    (bytes[0] != 0).then(|| {
        bytes[1..]
            .chunks_exact(4)
            .map(|row| refs[word(row)])
            .collect()
    })
}
pub(super) fn last<'a>(rows: &[&'a Attr], name: &str) -> Option<&'a Attr> {
    let (t, _) = Tree::refs(rows, &[], name);
    let bytes = call(15, &t.finish());
    (!bytes.is_empty()).then(|| rows[word(&bytes)])
}

#[cfg(test)]
#[test]
fn layout_abi() {
    let max = (u32::MAX - 2) as usize;
    assert_eq!(next_capacity(max - 1), Some(max));
    assert_eq!(next_capacity(max), None);
    let hex = |text: &str| {
        if text == "-" {
            return vec![];
        }
        (0..text.len())
            .step_by(2)
            .map(|i| u8::from_str_radix(&text[i..i + 2], 16).unwrap())
            .collect::<Vec<_>>()
    };
    let raw = std::fs::read_to_string(std::env::var("WL_INPUT").unwrap()).unwrap();
    for line in raw.lines() {
        let mut fields = line.split('\t');
        let op = fields.next().unwrap().parse().unwrap();
        let data = hex(fields.next().unwrap());
        let expected = hex(fields.next().unwrap());
        let got = call(op, &data);
        if op >= 13 {
            assert_eq!(got, expected);
            continue;
        }
        let mut rest = &got[..];
        let mut out = vec![];
        while !rest.is_empty() {
            let (row, next) = rest.split_at(word(rest));
            out.extend((u32::try_from(row.len()).unwrap() - 4).to_le_bytes());
            out.extend(&row[4..24]);
            out.extend(&row[28..]);
            rest = next;
        }
        assert_eq!(out, expected);
    }
}
