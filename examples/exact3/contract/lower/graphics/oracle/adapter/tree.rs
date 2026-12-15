use crate::keyframes::Limit;
use contract_syntax::{Expr, Node};
use std::collections::BTreeSet;

#[derive(Default)]
struct Tree<'a> {
    refs: Vec<&'a Node>,
    text: String,
    rows: Vec<u32>,
}
impl<'a> Tree<'a> {
    fn add(&mut self, node: &'a Node) {
        self.refs.push(node);
        let p = self.rows.len();
        self.rows.extend([0; 6]);
        match node {
            Node::Element { tag, children, .. } => {
                self.rows[p] = 1;
                self.rows[p + 3] =
                    u32::try_from(self.text.len()).expect("graphics offset exceeds u32");
                self.rows[p + 4] = u32::try_from(tag.len()).expect("graphics offset exceeds u32");
                self.text.push_str(tag);
                for n in children {
                    self.add(n)
                }
            }
            Node::When {
                tag,
                then,
                otherwise,
                ..
            } => {
                self.rows[p] = 2;
                self.rows[p + 5] = *tag;
                for n in then {
                    self.add(n)
                }
                self.rows[p + 2] =
                    u32::try_from(self.refs.len()).expect("graphics offset exceeds u32");
                for n in otherwise {
                    self.add(n)
                }
            }
            _ => {}
        }
        self.rows[p + 1] = u32::try_from(self.refs.len()).expect("graphics offset exceeds u32");
    }
}
fn code(reply: Result<Option<bool>, Limit>) -> u32 {
    match reply {
        Ok(None) => 1,
        Ok(Some(true)) => 2,
        Ok(Some(false)) => 3,
        Err(Limit::Visits) => 4,
        Err(Limit::Depth) => 5,
        Err(Limit::Bytes) => 6,
    }
}
