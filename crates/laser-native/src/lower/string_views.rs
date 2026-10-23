//! @ref LLP 0007#string-byte-views-and-substrings--2026-10-23 — P58 keeps native views within stable backing lifetimes
use super::*;
use std::collections::HashSet;

impl Lower<'_> {
    fn syntax_root(&self, b: &Body, e: &ast::Expr) -> Option<LocalId> {
        match &e.kind {
            E::Path(p) => self.local_of(b, p.id).or_else(|| self.local_of(b, e.id)),
            E::Field { base, .. } | E::Index { base, .. } => self.syntax_root(b, base),
            _ => None,
        }
    }

    fn contains_string(&self, ty: &Ty, seen: &mut HashSet<Ty>) -> bool {
        if !seen.insert(ty.clone()) {
            return false;
        }
        match ty {
            Ty::Str => true,
            Ty::List(t) | Ty::Option(t) => self.contains_string(t, seen),
            Ty::Result(a, b) => self.contains_string(a, seen) || self.contains_string(b, seen),
            Ty::Tuple(ts) => ts.iter().any(|t| self.contains_string(t, seen)),
            Ty::Record(i) | Ty::Object(i) => self.program.records[*i]
                .fields
                .iter()
                .any(|(_, t)| self.contains_string(t, seen)),
            Ty::Enum(i) => self.program.enums[*i]
                .variants
                .iter()
                .any(|(_, ts)| ts.iter().any(|t| self.contains_string(t, seen))),
            _ => false,
        }
    }

    // Pilot retains immutable string payloads. Native views borrow storage;
    // materializing inline bytes alone does not retain a replaced owner.
    pub(super) fn note_string_view(&self, b: &mut Body, e: &ast::Expr) -> R<()> {
        let Some(loan) = self.tables.view_loans.get(&e.id) else {
            return Ok(());
        };
        let ty = self.node_ty(loan.backing, e.span)?;
        if !self.contains_string(&ty, &mut HashSet::new()) {
            return Ok(());
        }
        let mut backing = None;
        walk(e, &mut |node| {
            if node.id == loan.backing {
                backing = Some(node.clone());
            }
        });
        let Some(backing) = backing else {
            return refuse(e.span, "a string view with unresolved backing");
        };
        if let Some(root) = self.syntax_root(b, &backing) {
            if self.holds_object(&b.locals[root].ty) {
                return refuse(
                    e.span,
                    "string.view through an object alias: native views cannot retain replaced string backing",
                );
            }
            b.string_view_roots.insert(root);
            Ok(())
        } else if matches!(backing.kind, E::Lit(ast::Lit::Str(_))) {
            // C literals are immortal; Rust shares a LazyLock<String>.
            Ok(())
        } else {
            refuse(
                e.span,
                "string.view of temporary string storage: native views require a backing place or literal",
            )
        }
    }

    // A later iteration may still hold a view created after a write in the
    // source order. Seed loans of outer locals before lowering any loop part;
    // loop-local backing is recorded normally once its binding is available.
    pub(super) fn note_loop_string_views(&self, b: &mut Body, e: &ast::Expr) -> R<()> {
        let mut backings = HashSet::new();
        let mut result = Ok(());
        walk(e, &mut |node| {
            if let Some(loan) = self.tables.view_loans.get(&node.id) {
                match self.node_ty(loan.backing, node.span) {
                    Ok(ty) if self.contains_string(&ty, &mut HashSet::new()) => {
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
                    b.string_view_roots.insert(root);
                }
            }
        });
        Ok(())
    }

    pub(super) fn has_string_view(&self, b: &Body, e: &ast::Expr) -> bool {
        self.syntax_root(b, e)
            .is_some_and(|root| b.string_view_roots.contains(&root))
    }

    pub(super) fn refuse_string_view_write(&self, b: &Body, e: &ast::Expr) -> R<()> {
        if self.has_string_view(b, e) {
            return refuse(
                e.span,
                "replacing string.view backing: native views cannot retain replaced string storage",
            );
        }
        Ok(())
    }
}
