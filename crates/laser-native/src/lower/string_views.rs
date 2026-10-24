//! @ref LLP 0007#string-byte-views-and-substrings--2026-10-23 — P58 keeps native views within stable backing lifetimes
use super::*;
use std::collections::HashSet;

impl Lower<'_> {
    pub(super) fn syntax_root(&self, b: &Body, e: &ast::Expr) -> Option<LocalId> {
        match &e.kind {
            E::Path(p) => self.local_of(b, p.id).or_else(|| self.local_of(b, e.id)),
            E::Field { base, .. } | E::Index { base, .. } => self.syntax_root(b, base),
            _ => None,
        }
    }

    fn contains_buffer(&self, ty: &Ty, seen: &mut HashSet<Ty>) -> bool {
        if !seen.insert(ty.clone()) {
            return false;
        }
        match ty {
            Ty::Str | Ty::Bytes | Ty::List(_) => true,
            Ty::Option(t) => self.contains_buffer(t, seen),
            Ty::Result(a, b) => self.contains_buffer(a, seen) || self.contains_buffer(b, seen),
            Ty::Tuple(ts) => ts.iter().any(|t| self.contains_buffer(t, seen)),
            Ty::Record(i) | Ty::Object(i) => self.program.records[*i]
                .fields
                .iter()
                .any(|(_, t)| self.contains_buffer(t, seen)),
            Ty::Enum(i) => self.program.enums[*i]
                .variants
                .iter()
                .any(|(_, ts)| ts.iter().any(|t| self.contains_buffer(t, seen))),
            _ => false,
        }
    }

    // Pilot retains immutable buffer payloads. Native views borrow storage;
    // materializing inline bytes alone does not retain a replaced owner.
    pub(super) fn note_buffer_view(&self, b: &mut Body, e: &ast::Expr) -> R<()> {
        let Some(loan) = self.tables.view_loans.get(&e.id) else {
            return Ok(());
        };
        let ty = self.node_ty(loan.backing, e.span)?;
        if !self.contains_buffer(&ty, &mut HashSet::new()) {
            return Ok(());
        }
        let mut backing = None;
        walk(e, &mut |node| {
            if node.id == loan.backing {
                backing = Some(node.clone());
            }
        });
        let Some(backing) = backing else {
            return refuse(e.span, "a buffer view with unresolved backing");
        };
        if let Some(root) = self.syntax_root(b, &backing) {
            if self.holds_object(&b.locals[root].ty) {
                return refuse(
                    e.span,
                    "buffer view through an object alias: native views cannot retain replaced buffer backing",
                );
            }
            b.buffer_view_roots.insert(root);
            if let Some(owners) = b.view_backings.get(&root) {
                b.buffer_view_roots.extend(owners);
            }
            Ok(())
        } else if matches!(backing.kind, E::Lit(ast::Lit::Str(_) | ast::Lit::Bytes(_))) {
            // C literals are immortal; Rust shares LazyLock buffers.
            Ok(())
        } else {
            refuse(
                e.span,
                "buffer view of temporary storage: native views require a backing place or literal",
            )
        }
    }

    // A later iteration may still hold a view created after a write in the
    // source order. Seed loans of outer locals before lowering any loop part;
    // loop-local backing is recorded normally once its binding is available.
    pub(super) fn note_loop_buffer_views(&self, b: &mut Body, e: &ast::Expr) -> R<()> {
        let mut backings = HashSet::new();
        let mut result = Ok(());
        walk(e, &mut |node| {
            if let Some(loan) = self.tables.view_loans.get(&node.id) {
                match self.node_ty(loan.backing, node.span) {
                    Ok(ty) if self.contains_buffer(&ty, &mut HashSet::new()) => {
                        backings.insert(loan.backing);
                    }
                    Err(err) => result = Err(err),
                    _ => {}
                }
            }
        });
        result?;
        walk(e, &mut |node| {
            if backings.contains(&node.id) {
                if let Some(root) = self.syntax_root(b, node) {
                    b.buffer_view_roots.insert(root);
                }
            }
        });
        Ok(())
    }

    pub(super) fn has_buffer_view(&self, b: &Body, e: &ast::Expr) -> bool {
        self.syntax_root(b, e)
            .is_some_and(|root| b.buffer_view_roots.contains(&root))
    }

    // A view binding can survive a nested block or an owned iteration binding.
    // Include copied view bindings so an intermediate alias cannot hide its owner.
    pub(super) fn view_backings(
        &self,
        b: &Body,
        value: &ast::Expr,
        destination_depth: usize,
    ) -> R<BTreeSet<LocalId>> {
        let mut backings = HashSet::new();
        walk(value, &mut |node| {
            if let Some(loan) = self.tables.view_loans.get(&node.id) {
                backings.insert(loan.backing);
            }
        });
        let mut roots = BTreeSet::new();
        walk(value, &mut |node| {
            if let Some(root) = self.syntax_root(b, node) {
                if backings.contains(&node.id)
                    && self.contains_buffer(&b.locals[root].ty, &mut HashSet::new())
                {
                    if let Some(owners) = b
                        .view_backings
                        .get(&root)
                        .filter(|owners| !owners.is_empty())
                    {
                        roots.extend(owners);
                    } else {
                        roots.insert(root);
                    }
                }
                if let Some(owners) = b.view_backings.get(&root) {
                    roots.extend(owners);
                }
            }
        });
        if roots
            .iter()
            .any(|root| b.local_depths[*root] > destination_depth)
        {
            return refuse(
                value.span,
                "a view outliving its block or iteration backing: native views require an owner in the destination scope",
            );
        }
        Ok(roots)
    }

    pub(super) fn refuse_buffer_view_write(&self, b: &Body, e: &ast::Expr) -> R<()> {
        if self.has_buffer_view(b, e) {
            return refuse(
                e.span,
                "replacing buffer view backing: native views cannot retain replaced buffer storage",
            );
        }
        Ok(())
    }
}

/// Views borrow; storing one would need a lifetime the slice does not model.
pub(super) fn contains_view(t: &Ty) -> bool {
    match t {
        Ty::View(_) => true,
        Ty::List(t) | Ty::Option(t) => contains_view(t),
        Ty::Result(a, b) => contains_view(a) || contains_view(b),
        Ty::Tuple(ts) => ts.iter().any(contains_view),
        _ => false,
    }
}
