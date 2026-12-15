use crate::cx::LowerCx;
use contract_syntax::Node;

// Reserve room for the counted string before publishing either word.
// Sizes at the ABI are u32, including the header and earlier entries.
pub(crate) fn entry_size(at: usize, n: usize) -> Option<(u32, u32)> {
    let at = u32::try_from(at).ok()?;
    let n = u32::try_from(n).ok()?;
    at.checked_add(4)?.checked_add(n)?;
    Some((at, n))
}

pub fn add(pool: &mut Vec<u8>, bytes: &[u8]) -> u32 {
    let (at, n) = entry_size(pool.len(), bytes.len()).expect("transform byte pool exceeds u32");
    pool.extend(n.to_le_bytes());
    pool.extend(bytes);
    at
}

pub fn text(data: &[u8], id: u32) -> &str {
    let b = &data[id as usize..];
    let len = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
    std::str::from_utf8(&b[4..4 + len]).unwrap()
}

fn keys<'a>(pool: &mut Vec<u8>, names: impl Iterator<Item = &'a String>) -> u32 {
    let mut list = vec![];
    for s in names {
        add(&mut list, s.as_bytes());
    }
    add(pool, &list)
}

pub fn views(cx: &LowerCx) -> (Vec<u8>, Vec<u32>) {
    let mut pool = vec![];
    let mut rows = vec![];
    for (i, (tag, v)) in cx.declared_views.iter().enumerate() {
        let i = u32::try_from(i).unwrap();
        rows.extend([
            add(&mut pool, tag.as_bytes()),
            add(&mut pool, v.extension.as_bytes()),
            keys(&mut pool, v.props.keys()),
            i,
            i,
            keys(&mut pool, v.events.keys()),
        ]);
    }
    (pool, rows)
}

pub fn tags<'a>(data: &mut Vec<u8>, nodes: impl Iterator<Item = &'a Node>) -> Vec<u32> {
    nodes
        .map(|node| match node {
            Node::Element { tag, .. } => add(data, tag.as_bytes()),
            _ => add(data, b""),
        })
        .collect()
}

pub fn command(
    data: &mut Vec<u8>,
    view: &[Node],
    args: &[contract_syntax::Expr],
) -> (bool, Vec<u32>, Vec<u32>, Vec<u32>) {
    use contract_syntax::Expr;
    let mut fields = vec![];
    let call = if let [Expr::Call(_, args, _)] = args {
        for arg in args {
            if let Expr::NamedArg(key, value, _) = arg {
                fields.extend([
                    add(data, key.as_bytes()),
                    match &**value {
                        Expr::Str(s, _) => add(data, s.as_bytes()),
                        _ => u32::MAX,
                    },
                ]);
            }
        }
        true
    } else {
        false
    };
    let mut nodes = vec![];
    let mut attrs = vec![];
    let mut stack = vec![(view, u32::MAX)];
    while let Some((list, parent)) = stack.pop() {
        for n in list {
            let at = u32::try_from(nodes.len() / 3).unwrap();
            let start = u32::try_from(attrs.len()).unwrap();
            let id = match n {
                Node::Element {
                    tag, attrs: rows, ..
                } => {
                    for a in rows {
                        attrs.extend([
                            add(data, a.name.as_bytes()),
                            match &a.value {
                                Expr::Str(s, _) => add(data, s.as_bytes()),
                                _ => u32::MAX,
                            },
                        ]);
                    }
                    add(data, tag.as_bytes())
                }
                Node::Each { .. } => u32::MAX - 1,
                _ => u32::MAX,
            };
            nodes.extend([id, parent, start]);
            stack.extend(n.child_lists().map(|list| (list, at)));
        }
    }
    (call, fields, nodes, attrs)
}
