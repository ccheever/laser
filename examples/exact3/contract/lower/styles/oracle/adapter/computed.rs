// The reference caller supplies a pure function-body map. Preserve calls by
// name and share one root for each definition, including recursive calls.
use contract_syntax::{BinOp, Expr, Span, TemplatePart};
use std::collections::HashMap;

#[derive(Default)]
pub struct Graph {
    pub spans: Vec<Span>,
    pub nodes: Vec<u8>,
    payload: Vec<u8>,
    calls: Vec<(usize, String)>,
}

fn part(out: &mut Vec<u8>, tag: u8, s: &str) {
    out.push(tag);
    out.extend(u32::try_from(s.len()).unwrap().to_le_bytes());
    out.extend(s.as_bytes());
}

impl Graph {
    pub fn build<'a>(value: &'a Expr, body: &dyn Fn(&str) -> Option<&'a Expr>) -> Self {
        let mut graph = Graph::default();
        graph.nodes.extend(0u32.to_le_bytes());
        graph.node(value);
        let mut known = HashMap::new();
        while let Some((offset, name)) = graph.calls.pop() {
            let root = *known
                .entry(name.clone())
                .or_insert_with(|| body(&name).map_or(u32::MAX, |e| graph.node(e)));
            graph.nodes[offset..offset + 4].copy_from_slice(&root.to_le_bytes());
        }
        graph.nodes[..4].copy_from_slice(&u32::try_from(graph.spans.len()).unwrap().to_le_bytes());
        graph.nodes.append(&mut graph.payload);
        graph
    }

    fn node(&mut self, e: &Expr) -> u32 {
        let index = u32::try_from(self.spans.len()).unwrap();
        self.spans.push(e.span());
        let pos = self.nodes.len();
        self.nodes.extend([0; 17]);
        let mut text = Vec::new();
        let (kind, a, b) = match e {
            Expr::Str(s, _) => {
                text.extend(s.as_bytes());
                (1, 0, 0)
            }
            Expr::Template(parts, span) => {
                for p in parts {
                    let id = match p {
                        TemplatePart::Text(t) => self.node(&Expr::Str(t.clone(), *span)),
                        TemplatePart::Expr(v) => self.node(v),
                    };
                    text.extend(id.to_le_bytes());
                }
                for p in parts {
                    match p {
                        TemplatePart::Text(t) => part(&mut text, 0, t),
                        TemplatePart::Expr(Expr::Str(s, _)) => part(&mut text, 1, s),
                        TemplatePart::Expr(Expr::Number(..)) => part(&mut text, 2, ""),
                        TemplatePart::Expr(_) => part(&mut text, 3, ""),
                    }
                }
                (2, 0, u32::try_from(parts.len()).unwrap())
            }
            Expr::Binary(BinOp::Add, l, r, _) => (3, self.node(l), self.node(r)),
            Expr::Ternary(_, l, r, _)
            | Expr::Match {
                some: l, none: r, ..
            } => (4, self.node(l), self.node(r)),
            Expr::Let {
                name, value, body, ..
            } => {
                text.extend(name.as_bytes());
                (5, self.node(value), self.node(body))
            }
            Expr::Ident(name, _) => {
                text.extend(name.as_bytes());
                (6, 0, 0)
            }
            Expr::Call(name, _, _) => {
                self.calls.push((pos + 1, name.clone()));
                (7, u32::MAX, 0)
            }
            _ => (0, 0, 0),
        };
        self.nodes[pos] = kind;
        let start = u32::try_from(self.payload.len()).unwrap();
        let size = u32::try_from(text.len()).unwrap();
        self.payload.extend(text);
        for (field, data) in self.nodes[pos + 1..pos + 17]
            .chunks_exact_mut(4)
            .zip([a, b, start, size])
        {
            field.copy_from_slice(&data.to_le_bytes());
        }
        index
    }
}
