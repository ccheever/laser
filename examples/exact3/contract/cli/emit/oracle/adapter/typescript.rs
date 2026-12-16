use exact_plan::Plan;

/// Generate the data module declarations.
pub fn typescript(p: &Plan) -> Result<String, String> {
    crate::rust::emit(p, 17, &[], None)
}
/// Apply the exported tokens and Rust delegation list.
pub fn typescript_exporting(
    p: &Plan,
    exports: Option<&[String]>,
    rust_sources: &[String],
) -> Result<String, String> {
    crate::rust::emit(p, 20, rust_sources, exports)
}
/// Read the design's optional export list.
pub fn design_exports(contract: &std::path::Path) -> Option<Vec<String>> {
    design(Some(contract), None, None)
}
pub(crate) fn design_exports_from(text: &str) -> Option<Vec<String>> {
    design(None, Some(text), None)
}
pub(crate) fn design(
    contract: Option<&std::path::Path>,
    input: Option<&str>,
    overlay: Option<&str>,
) -> Option<Vec<String>> {
    let mut calls = crate::rust::Calls::new(if input.is_some() { 2 } else { 1 });
    let mut path = None;
    let mut bytes = None;
    let mut lines = None;
    let mut answer = None;
    loop {
        let req = calls.next();
        let ok = match req[3] {
            26 => {
                path = crate::design_path(contract.unwrap());
                path.is_some()
            }
            27 => {
                let entries: &[u32] = if overlay.is_some() { &[0, 0, 0] } else { &[] };
                let id = cli_k::cli_emit_overlay(27, 0, 0, entries).unwrap();
                bytes = if id == i64::from(u32::MAX) {
                    std::fs::read(path.take().unwrap()).ok()
                } else {
                    Some(
                        [overlay.unwrap()][usize::try_from(id).unwrap()]
                            .as_bytes()
                            .to_vec(),
                    )
                };
                bytes.is_some()
            }
            28 => {
                let s = input.map(str::as_bytes).or(bytes.as_deref()).unwrap();
                if cli_k::cli_emit_utf8(s).unwrap() {
                    lines = exact_forma::parse(std::str::from_utf8(s).unwrap())
                        .ok()
                        .and_then(|d| d.exports);
                }
                lines.is_some()
            }
            29 => {
                let source = lines.take().unwrap();
                let mut pool = Vec::new();
                let mut ends = vec![0u32];
                for line in source {
                    pool.extend_from_slice(line.value.as_bytes());
                    ends.push(pool.len().try_into().unwrap());
                }
                let mut ids = vec![0; ends.len() - 1];
                let n = cli_k::cli_emit_exports(&pool, &ends, &mut ids).unwrap();
                assert_eq!(usize::try_from(n).unwrap(), ids.len());
                answer = Some(
                    ids.into_iter()
                        .map(|id| {
                            let i = id as usize;
                            String::from_utf8(pool[ends[i] as usize..ends[i + 1] as usize].to_vec())
                                .unwrap()
                        })
                        .collect(),
                );
                true
            }
            0 => return answer,
            10 => return None,
            _ => unreachable!(),
        };
        calls.complete(req, ok, 0);
    }
}
pub(crate) fn parameter(name: &str) -> Option<String> {
    cli_k::cli_emit_parameter(name.as_bytes())
        .unwrap()
        .then(|| name.into())
}
/// A type as [`inline`] reads it: a plan's row, or a checked type before
/// there is a plan (`symbols`).
pub(crate) enum Node<'a, Id> {
    Number,
    Bool,
    /// The strings it is one of; any string when there are none.
    String(Vec<&'a str>),
    Unit,
    Option(Id),
    List(Id),
    /// A shape's name, empty for a record that has none, and its fields.
    Record(&'a str, Vec<(&'a str, Id)>),
}

/// Where [`inline`] reads types.
pub(crate) trait Table {
    type Id: Clone;
    /// `None` for a type TypeScript cannot be told.
    fn node<'a>(&'a self, ty: &'a Self::Id) -> Option<Node<'a, Self::Id>>;
}

// The caller retains all IDs. Only materialize the node K requests.
// A borrowed name is copied to the synchronous UTF-8 projection.
pub(crate) struct Noted<Id> {
    pub(crate) order: Vec<Id>,
    names: Vec<String>,
}
impl<Id> Default for Noted<Id> {
    fn default() -> Self {
        Self {
            order: Vec::new(),
            names: Vec::new(),
        }
    }
}
pub(crate) fn inline<T: Table>(types: &T, ty: &T::Id, shapes: &mut Noted<T::Id>) -> Option<String> {
    write_node(types, ty, shapes, false)
}
pub(crate) fn record<T: Table>(types: &T, ty: &T::Id, shapes: &mut Noted<T::Id>) -> Option<String> {
    write_node(types, ty, shapes, true)
}
fn string(t: &mut Vec<u32>, bytes: &mut Vec<u8>, s: &str) -> u32 {
    let id = (t.len() / 2).try_into().unwrap();
    t.extend([
        u32::try_from(bytes.len()).unwrap(),
        u32::try_from(s.len()).unwrap(),
    ]);
    bytes.extend(s.as_bytes());
    id
}
fn write_node<T: Table>(
    types: &T,
    ty: &T::Id,
    shapes: &mut Noted<T::Id>,
    body: bool,
) -> Option<String> {
    let mut table: [Vec<u32>; 12] = Default::default();
    let mut bytes = Vec::new();
    string(&mut table[0], &mut bytes, "");
    for name in &shapes.names {
        let i = string(&mut table[0], &mut bytes, name);
        table[10].push(i);
    }
    let mut ids = vec![ty.clone()];
    let mut dst = vec![0u8; 128];
    loop {
        while table[1].len() / 5 < ids.len() {
            table[1].extend([7, u32::MAX, 0, 0, 0])
        }
        let p = crate::rust::view::pack(&table, &bytes, false);
        let mut found = vec![0; ids.len() + 1];
        let n = cli_k::cli_emit_editor(&p, body, &mut found, &mut dst).unwrap();
        match n {
            -1 => {
                dst.resize(dst.len().checked_mul(2).unwrap(), 0);
                continue;
            }
            -3..=-2 => panic!("invalid node projection {n}"),
            -4 | 0.. => {
                for &item in &found[1..1 + found[0] as usize] {
                    let i = item as usize;
                    let key = table[1][i * 5 + 4] as usize * 2;
                    let start = table[0][key] as usize;
                    let len = table[0][key + 1] as usize;
                    shapes
                        .names
                        .push(String::from_utf8(bytes[start..start + len].to_vec()).unwrap());
                    shapes.order.push(ids[i].clone());
                }
                if n == -4 {
                    return None;
                }
                dst.truncate(n as usize);
                return Some(String::from_utf8(dst).unwrap());
            }
            _ => (),
        }
        let i = (-5 - n) as usize;
        assert_eq!(table[1][5 * i], 7);
        let mut elem = u32::MAX;
        let mut name = 0;
        let start = table[2].len() / 2;
        let node = types.node(&ids[i]);
        let mut children = Vec::new();
        let kind = match node {
            Some(Node::Number) => 0,
            Some(Node::Bool) => 1,
            Some(Node::String(values)) => {
                for v in values {
                    let word = string(&mut table[0], &mut bytes, v);
                    table[2].extend([word, 0]);
                }
                2
            }
            Some(Node::Unit) => 3,
            Some(Node::Option(x)) => {
                elem = ids.len().try_into().unwrap();
                children.push(x);
                4
            }
            Some(Node::List(x)) => {
                elem = ids.len().try_into().unwrap();
                children.push(x);
                5
            }
            Some(Node::Record(label, fields)) => {
                name = string(&mut table[0], &mut bytes, label);
                for (key, x) in fields {
                    let word = string(&mut table[0], &mut bytes, key);
                    table[2].extend([word, (ids.len() + children.len()).try_into().unwrap()]);
                    children.push(x);
                }
                6
            }
            None => 8,
        };
        let len = table[2].len() / 2 - start;
        table[1][5 * i..5 * i + 5].copy_from_slice(&[
            kind,
            elem,
            start.try_into().unwrap(),
            len.try_into().unwrap(),
            name,
        ]);
        ids.extend(children);
    }
}
