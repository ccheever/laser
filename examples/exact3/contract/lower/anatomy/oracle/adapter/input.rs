// Retain the immutable Expr handles only for the duration of the call.
// Each handle preserves the original span even when coordinates coincide.
struct AnatomyInput<'a> {
    names: Vec<String>,
    nodes: Vec<&'a Expr>,
    data: Vec<u32>,
    bindings: Vec<u32>,
}

impl<'a> AnatomyInput<'a> {
    fn name(&mut self, s: &str) -> u32 {
        let i = self.names.iter().position(|n| n == s).unwrap_or_else(|| {
            self.names.push(s.to_owned());
            self.names.len() - 1
        });
        u32::try_from(i).unwrap()
    }

    fn new(root: &'a Expr, bound: &[String]) -> Self {
        let mut input = Self {
            names: Vec::new(),
            nodes: Vec::new(),
            data: Vec::new(),
            bindings: Vec::new(),
        };
        for s in bound {
            let id = input.name(s);
            input.bindings.push(id);
        }
        let mut stack = vec![(root, u32::MAX, 0, u32::try_from(bound.len()).unwrap())];
        while let Some((e, parent, first, count)) = stack.pop() {
            let id = u32::try_from(input.nodes.len()).unwrap();
            input.nodes.push(e);
            let (kind, name) = match e {
                Expr::Ident(n, _) => (1, input.name(n)),
                Expr::Ternary(..) => (2, 0),
                Expr::Match { var, .. } => (3, input.name(var)),
                Expr::Let { name, .. } => (4, input.name(name)),
                Expr::Some(..) => (5, 0),
                Expr::Typed(..) => (6, 0),
                Expr::Call(n, ..) => (7, input.name(n)),
                _ => (0, 0),
            };
            input.data.extend([parent, kind, name, first, count]);
            let mut children: Vec<_> = e.scoped_operands().collect();
            while let Some((child, binds)) = children.pop() {
                let start = input.bindings.len();
                for s in binds.iter() {
                    let key = input.name(&String::from(s));
                    input.bindings.push(key);
                }
                stack.push((
                    child,
                    id,
                    u32::try_from(start).unwrap(),
                    u32::try_from(input.bindings.len() - start).unwrap(),
                ));
            }
        }
        input
    }
}
