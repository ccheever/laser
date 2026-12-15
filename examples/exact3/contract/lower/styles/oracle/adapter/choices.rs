use contract_syntax::Expr;

#[derive(Default)]
pub struct Choices<'a> {
    pub kinds: Vec<u8>,
    pub nodes: Vec<&'a Expr>,
}

impl<'a> Choices<'a> {
    pub fn from_expr(root: &'a Expr) -> Self {
        let mut out = Self::default();
        let mut stack = vec![root];
        while let Some(e) = stack.pop() {
            out.nodes.push(e);
            out.kinds.push(match e {
                Expr::Str(..) => 1,
                Expr::None(_) => 2,
                Expr::Ternary(_, a, b, _)
                | Expr::Match {
                    some: a, none: b, ..
                } => {
                    stack.push(b);
                    stack.push(a);
                    3
                }
                Expr::Let { body, .. } => {
                    stack.push(body);
                    4
                }
                _ => 0,
            });
        }
        out
    }
}

fn counted(bytes: &mut Vec<u8>, field: &[u8]) {
    bytes.extend(u32::try_from(field.len()).unwrap().to_le_bytes());
    bytes.extend(field);
}

pub fn attributes(attrs: &[contract_syntax::Attr]) -> (Vec<u8>, Vec<u32>) {
    let mut bytes = vec![];
    let mut offsets = vec![];
    for a in attrs {
        offsets.push(u32::try_from(bytes.len() + 1).unwrap());
        counted(&mut bytes, a.name.as_bytes());
        let choices = Choices::from_expr(&a.value);
        counted(&mut bytes, &choices.kinds);
        for node in choices.nodes {
            if let Expr::Str(s, _) = node {
                counted(&mut bytes, s.as_bytes());
            }
        }
    }
    (bytes, offsets)
}

impl Choices<'_> {
    pub fn strings(&self) -> Vec<u8> {
        let mut data = Vec::new();
        for node in &self.nodes {
            if let Expr::Str(s, _) = node {
                counted(&mut data, s.as_bytes());
            }
        }
        data
    }
}
