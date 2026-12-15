// Borrow syntax in declaration order. No name resolution, target indices
// or visitation marks are transported from Rust. For shape fields the
// sibling resolver supplies the type or error for each atomic syntax node.
use crate::{Shapes, Ty, TypeError};
use contract_syntax::{Expr, File, Span, TypeExpr};

#[derive(Default)]
pub struct Graph {
    pub words: Vec<u32>,
    pub names: String,
    pub sites: Vec<Span>,
    pub errors: Vec<Option<TypeError>>,
}
impl Graph {
    fn name(&mut self, name: &str) -> [u32; 2] {
        let at = self.names.len();
        self.names.push_str(name);
        [at as u32, name.len() as u32]
    }
    fn init(n: usize, shape: bool) -> Self {
        let mut g = Self::default();
        g.words.extend([shape as u32, n as u32]);
        g.words.resize(2 + 4 * n, 0);
        g
    }
    fn node(&mut self, i: usize, key: &str, start: usize) {
        let [off, n] = self.name(key);
        let end = self.words.len();
        self.words[2 + 4 * i..6 + 4 * i].copy_from_slice(&[off, n, start as u32, end as u32]);
    }
    pub fn functions(file: &File) -> Self {
        let mut g = Self::init(file.fns.len(), false);
        for (i, f) in file.fns.iter().enumerate() {
            g.sites.push(f.span);
            let start = g.words.len();
            for e in f.body.walk() {
                if let Expr::Call(name, ..) = e {
                    let [off, n] = g.name(name);
                    g.words.extend([1, off, n, 0, 0, 0]);
                } else {
                    g.words.extend([0; 6]);
                }
            }
            g.node(i, &f.name, start)
        }
        g
    }
    pub fn shapes(file: &File, s: &Shapes) -> Self {
        let mut g = Self::init(file.shapes.len(), true);
        for (i, decl) in file.shapes.iter().enumerate() {
            let start = g.words.len();
            for field in &decl.fields {
                let site = g.sites.len() as u32;
                g.sites.push(field.span);
                let [a, b] = g.name(&field.name);
                let mut e = &field.ty;
                loop {
                    let (kind, next) = match e {
                        TypeExpr::Option(x, _) => (2, x),
                        TypeExpr::List(x, _) => (3, x),
                        TypeExpr::BoundedList(x, ..) => (4, x),
                        leaf => {
                            let answer = s.resolve(leaf);
                            let (tag, [off, n]) = match &answer {
                                Ok(Ty::Record(name)) => (1, g.name(name)),
                                Ok(_) => (0, [0, 0]),
                                Err(_) => (5, [0, 0]),
                            };
                            g.errors.push(answer.err());
                            g.words.extend([tag, off, n, a, b, site]);
                            break;
                        }
                    };
                    g.words.extend([kind, 0, 0, a, b, site]);
                    e = next;
                }
            }
            g.node(i, &decl.name, start)
        }
        g
    }
}
