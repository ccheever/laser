use crate::LowerError;
use contract_syntax::{Attr, Expr, Node, Span};
pub(crate) fn word(i: usize) -> u32 {
    i.try_into().expect("syntax projection exceeds u32")
}
// The top two return values signal short output and invalid input.
pub(crate) fn capacity(current: usize) -> Option<usize> {
    let next = current.saturating_mul(2).min((u32::MAX - 2) as usize);
    (next > current).then_some(next)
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

pub(crate) fn read(b: &[u8]) -> usize {
    u32::from_le_bytes(b[..4].try_into().unwrap()) as usize
}

pub(crate) fn call(op: u32, d: &[u8]) -> Vec<u8> {
    if std::env::var("CD_BYPASS").ok().and_then(|v| v.parse().ok()) == Some(op) {
        return vec![];
    }
    word(d.len());
    let mut dst = vec![0; 256];
    loop {
        let n = cd_ffi::cl_diagnostics(op, d, &mut dst).unwrap();
        if n == u32::MAX {
            let next = capacity(dst.len()).expect("diagnostics capacity exhausted");
            dst.resize(next, 0);
            continue;
        }
        assert!(
            n as usize <= dst.len(),
            "diagnostics invalid projection {op}"
        );
        dst.truncate(n as usize);
        use std::io::Write;
        if let Ok(path) = std::env::var("CD_TRACE") {
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(&[u8::try_from(op).unwrap()])
                .unwrap();
        }
        #[cfg(test)]
        if let Ok(path) = std::env::var("CD_PROTOCOL") {
            let hex = |b: &[u8]| b.iter().map(|x| format!("{x:02x}")).collect::<String>();
            let s = format!("{op}\t{}\t{}\n", hex(d), hex(&dst));
            std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .unwrap()
                .write_all(s.as_bytes())
                .unwrap();
        }
        #[cfg(test)]
        if std::env::var("CD_DISCARD")
            .ok()
            .and_then(|v| v.parse().ok())
            == Some(op)
        {
            dst.clear();
        }
        return dst;
    }
}

impl<'a> Tree<'a> {
    pub fn expr(&mut self, e: &'a Expr) -> usize {
        use contract_syntax::TemplatePart;
        use exact_plan::Stdlib;
        let (kind, name, x): (_, &str, _) = match e {
            Expr::Number(..) => (30, "", 0),
            Expr::Str(s, ..) => (31, s, 0),
            Expr::Ident(n, ..) => (32, n, 0),
            Expr::Bool(..) => (33, "", 0),
            Expr::Ternary(..) => (34, "", 0),
            Expr::Match { var, .. } => (35, var, 0),
            Expr::Call(n, ..) => (
                36,
                n,
                match Stdlib::from_name(n) {
                    Some(Stdlib::PerformanceNow) => 1,
                    Some(Stdlib::Length) => 2,
                    Some(Stdlib::IndexOf) => 3,
                    Some(f) if f.returns() == "bool" => 4,
                    _ => 0,
                },
            ),
            Expr::Member(_, n, ..) => (37, n, 0),
            Expr::List(..) => (38, "", 0),
            Expr::Some(..) => (39, "", 0),
            Expr::None(..) => (40, "", 0),
            Expr::Typed(..) => (41, "", 0),
            Expr::Unary(op, ..) => (42, "", *op as u32),
            Expr::Binary(op, ..) => (43, "", *op as u32),
            Expr::Template(..) => (44, "", 0),
            Expr::Let { name, .. } => (46, name, 0),
            Expr::EnumMatch { outcome, .. } => (
                47,
                "",
                u32::from(outcome.as_ref().is_some_and(|o| o.gate.is_some())),
            ),
            Expr::Arrow { .. } => (48, "", 0),
            Expr::Hole(..) => (49, "", 0),
            Expr::RecordUpdate { .. } => (50, "", 0),
            Expr::EnumVariant { .. } => (51, "", 0),
            Expr::OutcomeIs { .. } => (52, "", 0),
            Expr::ParseId { .. } => (53, "", 0),
            Expr::NamedArg(..) => (54, "", 0),
        };
        let i = self.open(kind, name, e.span(), x, 0);
        self.exprs[i] = Some(e);
        if let Expr::Template(parts, _) = e {
            for p in parts {
                match p {
                    TemplatePart::Text(s) => {
                        self.leaf(45, s, e.span(), 0, 0);
                    }
                    TemplatePart::Expr(x) => {
                        self.expr(x);
                    }
                }
            }
        } else {
            for (child, binds) in e.scoped_operands() {
                let j = self.expr(child);
                self.parent = j;
                for name in binds.iter() {
                    self.leaf(15, name, child.span(), 0, 0);
                }
                self.close();
            }
        }
        self.close();
        i
    }
    pub fn node(&mut self, node: &'a Node) -> usize {
        let (kind, name): (_, &str) = match node {
            Node::Element { tag, .. } => (1, tag),
            Node::Use { name, .. } => (2, name),
            Node::When { .. } => (3, ""),
            Node::Each { var, .. } => (4, var),
            Node::Match { some, .. } => (5, &some.0),
            Node::MatchArms { .. } => (6, ""),
            Node::Let { name, .. } => (7, name),
            Node::WithStyle { .. } => (8, ""),
            Node::Section { name, .. } => (9, name),
            Node::Empty(..) => (10, ""),
            Node::Children { .. } => (11, ""),
            Node::Hole(..) => (12, ""),
            Node::Slot { .. } => (13, ""),
        };
        let i = self.open(kind, name, node.span(), 0, 0);
        self.nodes[i] = Some(node);
        i
    }
}

#[test]
fn abi_guard() {
    let path = std::env::var("CD_INPUT").unwrap();
    let op = std::env::var("CD_PROBE").unwrap().parse::<u32>().unwrap();
    let hex = |s: &str| {
        s.as_bytes()
            .chunks_exact(2)
            .map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap())
            .collect::<Vec<_>>()
    };
    for line in std::fs::read_to_string(path).unwrap().lines() {
        let mut fields = line.split('\t');
        let id = fields.next().unwrap().parse::<u32>().unwrap();
        let data = fields.next().unwrap();
        let expected = fields.next().unwrap();
        if id == op && expected != "-" {
            assert_eq!(
                call(op, &hex(data)),
                hex(expected),
                "bypass detected for operation {op}"
            );
            return;
        }
    }
    panic!("empty operation {op}")
}
