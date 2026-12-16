use crate::warnings::TextStyles;
use contract_syntax::{Attr, Expr, File, Node, Span, TemplatePart};

#[derive(Default)]
struct Projection<'a> {
    text: String,
    e: Vec<u32>,
    refs: Vec<Option<&'a Expr>>,
    rows: Vec<u32>,
    attrs: Vec<&'a Attr>,
    nodes: Vec<u32>,
    styles: Vec<u32>,
    made: Vec<u32>,
}
fn span(s: Span) -> [u32; 4] {
    [s.source_id, s.line, s.col, s.end_col]
}
impl<'a> Projection<'a> {
    fn bytes(&mut self, s: &str) -> [u32; 2] {
        let pos = self.text.len();
        self.text.push_str(s);
        [
            u32::try_from(pos).expect("graphics offset exceeds u32"),
            u32::try_from(s.len()).expect("graphics offset exceeds u32"),
        ]
    }
    fn expr(&mut self, value: &'a Expr) -> u32 {
        let p = self.e.len();
        self.refs.push(Some(value));
        let (kind, name) = match value {
            Expr::Str(s, ..) => (1, s.as_str()),
            Expr::Template(..) => (2, ""),
            Expr::Ternary(..) => (4, ""),
            Expr::Ident(s, ..) => (5, s.as_str()),
            _ => (0, ""),
        };
        let [start, len] = self.bytes(name);
        let at = value.span();
        self.e.extend([kind, 0, start, len, at.source_id, at.line]);
        match value {
            Expr::Template(parts, _) => {
                for part in parts {
                    match part {
                        TemplatePart::Text(t) => {
                            let [off, n] = self.bytes(t);
                            self.e.extend([
                                3,
                                u32::try_from(self.e.len() + 6)
                                    .expect("graphics offset exceeds u32"),
                                off,
                                n,
                                0,
                                0,
                            ]);
                            self.refs.push(None);
                        }
                        TemplatePart::Expr(v) => {
                            self.expr(v);
                        }
                    }
                }
            }
            Expr::Ternary(_, a, b, _) => {
                self.expr(a);
                self.expr(b);
            }
            _ => {}
        }
        self.e[p + 1] = u32::try_from(self.e.len()).expect("graphics offset exceeds u32");
        u32::try_from(p).expect("graphics offset exceeds u32")
    }
    fn attributes(&mut self, list: &'a [Attr]) -> [u32; 2] {
        let start = self.attrs.len();
        for a in list {
            let [p, n] = self.bytes(&a.name);
            let v = self.expr(&a.value);
            self.rows.extend([p, n, v, a.written as u32]);
            self.rows.extend(span(a.span));
            self.attrs.push(a);
        }
        [
            u32::try_from(start).expect("graphics offset exceeds u32"),
            u32::try_from(list.len()).expect("graphics offset exceeds u32"),
        ]
    }
    fn visit(&mut self, nodes: &'a [Node], parent: u32) {
        for node in nodes {
            let id = u32::try_from(self.nodes.len() / 10).expect("graphics offset exceeds u32");
            let (name, v, rows) = match node {
                Node::Element {
                    tag,
                    positional,
                    attrs,
                    ..
                } => (
                    self.bytes(tag),
                    positional.first().map_or(u32::MAX, |s| self.expr(s)),
                    self.attributes(attrs),
                ),
                Node::Use { .. } => ([1, u32::MAX], u32::MAX, [0, 0]),
                _ => ([0, u32::MAX], u32::MAX, [0, 0]),
            };
            self.nodes.extend(name);
            self.nodes.extend([parent, v]);
            self.nodes.extend(rows);
            self.nodes.extend(span(node.span()));
            for list in node.child_lists() {
                self.visit(list, id)
            }
        }
    }
    fn inputs(&mut self, nodes: &'a [Node], file: &'a File, lowered: &TextStyles) {
        self.visit(nodes, u32::MAX);
        for s in &file.styles {
            let name = self.bytes(&s.name);
            let rows = self.attributes(&s.attrs);
            self.styles.extend(name);
            self.styles.extend(rows);
        }
        for ((at, _, name), style) in lowered {
            let tag = self.bytes(name);
            self.made.extend(tag);
            self.made.extend(span(*at));
            self.made.push(match style.as_ref().and_then(|s| s.native) {
                None => 0,
                Some(false) => 1,
                Some(true) => 2,
            });
        }
    }
}
