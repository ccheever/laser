// Projection only. Every node and list reference is a byte offset.
// A shared function body has a single root, including recursive calls.
use contract_syntax::{BinOp, Expr, FnDecl, TemplatePart, UnOp};
use std::collections::HashMap;

#[derive(Default)]
pub struct FoldGraph {
    pub data: Vec<u8>,
    calls: Vec<(usize, String)>,
}

impl FoldGraph {
    pub fn build<'a>(
        value: &'a Expr,
        lookup: &impl Fn(&str) -> Option<(&'a FnDecl, &'a Expr)>,
    ) -> Self {
        let mut g = Self::default();
        assert_eq!(g.node(value), 0);
        let mut seen = HashMap::new();
        while let Some((at, name)) = g.calls.pop() {
            let root = *seen.entry(name.clone()).or_insert_with(|| {
                let Some((decl, body)) = lookup(&name) else { return u32::MAX };
                let params: Vec<_> = decl.params.iter().map(|p| g.leaf(4, &p.name)).collect();
                let start = g.list(&params);
                let body = g.node(body);
                g.row(7, [start, params.len() as u32, body, 0])
            });
            g.data[at..at + 4].copy_from_slice(&root.to_le_bytes());
        }
        let _ = g.end();
        g
    }

    fn end(&self) -> u32 {
        u32::try_from(self.data.len()).unwrap()
    }

    fn list(&mut self, values: &[u32]) -> u32 {
        let offset = self.end();
        for n in values {
            self.data.extend(n.to_le_bytes());
        }
        offset
    }

    fn row(&mut self, op: u8, fields: [u32; 4]) -> u32 {
        let offset = self.end();
        self.data.push(op);
        self.list(&fields);
        offset
    }

    fn bytes(&mut self, text: &str) -> [u32; 4] {
        let start = self.end();
        self.data.extend(text.as_bytes());
        [start, self.end() - start, 0, 0]
    }

    fn leaf(&mut self, op: u8, text: &str) -> u32 {
        let fields = self.bytes(text);
        self.row(op, fields)
    }

    fn node(&mut self, value: &Expr) -> u32 {
        let pos = self.row(0, [0; 4]);
        let (op, fields) = match value {
            Expr::Number(n, _) => (1, [n.to_bits() as u32, (n.to_bits() >> 32) as u32, 0, 0]),
            Expr::Bool(b, _) => (2, [u32::from(*b), 0, 0, 0]),
            Expr::Str(s, _) => (3, self.bytes(s)),
            Expr::Ident(n, _) => (4, self.bytes(n)),
            Expr::Let { name, value, body, .. } => {
                let mut fields = self.bytes(name);
                fields[2] = self.node(value);
                fields[3] = self.node(body);
                (5, fields)
            }
            Expr::Call(name, args, _) => {
                self.calls.push((pos as usize + 1, name.clone()));
                let args: Vec<_> = args.iter().map(|a| self.node(a)).collect();
                (6, [u32::MAX, self.list(&args), args.len() as u32, 0])
            }
            Expr::Template(parts, _) => {
                let parts: Vec<_> = parts.iter().map(|p| match p {
                    TemplatePart::Text(s) => self.leaf(9, s),
                    TemplatePart::Expr(e) => self.node(e),
                }).collect();
                (8, [self.list(&parts), parts.len() as u32, 0, 0])
            }
            Expr::Ternary(c, a, b, _) => (10, [self.node(c),self.node(a),self.node(b),0]),
            Expr::Unary(op, a, _) => (match op { UnOp::Neg => 11, UnOp::Not => 12 }, [self.node(a),0,0,0]),
            Expr::Binary(op, a, b, _) => {
                let tag = match op {
                    BinOp::Add => 16, BinOp::Sub => 17, BinOp::Mul => 18,
                    BinOp::Div => 19, BinOp::Rem => 20, BinOp::Eq => 21,
                    BinOp::Ne => 22, BinOp::Lt => 23, BinOp::Le => 24,
                    BinOp::Gt => 25, BinOp::Ge => 26, BinOp::And => 27,
                    BinOp::Or => 28,
                };
                (tag, [self.node(a), self.node(b), 0, 0])
            }
            _ => (0, [0; 4]),
        };
        let row = &mut self.data[pos as usize..pos as usize + 17];
        row[0] = op;
        for (field, n) in row[1..].chunks_exact_mut(4).zip(fields) {
            field.copy_from_slice(&n.to_le_bytes());
        }
        pos
    }
}
