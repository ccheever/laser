use crate::{LowerError, err};
use contract_syntax::{Attr, Expr, Span};
pub fn row(data: &mut Vec<u8>, name: &str, kind: u8, value: &[u8]) {
    data.extend(u32::try_from(name.len()).unwrap().to_le_bytes());
    data.extend(u32::try_from(value.len()).unwrap().to_le_bytes());
    data.push(kind);
    data.extend(name.as_bytes());
    data.extend(value);
}
pub fn expr(data: &mut Vec<u8>, name: &str, e: &Expr) {
    match e {
        Expr::Str(s, _) => row(data, name, 1, s.as_bytes()),
        Expr::Bool(b, _) => row(data, name, 3 + *b as u8, &[]),
        _ => match crate::values::numeric_literal(e) {
            Some(n) => row(data, name, 2, &n.to_le_bytes()),
            None => row(data, name, 0, &[]),
        },
    }
}
pub fn pack(attrs: &[Attr]) -> Vec<u8> {
    let mut data = vec![];
    for a in attrs {
        expr(&mut data, &a.name, &a.value);
    }
    data
}
pub fn args(values: &[Expr]) -> Vec<u8> {
    let mut data = vec![];
    for e in values {
        expr(&mut data, "", e);
    }
    data
}
pub fn view_bytes(view: &[contract_syntax::Node]) -> Vec<u8> {
    use contract_syntax::Node;
    // Export source postorder, the reverse of the original stack's visits.
    let mut stack: Vec<_> = view.iter().rev().map(|n| (n, false)).collect();
    let mut data = vec![];
    while let Some((node, visited)) = stack.pop() {
        if !visited {
            stack.push((node, true));
            let lists: Vec<_> = node.child_lists().into_iter().collect();
            for list in lists.into_iter().rev() {
                stack.extend(list.iter().rev().map(|n| (n, false)));
            }
            continue;
        }
        let (tag, kind, attrs): (&str, u8, &[Attr]) = match node {
            Node::Element { tag, attrs, .. } => (tag, 4, attrs),
            Node::Children { .. } | Node::Use { .. } => ("", 3, &[]),
            _ => ("", 0, &[]),
        };
        row(&mut data, tag, kind, &[]);
        data.extend(u32::try_from(attrs.len()).unwrap().to_le_bytes());
        data.extend(pack(attrs));
    }
    data
}
pub fn result(r: u64, dst: &[u8], span: impl FnOnce(usize) -> Span) -> Result<(), LowerError> {
    if r == 0 {
        return Ok(());
    }
    assert_ne!(r, u64::MAX, "invalid syntax projection");
    assert_ne!(r, u64::MAX - 1, "short diagnostic buffer");
    let bytes = &dst[..usize::try_from(r & u64::from(u32::MAX)).unwrap()];
    let end = bytes.iter().position(|&b| b == 0).unwrap();
    let id = IDS
        .iter()
        .find(|id| id.as_bytes() == &bytes[..end])
        .unwrap();
    err(
        id,
        std::str::from_utf8(&bytes[end + 1..]).unwrap(),
        span((r >> 32) as usize),
    )
}

pub fn trace<T>(name: &str, value: T) -> T {
    if let Some(dir) = std::env::var_os("CL_LOCALES_TRACE") {
        let path = std::path::Path::new(&dir).join(name);
        if !path.exists() {
            std::fs::write(path, []).unwrap();
        }
    }
    value
}

// The pinned pool contains only records smaller than 4096 bytes.
// Check the batch's byte count before allocation, including on 64-bit hosts.
pub fn format_capacity(count: usize) -> Option<usize> {
    let len = count.checked_mul(4096)?;
    u32::try_from(len).ok().map(|n| n as usize)
}
