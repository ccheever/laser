//! @ref LLP 0007#build-7-author-frictions--2026-10-24 — P65 prepares each display before evaluating the next hole
use super::*;

impl Lower<'_> {
    pub(super) fn template(
        &mut self,
        b: &mut Body,
        ty: Ty,
        parts: &[ast::TemplatePart],
    ) -> R<Expr> {
        let text = |s: &str| Expr {
            ty: Ty::Str,
            kind: ExprKind::Str(s.into()),
        };
        let mut out = None;
        for part in parts {
            if matches!(part, ast::TemplatePart::Str(s) if s.is_empty()) {
                continue;
            }
            let suffix = match part {
                ast::TemplatePart::Str(s) => text(s),
                ast::TemplatePart::Expr(e) if self.node_ty(e.id, e.span)? == Ty::Str => {
                    if out.is_some() {
                        self.reference(b, e)?
                    } else {
                        // The first part becomes the owned result; later
                        // string holes only lend storage for this append.
                        self.expr(b, e)?
                    }
                }
                ast::TemplatePart::Expr(e) => {
                    let value = self.expr(b, e)?;
                    match value.ty {
                        Ty::Int(_) | Ty::F64 => Expr {
                            ty: Ty::Str,
                            kind: ExprKind::Builtin(
                                if value.ty == Ty::F64 {
                                    Builtin::FloatToString
                                } else {
                                    Builtin::IntToString
                                },
                                vec![value],
                            ),
                        },
                        Ty::Bool => Expr {
                            ty: Ty::Str,
                            kind: ExprKind::If(
                                Box::new(value),
                                ir::Block {
                                    stmts: vec![],
                                    tail: Some(Box::new(text("true"))),
                                },
                                Some(ir::Block {
                                    stmts: vec![],
                                    tail: Some(Box::new(text("false"))),
                                }),
                            ),
                        },
                        Ty::Unit => Expr {
                            ty: Ty::Str,
                            kind: ExprKind::Block(ir::Block {
                                stmts: vec![ir::Stmt::Expr(value)],
                                tail: Some(Box::new(text("()"))),
                            }),
                        },
                        _ => {
                            return refuse(
                                e.span,
                                "template Display for this type (native supports strings, integers, floats, bool and unit)",
                            );
                        }
                    }
                }
            };
            let Some(prefix) = out else {
                out = Some(suffix);
                continue;
            };
            let suffix = if matches!(
                suffix.kind,
                ExprKind::Borrow(_) | ExprKind::BorrowTemp(_) | ExprKind::Trapped(..)
            ) {
                suffix
            } else {
                Expr {
                    ty: Ty::Str,
                    kind: ExprKind::BorrowTemp(Box::new(suffix)),
                }
            };
            out = Some(Expr {
                ty: ty.clone(),
                kind: ExprKind::Builtin(Builtin::StrAppend, vec![prefix, suffix]),
            });
        }
        Ok(out.unwrap_or_else(|| text("")))
    }
}
