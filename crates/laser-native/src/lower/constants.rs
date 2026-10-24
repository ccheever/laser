//! @ref LLP 0007#build-6-append-and-lowering--2026-10-23 — P61 inlines immutable constant values
use super::*;

impl Lower<'_> {
    pub(super) fn constant(&mut self, b: &mut Body, def: DefId, span: Span) -> R<Expr> {
        let value = self.constants[&def].clone();
        let mut safe = true;
        walk(&value, &mut |e| {
            safe &= match &e.kind {
                E::Lit(_) | E::Path(_) | E::Tuple(_) | E::Record { .. } => true,
                E::Call { callee, .. } => matches!(&callee.kind, E::Path(p)
                    if self.tables.res(p.id).is_some_and(|r| matches!(r, Res::Def(d)
                        if self.tables.def(d).kind == DefKind::Variant))),
                _ => false,
            };
        });
        let ty = self.node_ty(value.id, value.span)?;
        if !safe || self.holds_object(&ty) {
            return refuse(
                span,
                format!(
                    "constant `{}` requiring cached runtime initialization or object identity; native constants inline immutable literal expressions",
                    self.tables.def(def).name
                ),
            );
        }
        self.expr(b, &value)
    }
}
