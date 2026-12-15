use super::{Description, Node};
#[derive(Default)]
pub struct Projection {
    pub lists: Vec<u64>,
    pub columns: Vec<u64>,
    pub tools: Vec<u64>,
    pub nodes: Vec<u64>,
    pub members: Vec<u64>,
    pub names: Vec<u64>,
    pub assets: Vec<u64>,
    pub text: Vec<u8>,
}
fn span(start: usize, len: usize) -> u64 {
    u32::try_from(start).unwrap() as u64 | (u64::from(u32::try_from(len).unwrap()) << 32)
}
fn optional(value: Option<u32>) -> u64 {
    value.map_or(u64::MAX, u64::from)
}
fn string(t: &mut Vec<u8>, s: impl AsRef<[u8]>) -> u64 {
    let at = span(t.len(), s.as_ref().len());
    t.extend_from_slice(s.as_ref());
    at
}
fn strings(t: &mut Vec<u8>, pool: &mut Vec<u64>, values: &[String]) -> u64 {
    let at = span(pool.len(), values.len());
    pool.extend(values.iter().map(|s| string(t, s)));
    at
}
impl Projection {
    pub fn from_description(d: &Description) -> Self {
        let mut p = Self::default();
        let t = &mut p.text;
        for l in &d.lists {
            p.lists.extend([l.id, string(t, &l.path)]);
        }
        for c in &d.columns {
            p.columns.extend([
                c.id,
                c.list as u64,
                string(t, &c.name),
                string(t, &c.short),
                c.sort as u64,
                optional(c.node),
            ]);
        }
        for f in &d.tools {
            p.tools
                .extend([f.role as u64, f.node as u64, string(t, &f.path)]);
        }
        p.project_nodes(d.nodes.iter());
        let t = &mut p.text;
        for a in &d.assets {
            p.assets.extend([
                string(t, &a.name),
                a.kind as u64,
                a.code as u64,
                string(t, &a.path),
                strings(t, &mut p.names, &a.facts),
                string(t, &a.file),
                a.line as u64,
            ]);
        }
        p
    }
    pub fn project_nodes<'a>(&mut self, nodes: impl Iterator<Item = &'a Node>) {
        let p = self;
        let t = &mut p.text;
        for n in nodes {
            let mut r = [0; 9];
            match n {
                Node::Leaf(k) => r[1] = *k as u64,
                Node::Str(cap) => r[..2].copy_from_slice(&[1, optional(*cap)]),
                Node::Seq { item, cap } => {
                    r[..3].copy_from_slice(&[2, *item as u64, optional(*cap)])
                }
                Node::Array { item, n } => r[..3].copy_from_slice(&[3, *item as u64, *n as u64]),
                Node::Option(item) => r[..2].copy_from_slice(&[4, *item as u64]),
                Node::Record(id, names, _, members) | Node::Enum(id, names, members) => {
                    if let Node::Record(_, _, form, _) = n {
                        r[0] = 5;
                        r[3] = *form as u64;
                    } else {
                        r[0] = 6;
                    }
                    r[1] = *id;
                    r[2] = strings(t, &mut p.names, names);
                    r[4] = span(p.members.len() / 6, members.len());
                    for m in members {
                        p.members.extend([
                            m.tag as u64,
                            string(t, &m.name),
                            m.node as u64,
                            m.defaulted as u64,
                            string(t, &m.default),
                            string(t, &m.unit),
                        ]);
                    }
                }
                Node::Hint {
                    node,
                    extent,
                    step,
                    group,
                    kind,
                } => {
                    r[0] = 7;
                    r[1] = *node as u64;
                    if let Some([a, b]) = extent {
                        r[2] = 1;
                        r[3] = a.to_bits();
                        r[4] = b.to_bits();
                    }
                    if let Some(x) = step {
                        r[5] = 1;
                        r[6] = x.to_bits();
                    }
                    r[7] = string(t, group);
                    r[8] = string(t, kind);
                }
            }
            p.nodes.extend(r);
        }
    }
}
