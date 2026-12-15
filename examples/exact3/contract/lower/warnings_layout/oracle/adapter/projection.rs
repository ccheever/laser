use crate::LowerError;
use contract_syntax::{Attr, Expr, Span, TemplatePart};

pub(super) const IDS: &[&str] = &[
    "",
    "lower-line-height-multiplier",
    "lower-width-padding",
    "lower-flex-on-block",
    "lower-scroll-grows",
    "lower-list-beside-fixed",
    "lower-geometry-id",
    "lower-text-px-width",
    "lower-row-lookup",
    "lower-row-own-list",
    "lower-key-position",
    "lower-transform-drag-owners",
    "lower-transform-drag-ineligible",
];

#[derive(Default)]
pub(super) struct Tree {
    pub(super) spans: Vec<Span>,
    rows: Vec<[u32; 12]>,
    text: Vec<u8>,
    parent: usize,
    scope: Option<(Scope, Shapes)>,
}
fn word(n: usize) -> u32 {
    n.try_into().expect("layout projection exceeds u32")
}
fn projected_len(rows: usize, text: usize) -> Option<u32> {
    u32::try_from(rows.checked_mul(48)?.checked_add(text)?).ok()
}
impl Tree {
    pub(super) fn new() -> Self {
        let mut t = Self::default();
        t.open(0, "", Span::default(), 0, 0);
        t
    }
    fn open(&mut self, k: u32, s: &str, at: Span, x: u32, y: u32) {
        let id = self.rows.len();
        let text = self
            .text
            .len()
            .checked_add(s.len())
            .expect("layout text overflow");
        projected_len(id + 1, text).expect("layout projection exceeds u32");
        self.spans.push(at);
        self.rows.push([
            k,
            0,
            word(self.parent),
            word(self.text.len()),
            word(s.len()),
            at.line,
            at.col,
            at.end_col,
            at.source_id,
            word(id),
            x,
            y,
        ]);
        self.text.extend(s.as_bytes());
        self.parent = id;
    }
    fn close(&mut self) {
        self.rows[self.parent][1] = word(self.rows.len());
        self.parent = self.rows[self.parent][2] as usize;
    }
    fn leaf(&mut self, k: u32, s: &str, at: Span, x: u32, y: u32) {
        self.open(k, s, at, x, y);
        self.close();
    }
    pub(super) fn finish(mut self) -> Vec<u8> {
        assert_eq!(self.parent, 0);
        self.close();
        let base = projected_len(self.rows.len(), 0).unwrap();
        let size = projected_len(self.rows.len(), self.text.len()).unwrap();
        let mut result = Vec::with_capacity(size as usize);
        for mut row in self.rows {
            row[3] = row[3].checked_add(base).unwrap();
            result.extend(row.into_iter().flat_map(u32::to_le_bytes));
        }
        result.extend(self.text);
        result
    }
    pub(super) fn attrs(&mut self, attrs: &[Attr]) {
        for a in attrs {
            self.open(20, &a.name, a.span, a.written.into(), 0);
            self.expr(&a.value);
            self.services(a);
            self.close();
        }
    }
    fn expr(&mut self, e: &Expr) {
        let (kind, name, x, y) = match e {
            Expr::Number(v, _) => (30, "", v.to_bits() as u32, (v.to_bits() >> 32) as u32),
            Expr::Str(s, _) => (31, s.as_str(), 0, 0),
            Expr::Ident(n, _) => (32, n.as_str(), 0, 0),
            Expr::Bool(b, _) => (33, "", (*b).into(), 0),
            Expr::Ternary(..) => (34, "", 0, 0),
            Expr::Match { var, .. } => (35, var.as_str(), 0, 0),
            Expr::Call(n, ..) => (36, n.as_str(), 0, 0),
            Expr::Member(_, n, _) => (37, n.as_str(), 0, 0),
            Expr::List(..) => (38, "", 0, 0),
            Expr::Some(..) => (39, "", 0, 0),
            Expr::None(..) => (40, "", 0, 0),
            Expr::Typed(..) => (41, "", 0, 0),
            Expr::Unary(op, ..) => (42, "", *op as u32, 0),
            Expr::Binary(op, ..) => (43, "", *op as u32, 0),
            Expr::Template(..) => (44, "", 0, 0),
            _ => (46, "", 0, 0),
        };
        self.open(kind, name, e.span(), x, y);
        if let Expr::Template(parts, _) = e {
            for part in parts {
                match part {
                    TemplatePart::Text(s) => self.leaf(45, s, e.span(), 0, 0),
                    TemplatePart::Expr(x) => self.expr(x),
                }
            }
        } else {
            for (x, names) in e.scoped_operands() {
                let first = self.rows.len();
                self.expr(x);
                if !names.is_empty() {
                    let outer = self.parent;
                    self.parent = first;
                    for name in names.iter() {
                        self.leaf(59, name, x.span(), 0, 0)
                    }
                    self.close();
                    assert_eq!(self.parent, outer);
                }
            }
        }
        self.type_info(e);
        self.close();
    }
}
include!("view.rs");
include!("checked.rs");

impl Tree {
    pub(super) fn refs<'a>(
        direct: &[&'a Attr],
        styles: &'a [StyleDecl],
        name: &str,
    ) -> (Self, Vec<&'a Attr>) {
        let mut t = Self::new();
        let mut refs = vec![];
        for style in styles {
            t.open(21, &style.name, style.span, 0, 0);
            for a in &style.attrs {
                t.leaf(20, &a.name, a.span, a.written.into(), word(refs.len()));
                refs.push(a);
            }
            t.close();
        }
        t.open(16, name, Span::default(), 0, 0);
        for &a in direct {
            t.open(20, &a.name, a.span, a.written.into(), word(refs.len()));
            t.expr(&a.value);
            t.close();
            refs.push(a);
        }
        t.close();
        (t, refs)
    }
}
include!("drag.rs");
