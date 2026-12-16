impl Lowerer<'_> {
    // Only the type checker and builder own the meaning of these IDs.
    // Scope 0 denotes the single lexical scope lent to this invocation.
    pub(super) fn collection_leaf(
        &mut self,
        e: &Expr,
        scope: &Scope,
    ) -> Result<Option<([u32; 5], Ty)>, LowerError> {
        use contract_types::Ref;
        if !matches!(
            e,
            Expr::Ident(..) | Expr::Bool(..) | Expr::None(..) | Expr::Number(..) | Expr::Str(..)
        ) {
            return Ok(None);
        }
        if !scope.in_action() {
            if let Some((derive, ty)) = self.shared_expression(e, scope)? {
                return Ok(Some(([7, 0, 0, derive.0, 1], ty)));
            }
        }
        let row = match e {
            Expr::Str(s, _) => ([1, 0, 0, self.b.str(s).0, 0], Ty::String),
            Expr::Number(n, _) => (
                [0, 0, 0, n.to_bits() as u32, (n.to_bits() >> 32) as u32],
                Ty::Number,
            ),
            Expr::Bool(b, _) => ([3, 0, 0, u32::from(*b), 0], Ty::Bool),
            Expr::None(_) => ([4, 0, 0, 0, 0], Ty::Option(Box::new(Ty::Unknown))),
            Expr::Ident(name, _) => {
                let Some((r, t)) = scope.lookup(name) else {
                    return Ok(None);
                };
                let (kind, id) = match r {
                    Ref::Slot(i) => (0, self.slots[i as usize].0),
                    Ref::Derive(i) => (1, self.derives[i as usize].0),
                    Ref::Resource(i) => (2, self.resources[i as usize].0),
                    Ref::Mutation(i) => (3, self.mutation_slots[i as usize].0),
                    Ref::Param(i) if i as usize <= 65535 => (6, i as u32),
                    Ref::Item(i) => (7, i as u16 as u32),
                    Ref::Index(i) => (8, i as u16 as u32),
                    Ref::Bound(i) => (9, i as u16 as u32),
                    Ref::Local(i) => (10, i as u16 as u32),
                    _ => return Ok(None),
                };
                ([7, 0, 0, id, kind], t.clone())
            }
            _ => return Ok(None),
        };
        Ok(Some(row))
    }

    pub(super) fn collection_code(
        &mut self,
        e: &Expr,
        scope: &Scope,
        locals: u16,
    ) -> Result<(exact_plan::Code, Ty, u32), LowerError> {
        let mut rows = Vec::new();
        let mut edges = Vec::new();
        let ty = if let Expr::List(items, _) = e {
            if !items.iter().all(|v| {
                matches!(
                    v,
                    Expr::Number(..) | Expr::Bool(..) | Expr::None(..) | Expr::Str(..)
                )
            }) {
                return self.typed_value(e, scope, locals, false).map(|(code, ty)| {
                    let kind = list_kind(&ty);
                    (code, ty, kind)
                });
            }
            if !scope.in_action() {
                if let Some((derive, t)) = self.shared_expression(e, scope)? {
                    return Ok(self.collection_admit(&[7, 0, 0, derive.0, 1], &[], locals, t));
                }
            }
            let mut item = Ty::Unknown;
            for x in items {
                let (leaf, t) = self.collection_leaf(x, scope)?.unwrap();
                item = item.unify(&t).unwrap_or(Ty::Unknown);
                edges.push(word(rows.len() / 5));
                rows.extend(leaf);
            }
            rows.extend([5, 0, word(items.len()), 0, 0]);
            Ty::List(Box::new(item))
        } else {
            let Some((row, t)) = self.collection_leaf(e, scope)? else {
                // Calls, branches and other unprojected AST constructors
                // still require the generic checked expression visitor.
                return self.typed_value(e, scope, locals, false).map(|(code, ty)| {
                    let kind = list_kind(&ty);
                    (code, ty, kind)
                });
            };
            rows.extend(row);
            t
        };
        Ok(self.collection_admit(&rows, &edges, locals, ty))
    }

    pub(super) fn collection_admit(
        &mut self,
        rows: &[u32],
        edges: &[u32],
        locals: u16,
        ty: Ty,
    ) -> (exact_plan::Code, Ty, u32) {
        let mut bytes = vec![0; rows.len() * 4 + 1];
        let mut receipt = [u32::MAX; 4];
        // A nonzero handle transports the checked list-item tag. Zero
        // is reserved for a missing call at the host boundary.
        let kind = list_kind(&ty) + 1;
        let n = k::cl_col_body(
            rows,
            edges,
            0,
            locals.into(),
            kind,
            &mut bytes,
            &mut receipt,
        )
        .unwrap();
        assert!(n > 0 && n as usize <= bytes.len());
        bytes.truncate(n as usize);
        let code = self.b.collection_body(bytes);
        let checked = k::cl_col_commit(&receipt, 0, code.offset, code.len).unwrap();
        assert_eq!(checked, kind);
        (code, ty, checked - 1)
    }
}
