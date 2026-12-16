pub(super) fn collection_generation() -> u32 {
    use std::sync::atomic::{AtomicU32, Ordering};
    static NEXT: AtomicU32 = AtomicU32::new(1);
    NEXT.try_update(Ordering::Relaxed, Ordering::Relaxed, |g| g.checked_add(1))
        .expect("collection generation exhausted")
}

impl Lowerer<'_> {
    // Only the type checker and builder own the meaning of these IDs.
    // Scope 0 denotes the single lexical scope lent to this invocation.
    pub(super) fn collection_leaf(
        &mut self,
        e: &Expr,
        scope: &Scope,
    ) -> Result<Option<([u32; 5], Ty)>, LowerError> {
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
            Expr::Number(..) | Expr::Bool(..) => {
                let [kind, lo, hi] = collection_document::literal(self.collection_generation, e);
                match kind {
                    1 | 2 => ([3, 0, 0, u32::from(kind == 1), 0], Ty::Bool),
                    3 => ([0, 0, 0, lo, hi], Ty::Number),
                    _ => panic!("invalid literal projection"),
                }
            }
            Expr::None(_) => ([4, 0, 0, 0, 0], Ty::Option(Box::new(Ty::Unknown))),
            Expr::Ident(name, _) => {
                let Some((kind, i, t)) = collection_lookup(self.collection_generation, scope, name)
                else {
                    return Ok(None);
                };
                let id = match kind {
                    0 => self.slots[i as usize].0,
                    1 => self.derives[i as usize].0,
                    2 => self.resources[i as usize].0,
                    3 => self.mutation_slots[i as usize].0,
                    6 if i <= 65535 => i,
                    7..=10 => i as u16 as u32,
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
                    let kind = collection_key(self.collection_generation, &ty, true);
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
                    let kind = collection_key(self.collection_generation, &ty, true);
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
        let mut receipt = [u32::MAX; 8];
        let mut loan = TypeLoan::new(self.collection_generation);
        let id = loan.add(&ty);
        let n = k::cl_col_body(
            rows,
            edges,
            self.collection_generation,
            0,
            locals.into(),
            id,
            &mut bytes,
            &mut receipt,
        )
        .unwrap();
        assert!(n > 0 && n as usize <= bytes.len());
        bytes.truncate(n as usize);
        let parts = self.b.collection_ranges();
        let checked = k::cl_col_commit(
            &mut receipt,
            self.collection_generation,
            0,
            &bytes,
            self.b.collection_pool(),
            &parts,
        )
        .unwrap();
        assert_eq!(checked, id);
        let code = exact_plan::Code {
            offset: receipt[5],
            len: n,
        };
        self.b.collection_install(code, bytes);
        let tag = k::cl_col_key(&loan.rows, self.collection_generation, checked, true).unwrap();
        assert!((1..=6).contains(&tag));
        (code, ty, tag - 1)
    }
}
