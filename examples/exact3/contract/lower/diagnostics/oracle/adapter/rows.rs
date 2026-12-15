use crate::LowerError;
use contract_syntax::{Attr, Expr, Node, Span};
pub(crate) fn word(i: usize) -> u32 {
    i.try_into().expect("syntax projection exceeds u32")
}
pub(crate) fn pair(a: &str, b: &str) -> Vec<u8> {
    let mut d = word(a.len()).to_le_bytes().to_vec();
    d.extend(a.as_bytes());
    d.extend(b.as_bytes());
    d
}
pub(crate) fn attribute(tag: &str, a: &Attr, target: Option<Option<&str>>) -> Vec<u8> {
    let value = if let Expr::Str(v, _) = &a.value {
        Some(v.as_str())
    } else {
        None
    };
    let flags = match target {
        None => 0,
        Some(None) => 2,
        Some(Some(_)) => 4,
    } + u32::from(value.is_some());
    let t = target.flatten().unwrap_or("");
    let mut d: Vec<_> = [word(tag.len()), word(a.name.len()), word(t.len()), flags]
        .into_iter()
        .flat_map(u32::to_le_bytes)
        .collect();
    for s in [tag, a.name.as_str(), t, value.unwrap_or("")] {
        d.extend(s.as_bytes());
    }
    d
}
#[derive(Default)]
pub(crate) struct Tree<'a> {
    pub rows: Vec<[u32; 12]>,
    pub text: Vec<u8>,
    pub parent: usize,
    pub spans: Vec<Span>,
    pub nodes: Vec<Option<&'a Node>>,
    pub attrs: Vec<Option<&'a Attr>>,
    pub exprs: Vec<Option<&'a Expr>>,
}
impl<'a> Tree<'a> {
    pub fn new() -> Self {
        let mut t = Self::default();
        t.open(0, "", Span::default(), 0, 0);
        t
    }
    pub fn open(&mut self, kind: u32, s: &str, span: Span, x: u32, y: u32) -> usize {
        let i = self.rows.len();
        self.rows.push([
            kind,
            0,
            word(self.parent),
            word(self.text.len()),
            word(s.len()),
            span.line,
            span.col,
            span.end_col,
            span.source_id,
            word(i),
            x,
            y,
        ]);
        self.text.extend(s.as_bytes());
        self.spans.push(span);
        self.nodes.push(None);
        self.attrs.push(None);
        self.exprs.push(None);
        self.parent = i;
        i
    }
    pub fn close(&mut self) {
        self.rows[self.parent][1] = word(self.rows.len());
        self.parent = self.rows[self.parent][2] as usize;
    }
    pub fn leaf(&mut self, k: u32, s: &str, span: Span, x: u32, y: u32) -> usize {
        let i = self.open(k, s, span, x, y);
        self.close();
        i
    }
    pub fn pack(&mut self) -> Vec<u8> {
        assert_eq!(self.parent, 0);
        self.close();
        let base = word(self.rows.len().checked_mul(48).unwrap());
        let mut d = Vec::with_capacity(base.checked_add(word(self.text.len())).unwrap() as usize);
        for mut r in self.rows.iter().copied() {
            r[3] += base;
            d.extend(r.into_iter().flat_map(u32::to_le_bytes));
        }
        d.extend(&self.text);
        d
    }
    pub fn inset(attrs: &[Attr]) -> Vec<u8> {
        let mut t = Self::new();
        for a in attrs {
            t.leaf(20, &a.name, a.span, a.written.into(), 0);
        }
        t.pack()
    }
}
