use contract_syntax::Owner;
use contract_types::{Checked, Ref, Scope, Shapes, Ty, infer};

impl Tree {
    pub(super) fn checked(checked: &Checked<'_>, op: u32) -> Self {
        let mut t = Self::new();
        let root = &checked.expanded.root;
        let file = checked.file;
        if op == 6 {
            for a in &root.actions {
                t.open(26, &a.name, a.span, 0, 0);
                crate::theme::scan::stmts(&a.body, &mut |e| t.expr(e));
                t.close();
            }
        }
        if op == 6 || op == 8 {
            for f in &file.fns {
                t.open(27, &f.name, f.span, 0, 0);
                if op == 8 {
                    for p in &f.params {
                        t.leaf(28, &p.name, f.span, 0, 0)
                    }
                    t.expr(&f.body);
                }
                t.close();
            }
        }
        if op == 8 || op == 11 {
            for (j, owner) in checked.expanded.owners.iter().enumerate() {
                if let Owner::Arm { tag, arm } = owner {
                    let name = root.states.get(j).map_or("", |s| &s.name);
                    t.leaf(29, name, Span::default(), *tag, (*arm).into());
                }
            }
            t.styles(&file.styles);
        }
        if op == 8 {
            for s in &file.shapes {
                t.leaf(61, &s.name, s.span, 0, 0)
            }
            if let Some(types) = checked.types.components.first() {
                t.scope = Some((
                    checked.types.component_scope(root, types),
                    checked.types.shapes.clone(),
                ));
                t.rows[0][10] = 1;
            }
        }
        t.view(&root.view);
        t
    }

    fn child_scope(&mut self, n: &Node, j: usize) -> Option<Scope> {
        let (scope, shapes) = self.scope.as_mut()?;
        let old = scope.clone();
        let ty = |e: &Expr| infer(e, &old, shapes).unwrap_or(Ty::Unknown);
        match n {
            Node::Each {
                list, var, index, ..
            } => scope.push_each_of(var, index.as_deref(), ty(list)),
            Node::Match { subject, some, .. } if j == 0 => scope.push_some_of(&some.0, ty(subject)),
            Node::Match { .. } | Node::When { .. } => scope.push_none(),
            Node::MatchArms { arms, .. } => {
                scope.push_none();
                let names: Vec<_> = arms[j]
                    .pattern
                    .bindings()
                    .iter()
                    .filter(|s| *s != "_")
                    .enumerate()
                    .map(|(i, s)| (s.clone(), Ref::Local(word(i)), Ty::Unknown))
                    .collect();
                if !names.is_empty() {
                    scope.push(names)
                }
            }
            Node::Let { name, value, .. } => scope.push_let(name, 0, ty(value)),
            _ => {}
        }
        Some(old)
    }

    fn type_info(&mut self, e: &Expr) {
        if let Some((scope, shapes)) = &self.scope {
            let code = if let Expr::Ident(n, _) = e {
                match scope.lookup(n).map(|p| p.0) {
                    Some(Ref::Slot(_)) => 1,
                    Some(Ref::Derive(_)) => 2,
                    Some(Ref::Resource(_)) => 3,
                    Some(Ref::Prop(_)) => 4,
                    Some(_) => 5,
                    None => 0,
                }
            } else {
                0
            };
            if matches!(e, Expr::Ident(..) | Expr::Member(..)) {
                let ty = infer(e, scope, shapes);
                let name = match &ty {
                    Ok(Ty::List(t) | Ty::BoundedList(t, _)) => match &**t {
                        Ty::Record(name) => Some(name.as_str()),
                        _ => None,
                    },
                    _ => None,
                };
                self.leaf(
                    58,
                    name.unwrap_or(""),
                    e.span(),
                    code,
                    u32::from(name.is_some()),
                );
            }
        }
    }
}
