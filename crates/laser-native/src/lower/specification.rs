//! [inferred] Draft loop specifications lower to checks shared by C and Rust.
//! @ref LLP 0002.000#p3-the-specification-is-what-humans-already-review-it-is-short-and-it-can-say-what-a-proof-needs
use super::*;

fn check(cond: Expr, code: &'static str) -> ir::Stmt {
    ir::Stmt::Expr(Expr {
        ty: Ty::Unit,
        kind: ExprKind::If(
            Box::new(Expr {
                ty: Ty::Bool,
                kind: ExprKind::Not(Box::new(cond)),
            }),
            ir::Block {
                stmts: vec![],
                tail: Some(Box::new(trap(code, "specification clause failed"))),
            },
            None,
        ),
    })
}
fn assign(b: &Body, local: LocalId, value: Expr) -> ir::Stmt {
    ir::Stmt::Assign(
        Place {
            root: local,
            proj: vec![],
            ty: b.locals[local].ty.clone(),
        },
        value,
        None,
    )
}
fn compare(op: ir::CmpOp, lhs: Expr, rhs: Expr) -> Expr {
    Expr {
        ty: Ty::Bool,
        kind: ExprKind::Compare(op, Box::new(lhs), Box::new(rhs)),
    }
}
impl Lower<'_> {
    fn invariant_checks(&mut self, b: &mut Body, spec: &ast::LoopSpec) -> R<Vec<ir::Stmt>> {
        spec.invariants
            .iter()
            .map(|e| self.expr(b, e).map(|e| check(e, "E_INVARIANT_FAILED")))
            .collect()
    }
    pub(super) fn spec_body(
        &mut self,
        b: &mut Body,
        label: &Option<String>,
        spec: &ast::LoopSpec,
        body: &ast::Block,
    ) -> R<(Vec<ir::Stmt>, ir::Block)> {
        let post = self.invariant_checks(b, spec)?;
        let mut pre = post.clone();
        let mut init = vec![];
        if let Some(measure) = &spec.decreases {
            // @ref LLP 0007#specification-follow-up--2026-10-24 — P63 keeps measure evaluation inside the admitted iteration
            let expr = self.expr(b, measure)?;
            let ty = expr.ty.clone();
            let current = self.temp_local(b, "measure", ty.clone());
            let previous = self.temp_local(b, "previous_measure", ty.clone());
            let seen = self.temp_local(b, "measure_seen", Ty::Bool);
            init.push(ir::Stmt::Let(
                Pat::Bind(previous),
                Expr {
                    ty: ty.clone(),
                    kind: ExprKind::Int(0),
                },
            ));
            init.push(ir::Stmt::Let(
                Pat::Bind(seen),
                Expr {
                    ty: Ty::Bool,
                    kind: ExprKind::Bool(false),
                },
            ));
            pre.push(ir::Stmt::Let(Pat::Bind(current), expr));
            pre.push(check(
                compare(
                    ir::CmpOp::Ge,
                    take(b, current),
                    Expr {
                        ty,
                        kind: ExprKind::Int(0),
                    },
                ),
                "E_DECREASES_FAILED",
            ));
            pre.push(ir::Stmt::Expr(Expr {
                ty: Ty::Unit,
                kind: ExprKind::If(
                    Box::new(take(b, seen)),
                    ir::Block {
                        stmts: vec![check(
                            compare(ir::CmpOp::Lt, take(b, current), take(b, previous)),
                            "E_DECREASES_FAILED",
                        )],
                        tail: None,
                    },
                    None,
                ),
            }));
            pre.push(assign(b, previous, take(b, current)));
            pre.push(assign(
                b,
                seen,
                Expr {
                    ty: Ty::Bool,
                    kind: ExprKind::Bool(true),
                },
            ));
        }
        self.loop_exits.push((label.clone(), post.clone()));
        let body = self.loop_body(b, body);
        self.loop_exits.pop();
        pre.push(ir::Stmt::Expr(Expr {
            ty: Ty::Unit,
            kind: ExprKind::Block(discard(body?)),
        }));
        pre.extend(post);
        Ok((
            init,
            ir::Block {
                stmts: pre,
                tail: None,
            },
        ))
    }
    pub(super) fn spec_wrap(&self, init: Vec<ir::Stmt>, loop_: Expr) -> Expr {
        if init.is_empty() {
            return loop_;
        }
        Expr {
            ty: Ty::Unit,
            kind: ExprKind::Block(ir::Block {
                stmts: init,
                tail: Some(Box::new(loop_)),
            }),
        }
    }
    pub(super) fn spec_while(
        &mut self,
        b: &mut Body,
        label: &Option<ast::Ident>,
        cond: &ast::Expr,
        spec: &ast::LoopSpec,
        body: &ast::Block,
    ) -> R<Expr> {
        let label = label.as_ref().map(|l| l.name.clone());
        let mut init = self.invariant_checks(b, spec)?;
        self.loop_exits.push((label.clone(), init.clone()));
        self.while_conditions.push(self.loop_exits.len());
        let cond = self.expr(b, cond);
        self.while_conditions.pop();
        self.loop_exits.pop();
        let cond = cond?;
        let (measure_init, mut body) = self.spec_body(b, &label, spec, body)?;
        // While invariants are established even when its condition is initially false.
        // The entry copy in spec_body belongs to for's per-binding establishment.
        body.stmts.drain(..spec.invariants.len());
        init.extend(measure_init);
        Ok(self.spec_wrap(
            init,
            Expr {
                ty: Ty::Unit,
                kind: ExprKind::While(label, Box::new(cond), body),
            },
        ))
    }
    pub(super) fn spec_jump(
        &self,
        span: Span,
        label: &Option<ast::Ident>,
        is_break: bool,
    ) -> R<Expr> {
        if label.is_none() && self.while_conditions.last() == Some(&self.loop_exits.len()) {
            return refuse(span, "unlabeled break/continue in a while condition");
        }
        let label = label.as_ref().map(|l| l.name.clone());
        let mut checks = vec![];
        for (current, post) in self.loop_exits.iter().rev() {
            checks.extend(post.clone());
            if label.is_none() || *current == label {
                break;
            }
        }
        let kind = if is_break {
            ExprKind::Break(label)
        } else {
            ExprKind::Continue(label)
        };
        let jump = Expr {
            ty: Ty::Never,
            kind,
        };
        if checks.is_empty() {
            return Ok(jump);
        }
        Ok(Expr {
            ty: Ty::Never,
            kind: ExprKind::Block(ir::Block {
                stmts: checks,
                tail: Some(Box::new(jump)),
            }),
        })
    }
}
