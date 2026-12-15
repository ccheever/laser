// Adapt Rust references to document-local IDs. The same field projection
// serves both prospective mutable loans and shared ones. K returns the
// slots that may be yielded and selects all binder and child relationships.
use crate::ast::{
    Attr, EnumMatchArm, Expr, MatchPattern, Node, OutcomeSubject, TemplatePart, ViewMatchArm,
};
const NIL: u32 = u32::MAX;

#[derive(Default)]
struct Doc<'a> {
    rows: Vec<u32>,
    cells: Vec<u64>,
    ranges: Vec<u32>,
    edges: Vec<u32>,
    bytes: Vec<u8>,
    words: std::collections::BTreeMap<u32, &'a String>,
    names: std::collections::BTreeMap<u32, &'a [String]>,
}
impl<'a> Doc<'a> {
    fn row(&mut self, ty: u32, tag: u32, cells: &[u32]) -> u32 {
        let id = self.rows.len() as u32 / 4;
        let s = self.cells.len() as u32;
        self.cells.extend(cells.iter().map(|&x| u64::from(x)));
        self.rows.extend([ty, tag, s, self.cells.len() as u32]);
        id
    }
    fn list(&mut self, items: Vec<u32>) -> u32 {
        let id = self.ranges.len() as u32 / 2;
        self.ranges.extend([
            self.edges.len() as u32,
            (self.edges.len() + items.len()) as u32,
        ]);
        self.edges.extend(items);
        id
    }
    fn word(&mut self, word: &'a String) -> u32 {
        let id = self.ranges.len() as u32 / 2;
        self.ranges.push(self.bytes.len() as u32);
        self.bytes.extend(word.as_bytes());
        self.ranges.push(self.bytes.len() as u32);
        self.words.insert(id, word);
        id
    }
    fn params(&mut self, names: &'a [String]) -> u32 {
        let ids = names.iter().map(|n| self.word(n)).collect();
        let id = self.list(ids);
        self.names.insert(id, names);
        id
    }
    fn pattern(&mut self, p: &'a MatchPattern) -> u32 {
        match p {
            MatchPattern::Variant { bindings, .. } => {
                let names = self.params(bindings);
                self.row(80, 0, &[NIL, NIL, names])
            }
            MatchPattern::StrLits(_) => self.row(80, 1, &[NIL]),
            MatchPattern::Wildcard => self.row(80, 2, &[]),
        }
    }
}
