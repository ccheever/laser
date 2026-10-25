use super::expr::Place;
use super::*;

impl Printer<'_, '_> {
    pub(super) fn block(&mut self, b: &Block, out: &mut Vec<String>) -> R<Bundle> {
        let mut result = vec![];
        for (index, s) in b.stmts.iter().enumerate() {
            match &s.kind {
                StmtKind::Let { pat, init, .. } => {
                    let values = self.value(init, out)?;
                    let values = self.save(values, "initializer", out);
                    self.pattern(pat, &self.expr_ty(init), &values, out)?;
                }
                StmtKind::Assign { target, op, value } => {
                    // Target/index checks precede RHS work, including record field evaluation.
                    let place = self.place(target, out)?;
                    if let Place::Memory {
                        buffer,
                        index,
                        fields,
                    } = &place
                    {
                        out.push(format!(
                            "(.checkAccess {} {} {} true {})",
                            string(buffer),
                            index.term,
                            list(fields.iter().map(|(n, _)| string(n))),
                            self.check(target.span)
                        ));
                    }
                    let prior = if op.is_some() {
                        let values = self.read_place(&place, target.span, out);
                        Some(self.save(values, "compoundPlace", out))
                    } else {
                        None
                    };
                    let values = self.value(value, out)?;
                    let values = self.save(values, "assignmentRhs", out);
                    let values = if let Some(op) = op {
                        vec![self.checked_binary(
                            *op,
                            prior.unwrap()[0].clone(),
                            values[0].clone(),
                            s.span,
                            out,
                        )?]
                    } else {
                        values
                    };
                    self.write_place(&place, &values, s.span, out);
                }
                StmtKind::Assert { cond, .. } => {
                    let condition = self.scalar(cond, out)?;
                    out.push(self.guard(&condition, cond.span, "E_ASSERT_FAILED"));
                }
                StmtKind::Expr(e) => {
                    let value = self.value(e, out)?;
                    if index + 1 == b.stmts.len() {
                        result = value;
                    }
                }
                _ => return Err(self.error(s.span, "unsupported statement")),
            }
        }
        Ok(result)
    }
    fn pattern(&mut self, p: &Pattern, t: &Ty, values: &Bundle, out: &mut Vec<String>) -> R<()> {
        match &p.kind {
            PatternKind::Binding { name, sub: None } => {
                let d = def(self.t(), p.id)
                    .or_else(|| def(self.t(), name.id))
                    .ok_or_else(|| self.error(p.span, "unresolved local"))?;
                let dst = self.bind(d, t);
                Self::copy(&dst, values, out);
            }
            PatternKind::Wild => (),
            PatternKind::Tuple(ps) => {
                let Ty::Tuple(ts) = t else {
                    return Err(self.error(p.span, "tuple pattern type"));
                };
                let mut offset = 0;
                for (p, t) in ps.iter().zip(ts) {
                    let n = fields(self.t(), t).len();
                    self.pattern(p, t, &values[offset..offset + n].to_vec(), out)?;
                    offset += n;
                }
            }
            _ => return Err(self.error(p.span, "unsupported binding pattern")),
        }
        Ok(())
    }
    pub(super) fn while_(
        &mut self,
        e: &Expr,
        cond: &Expr,
        spec: &LoopSpec,
        body: &Block,
        out: &mut Vec<String>,
    ) -> R<()> {
        let mut prep = vec![];
        let c = self.scalar(cond, &mut prep)?;
        let rank = self.annotation(spec.decreases.as_ref().unwrap())?;
        let mut clauses = vec![];
        for inv in &spec.invariants {
            let v = self.annotation(inv)?;
            let safe = self.annotation_safety(inv)?;
            clauses.push(format!("⟨{}, {}⟩", safe.term, self.site(inv.span)));
            clauses.push(format!("⟨{}, {}⟩", v.term, self.site(inv.span)));
        }
        let safe_rank = self.annotation_safety(spec.decreases.as_ref().unwrap())?;
        let ann = format!(
            "⟨{}, {}, {}, {}, [⟨{}, {}⟩], [], []⟩",
            string(&format!("while@{}", e.span.start)),
            list(clauses),
            rank.term,
            self.site(e.span),
            safe_rank.term,
            self.site(spec.decreases.as_ref().unwrap().span)
        );
        self.increments.push(None);
        self.exit_checks.push(vec![]);
        let mut b = vec![];
        self.block(body, &mut b)?;
        self.increments.pop();
        self.exit_checks.pop();
        out.push(format!(
            "(.while {} {} {ann} {})",
            self.sequence(&prep),
            c.term,
            self.sequence(&b)
        ));
        Ok(())
    }
    pub(super) fn for_(
        &mut self,
        e: &Expr,
        p: &Pattern,
        iter: &Expr,
        spec: &LoopSpec,
        body: &Block,
        out: &mut Vec<String>,
    ) -> R<()> {
        let ExprKind::Range {
            lo,
            hi,
            inclusive: false,
        } = &iter.kind
        else {
            return Err(self.error(e.span, "range must be half-open"));
        };
        let lo = self.saved_scalar(lo, "rangeStart", out)?;
        let hi = self.saved_scalar(hi, "rangeEnd", out)?;
        self.pattern(p, &lo.ty, &vec![lo.clone()], out)?;
        let PatternKind::Binding { name, .. } = &p.kind else {
            return Err(self.error(p.span, "range requires a plain index binding"));
        };
        let d = def(self.t(), p.id)
            .or_else(|| def(self.t(), name.id))
            .unwrap();
        let index = self.bindings[&d][0].clone();
        let cursor = self.temp(index.ty.clone(), "rangeCursor");
        out.push(Self::assign(&cursor, &lo));
        let cond = binary("lt", &cursor, &hi, Ty::Bool);
        // @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — source for clauses and checked increment
        let mut checks = vec![];
        let mut clauses = vec![];
        for inv in &spec.invariants {
            for term in [self.annotation_safety(inv)?, self.annotation(inv)?] {
                let clause = format!("⟨{}, {}⟩", term.term, self.site(inv.span));
                checks.push(format!("(.invariant {clause})"));
                clauses.push(clause);
            }
        }
        let mut increment = vec![];
        let next = self.checked_binary(
            BinOp::Add,
            cursor.clone(),
            literal(1, &cursor.ty),
            e.span,
            &mut increment,
        )?;
        increment.push(Self::assign(&cursor, &next));
        let increment = self.sequence(&increment);
        self.increments.push(Some(increment.clone()));
        self.exit_checks.push(checks.clone());
        let mut b = vec![];
        self.block(body, &mut b)?;
        b.extend(checks);
        b.push(increment);
        self.increments.pop();
        self.exit_checks.pop();
        let Ty::Int(k) = cursor.ty else {
            return Err(self.error(e.span, "integer range required"));
        };
        let rank = format!(
            "(.binary .sub .unsigned {} {})",
            literal(k.range().1, &cursor.ty).term,
            cursor.term
        );
        let inv = binary("ge", &cursor, &lo, Ty::Bool);
        let (rank_checks, extra_ranks) = if let Some(rank) = &spec.decreases {
            (
                vec![format!(
                    "⟨{}, {}⟩",
                    self.annotation_safety(rank)?.term,
                    self.site(rank.span)
                )],
                vec![format!(
                    "⟨{}, {}⟩",
                    self.annotation(rank)?.term,
                    self.site(rank.span)
                )],
            )
        } else {
            (vec![], vec![])
        };
        let ann = format!(
            "⟨{}, [⟨{}, {}⟩], {}, {}, {}, {}, {}⟩",
            string(&format!("range@{}", e.span.start)),
            inv.term,
            self.site(e.span),
            rank,
            self.site(e.span),
            list(rank_checks),
            list(extra_ranks),
            list(clauses)
        );
        let prep = Self::assign(&index, &cursor);
        out.push(format!(
            "(.while {prep} {} {ann} {})",
            cond.term,
            self.sequence(&b)
        ));
        Ok(())
    }
    /// Annotation terms contain no preparation, effects, calls, or hidden memory access.
    fn annotation(&self, e: &Expr) -> R<Scalar> {
        let t = self.expr_ty(e);
        Ok(match &e.kind {
            ExprKind::Lit(Lit::Int(n)) => literal(*n as i128, &t),
            ExprKind::Lit(Lit::Bool(b)) => boolean(*b),
            ExprKind::Path(p) => {
                let d = def(self.t(), e.id)
                    .or_else(|| def(self.t(), p.id))
                    .ok_or_else(|| self.error(e.span, "annotation binding missing"))?;
                self.bindings
                    .get(&d)
                    .filter(|v| v.len() == 1)
                    .map(|v| v[0].clone())
                    .ok_or_else(|| self.error(e.span, "annotation scalar missing"))?
            }
            ExprKind::Field { base, name } => {
                let ExprKind::Path(p) = &base.kind else {
                    return Err(self.error(e.span, "annotation needs a scalar root field"));
                };
                let d = def(self.t(), base.id)
                    .or_else(|| def(self.t(), p.id))
                    .unwrap();
                let i = fields(self.t(), &self.expr_ty(base))
                    .iter()
                    .position(|(n, _)| n == &format!(".{}", name.name))
                    .unwrap();
                self.bindings[&d][i].clone()
            }
            ExprKind::MethodCall { receiver, .. }
                if self.t().methods.get(&e.id).is_some_and(|r| {
                    matches!(
                        self.t().def(r.fn_def).builtin.as_deref(),
                        Some("list.len" | "view.len")
                    )
                }) =>
            {
                Scalar {
                    term: format!("(.len {})", string(&self.buffer_name(receiver)?)),
                    ty: t,
                }
            }
            ExprKind::Unary { op, expr } => {
                let v = self.annotation(expr)?;
                Scalar {
                    term: match op {
                        UnOp::Not if t == Ty::Bool => format!("(.boolNot {})", v.term),
                        UnOp::Not => not(&v).term,
                        UnOp::Neg => format!("(.unary .neg {} {})", signed(&v.ty), v.term),
                    },
                    ty: t,
                }
            }
            ExprKind::Binary { op, lhs, rhs } => {
                let a = self.annotation(lhs)?;
                let b = self.annotation(rhs)?;
                match op {
                    BinOp::And | BinOp::Or => Scalar {
                        term: format!(
                            "(.{} {} {})",
                            if *op == BinOp::And {
                                "andThen"
                            } else {
                                "orElse"
                            },
                            a.term,
                            b.term
                        ),
                        ty: Ty::Bool,
                    },
                    _ => binary(numeric::op(*op), &a, &b, t),
                }
            }
            ExprKind::Cast { expr, .. } => {
                let v = self.annotation(expr)?;
                let Ty::Int(k) = t else {
                    return Err(self.error(e.span, "noninteger annotation cast"));
                };
                Scalar {
                    term: format!("(.cast {} {} {})", width(k), signed(&v.ty), v.term),
                    ty: Ty::Int(k),
                }
            }
            _ => {
                return Err(Diagnostic::error(
                    "E_FRAGMENT_BOUND",
                    e.span,
                    "loop clauses require pure scalar expressions with len; rewrite memory reads/calls as explicit scalar loop state",
                ));
            }
        })
    }

    fn annotation_safety(&self, e: &Expr) -> R<Scalar> {
        let and = |a: Scalar, b: Scalar| Scalar {
            term: format!("(.andThen {} {})", a.term, b.term),
            ty: Ty::Bool,
        };
        Ok(match &e.kind {
            ExprKind::Binary { op, lhs, rhs } => {
                let left_safe = self.annotation_safety(lhs)?;
                let right_safe = self.annotation_safety(rhs)?;
                let a = self.annotation(lhs)?;
                let b = self.annotation(rhs)?;
                if matches!(op, BinOp::And | BinOp::Or) {
                    let condition = if *op == BinOp::And {
                        format!("(.boolNot {})", a.term)
                    } else {
                        a.term
                    };
                    and(
                        left_safe,
                        Scalar {
                            term: format!("(.orElse {condition} {})", right_safe.term),
                            ty: Ty::Bool,
                        },
                    )
                } else {
                    let operands = and(left_safe, right_safe);
                    if matches!(
                        op,
                        BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge
                    ) {
                        operands
                    } else {
                        let Ty::Int(k) = a.ty else {
                            return Err(self.error(e.span, "annotation arithmetic type"));
                        };
                        let (lo, hi) = k.range();
                        let check = if matches!(op, BinOp::BitAnd | BinOp::BitOr | BinOp::BitXor) {
                            format!(
                                "(.inRange {} {} ({lo}) ({hi}))",
                                signed(&a.ty),
                                self.annotation(e)?.term
                            )
                        } else {
                            format!(
                                "(.safe .{} {} {} {} ({lo}) ({hi}))",
                                numeric::op(*op),
                                signed(&a.ty),
                                a.term,
                                b.term
                            )
                        };
                        let mut safe = and(
                            operands,
                            Scalar {
                                term: check,
                                ty: Ty::Bool,
                            },
                        );
                        if matches!(op, BinOp::Shl | BinOp::Shr) {
                            let bits = match k {
                                IntKind::I53 => 54,
                                IntKind::Size => 53,
                                _ => (bytes(&a.ty) * 8) as i128,
                            };
                            safe = and(
                                safe,
                                Scalar {
                                    term: format!(
                                        "(.inRange {} {} 0 {})",
                                        signed(&b.ty),
                                        b.term,
                                        bits - 1
                                    ),
                                    ty: Ty::Bool,
                                },
                            );
                        }
                        safe
                    }
                }
            }
            ExprKind::Unary { op, expr } => {
                let operand = self.annotation_safety(expr)?;
                if matches!(expr.kind, ExprKind::Lit(Lit::Int(_))) && *op == UnOp::Neg {
                    boolean(true)
                } else if let Ty::Int(k) = self.expr_ty(e) {
                    let (lo, hi) = k.range();
                    let v = self.annotation(expr)?;
                    let condition = if *op == UnOp::Neg {
                        format!(
                            "(.safe .sub {} {} {} ({lo}) ({hi}))",
                            signed(&v.ty),
                            literal(0, &v.ty).term,
                            v.term
                        )
                    } else {
                        format!(
                            "(.inRange {} {} ({lo}) ({hi}))",
                            signed(&v.ty),
                            self.annotation(e)?.term
                        )
                    };
                    and(
                        operand,
                        Scalar {
                            term: condition,
                            ty: Ty::Bool,
                        },
                    )
                } else {
                    operand
                }
            }
            ExprKind::Cast { expr, .. } => {
                let operand = self.annotation_safety(expr)?;
                let v = self.annotation(expr)?;
                let Ty::Int(k) = self.expr_ty(e) else {
                    return Err(self.error(e.span, "annotation cast type"));
                };
                let (lo, hi) = k.range();
                and(
                    operand,
                    Scalar {
                        term: format!("(.inRange {} {} ({lo}) ({hi}))", signed(&v.ty), v.term),
                        ty: Ty::Bool,
                    },
                )
            }
            _ => {
                self.annotation(e)?;
                boolean(true)
            }
        })
    }
}
