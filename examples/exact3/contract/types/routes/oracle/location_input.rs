use crate::{Shapes, Ty};
use contract_syntax::{Expr, TemplatePart};

pub struct Location<'a> {
    pub p: Vec<u32>,
    pub url: &'a str,
    pub words: String,
    pub table: String,
    pub requests: Vec<(usize, &'a Expr)>,
}
impl<'a> Location<'a> {
    fn event(&mut self, kind: u32, key: &str, n: u32, idx: u32) {
        self.p
            .extend([kind, self.words.len() as u32, key.len() as u32, n, idx]);
        self.words.push_str(key);
    }
    fn walk(&mut self, e: &Expr) {
        match e {
            Expr::Ident(n, _) => self.event(1, n, 0, 0),
            Expr::Str(s, _) => self.event(2, s, 0, 0),
            Expr::Number(n, _) => self.event(3, "", n.to_bits() as u32, (n.to_bits() >> 32) as u32),
            Expr::Call(n, args, _) => {
                let count = args.len() as u32;
                self.event(4, n, count, 0);
                for (j, arg) in args.iter().enumerate() {
                    if j != 0 {
                        self.event(5, n, count, j as u32)
                    }
                    self.walk(arg);
                }
                self.event(6, n, count, 0);
            }
            Expr::Member(base, n, _) => {
                self.walk(base);
                self.event(7, n, 0, 0)
            }
            _ => self.event(9, "", 0, 0),
        }
    }
    pub fn new(e: &'a Expr, s: &Shapes) -> Self {
        let mut v = Self {
            p: vec![0, 0],
            url: "",
            words: String::new(),
            table: String::new(),
            requests: vec![],
        };
        let Some(t) = &s.routes else { return v };
        match e {
            Expr::Str(u, _) => {
                v.p[0] = 1;
                v.url = u;
            }
            Expr::Template(parts, _) => {
                v.p[0] = 2;
                v.p[1] = t.routes.len() as u32;
                for r in &t.routes {
                    v.p.extend([
                        r.notfound as u32,
                        r.name.len() as u32,
                        r.pattern.len() as u32,
                    ]);
                    v.table.push_str(&r.name);
                    v.table.push_str(&r.pattern)
                }
                for part in parts {
                    match part {
                        TemplatePart::Text(text) => v.event(0, text, 0, 0),
                        TemplatePart::Expr(x) => {
                            v.walk(x);
                            v.event(8, "", v.requests.len() as u32, 0);
                            v.requests.push((v.p.len() - 1, x));
                        }
                    }
                }
            }
            _ => v.p[0] = 3,
        }
        v
    }
    pub fn reply(&mut self, i: usize, ty: Option<Ty>) {
        self.p[self.requests[i].0] = match ty {
            Some(Ty::String | Ty::Number | Ty::Enum(_)) => 1,
            Some(_) => 2,
            None => 3,
        }
    }
}
