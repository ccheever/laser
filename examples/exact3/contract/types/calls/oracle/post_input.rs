use super::ca_input::Tape;
use contract_syntax::{Expr, File, Node, Span, Stmt};
use std::collections::BTreeSet;
pub struct Posts<'a> {
    pub x: Tape,
    pub stmts: Vec<&'a Stmt>,
}
fn atom(x: &mut Tape, e: Option<&Expr>) -> [u32; 3] {
    let (kind, s) = match e {
        Some(Expr::Str(n, _)) => (1, n),
        Some(Expr::Ident(n, _)) => (2, n),
        Some(Expr::Call(n, _, _)) => (3, n),
        _ => return [0; 3],
    };
    let [a, b] = x.word(s);
    [a, b, kind]
}
impl<'a> Posts<'a> {
    pub fn new(f: &'a File, amb: &BTreeSet<Span>) -> Self {
        let mut x = Tape::default();
        let mut elements = Vec::new();
        for c in &f.components {
            for node in Node::walk(&c.view) {
                if let Node::Element { tag, attrs, .. } = node {
                    elements.push((tag, attrs))
                }
            }
        }
        let n = elements.iter().map(|v| v.1.len()).sum::<usize>();
        x.p.resize(2 + 4 * n, 0);
        x.p[0] = n as u32;
        x.p.push(elements.len() as u32);
        let mut names = Vec::new();
        let mut j = 0;
        for (tag, attrs) in elements {
            let [a, b] = x.word(tag);
            x.p.extend([a, b, j as u32, attrs.len() as u32]);
            for attr in attrs {
                let [start, len, kind] = atom(&mut x, Some(&attr.value));
                x.p[2 + 4 * j..6 + 4 * j].copy_from_slice(&[start, len, kind, 0]);
                names.push(x.word(&attr.name));
                j += 1
            }
        }
        for (i, pair) in names.into_iter().enumerate() {
            x.p[5 + i * 4] = x.p.len() as u32;
            x.p.extend(pair)
        }
        x.p[1] = x.p.len() as u32;
        let mut stmts = f
            .components
            .iter()
            .flat_map(|c| &c.actions)
            .flat_map(|a| &a.body)
            .collect::<Vec<_>>();
        x.p.extend([stmts.len() as u32, 0]);
        let mut i = 0;
        while i < stmts.len() {
            let start = stmts.len();
            let mut name = "";
            let mut args: &[Expr] = &[];
            let stmt = stmts[i];
            let kind = match stmt {
                Stmt::Command {
                    name: n, args: a, ..
                } => {
                    name = n;
                    args = a;
                    1
                }
                Stmt::If {
                    then, otherwise, ..
                } => {
                    stmts.extend(then);
                    stmts.extend(otherwise);
                    2
                }
                Stmt::Match { some, none, .. } => {
                    stmts.extend(&some.1);
                    stmts.extend(none);
                    3
                }
                Stmt::MatchArms { arms, .. } => {
                    for arm in arms {
                        stmts.extend(&arm.body)
                    }
                    4
                }
                Stmt::Call { body, .. } => {
                    stmts.extend(body);
                    5
                }
                _ => 0,
            };
            let [a, b] = x.word(name);
            x.p.extend([
                kind,
                start as u32,
                stmts.len() as u32,
                a,
                b,
                amb.contains(&stmt.span()) as u32,
                args.len() as u32,
            ]);
            let first = atom(&mut x, args.first());
            let second = atom(&mut x, args.get(1));
            x.p.extend(first);
            x.p.extend(second);
            i += 1
        }
        let at = x.p[1] as usize + 1;
        x.p[at] = stmts.len() as u32;
        Self { x, stmts }
    }
    pub fn site(&self, code: u32) -> Span {
        let s = self.stmts[(code / 4) as usize];
        match (code % 4, s) {
            (1, Stmt::Command { args, .. }) => args[0].span(),
            (3, Stmt::Command { args, .. }) => args[1].span(),
            _ => s.span(),
        }
    }
}
