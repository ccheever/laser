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
