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
        let id = wire_append(self.rows.len(), 4).0 / 4;
        let (start, end) = wire_append(self.cells.len(), cells.len());
        self.cells.extend(cells.iter().copied().map(u64::from));
        self.rows.extend([ty, tag, start, end]);
        id
    }
    // Deep projection reserves a row for a child before its fields are
    // known, so the converter never recurses into the child.
    fn reserve(&mut self) -> u32 {
        let id = wire_append(self.rows.len(), 4).0 / 4;
        self.rows.extend([0; 4]);
        id
    }
    fn put(&mut self, at: u32, ty: u32, tag: u32, cells: &[u32]) -> u32 {
        if at == NIL {
            return self.row(ty, tag, cells);
        }
        let (start, end) = wire_append(self.cells.len(), cells.len());
        self.cells.extend(cells.iter().copied().map(u64::from));
        let i = at as usize * 4;
        self.rows[i..i + 4].copy_from_slice(&[ty, tag, start, end]);
        at
    }
    fn list(&mut self, items: Vec<u32>) -> u32 {
        let id = wire_append(self.ranges.len(), 2).0 / 2;
        let (start, end) = wire_append(self.edges.len(), items.len());
        self.ranges.extend([start, end]);
        self.edges.extend(items);
        id
    }
    fn word(&mut self, word: &'a String) -> u32 {
        let id = wire_append(self.ranges.len(), 2).0 / 2;
        let (start, end) = wire_append(self.bytes.len(), word.len());
        self.ranges.extend([start, end]);
        self.bytes.extend_from_slice(word.as_bytes());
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
