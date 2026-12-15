// Projection of Rust-owned descriptions at the adapter boundary.
use super::{Description, Form, Node};
#[derive(Default)]
pub struct Packed {
    pub nodes: Vec<u64>,
    pub members: Vec<u64>,
    pub defaults: Vec<u64>,
    pub data: Vec<u8>,
    pub spans: Vec<u64>,
    pub names: Vec<u8>,
}
impl Packed {
    pub fn from_description(d: &Description) -> Self {
        let mut p = Self::default();
        for n in &d.nodes {
            let mut row = [0u64; 6];
            match n {
                Node::Leaf(k) => row[1] = *k as u64,
                Node::Str(_) => row[0] = 1,
                Node::Seq { item, .. } => {
                    row[0] = 2;
                    row[1] = *item as u64;
                }
                Node::Array { item, n } => {
                    row[0] = 3;
                    row[1] = *item as u64;
                    row[2] = *n as u64;
                }
                Node::Option(item) => {
                    row[0] = 4;
                    row[1] = *item as u64;
                }
                Node::Record(_, _, _, fields) | Node::Enum(_, _, fields) => {
                    row[0] = if matches!(n, Node::Enum(..)) { 6 } else { 5 };
                    row[1] = (p.members.len() / 2) as u64;
                    row[2] = fields.len() as u64;
                    row[3] = matches!(n, Node::Record(_, _, Form::Positional, _)) as u64;
                    for f in fields {
                        p.spans.push(
                            u64::from(u32::try_from(p.names.len()).unwrap())
                                | (u64::from(u32::try_from(f.name.len()).unwrap()) << 32),
                        );
                        p.names.extend(f.name.as_bytes());
                        p.members.extend([f.tag as u64, f.node as u64]);
                        let at = if f.defaulted {
                            p.data.len() as u64
                        } else {
                            u32::MAX as u64
                        };
                        p.defaults.extend([at, f.default.len() as u64]);
                        p.data.extend(&f.default);
                    }
                }
                Node::Hint { node, extent, .. } => {
                    row[0] = 7;
                    row[1] = *node as u64;
                    if let Some([lo, hi]) = extent {
                        row[3] = 1;
                        row[4] = lo.to_bits();
                        row[5] = hi.to_bits();
                    }
                }
            }
            p.nodes.extend(row);
        }
        p
    }
}
