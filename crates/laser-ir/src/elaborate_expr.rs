//! Expression, call, and contract lowering for Laser v2 ANF `TypedIR`.
//!
//! Split from `elaborate.rs` to stay cleanly under the 1,500-line file cap (`rules/RULES.md`).

use std::collections::BTreeMap;

use laser_syntax::{BinOp, Expr, ParamMode, Pattern, Span, UnaryOp};

use crate::elaborate::{Elaborator, FnElab};
use crate::ir::*;
use crate::types::*;

impl<'a> Elaborator<'a> {
    /// Evaluate a compile-time `const` initializer (`LLP 0015.000 §1`): strictly scalar literals,
    /// unary/binary ops over prior `const`s, and immutable ROM byte-string literals!
    pub(crate) fn eval_const_expr(&mut self, expr: &Expr, expected_ty: Ty) -> Option<ConstVal> {
        match expr {
            Expr::ByteStr(bs, _) => Some(ConstVal::RomBytes(bs.clone())),
            Expr::Bool(b, _) => Some(ConstVal::Bool(*b)),
            Expr::Byte(b, _) => Some(ConstVal::Byte(*b)),
            Expr::Int(n, _) => Some(ConstVal::Int(mask_const_int(*n, expected_ty))),
            Expr::Paren(inner, _) => self.eval_const_expr(inner, expected_ty),
            Expr::Ident(name, _) => {
                if let Some((_, _, val, _)) = self.const_by_name.get(name) {
                    self.used_imports.insert(name.clone());
                    Some(val.clone())
                } else {
                    None
                }
            }
            Expr::Unary { op, expr: inner, .. } => {
                let v = self.eval_const_expr(inner, expected_ty)?;
                match (op, v) {
                    (UnaryOp::Not, ConstVal::Bool(b)) => Some(ConstVal::Bool(!b)),
                    (UnaryOp::Neg, ConstVal::Int(n)) => Some(ConstVal::Int(mask_const_int(-n, expected_ty))),
                    (UnaryOp::BitNot, ConstVal::Int(n)) => Some(ConstVal::Int(mask_const_int(!n, expected_ty))),
                    (UnaryOp::BitNot, ConstVal::Byte(b)) => Some(ConstVal::Byte(!b)),
                    _ => None,
                }
            }
            Expr::Binary { op, lhs, rhs, span } => {
                if *op == BinOp::Shr
                    && matches!(expected_ty, Ty::Scalar(ScalarTy::I32 | ScalarTy::I64))
                {
                    self.err(
                        "LSR0117",
                        *span,
                        "`>>` is unsigned logical right shift and is forbidden on signed integers (`i32`/`i64`)",
                        Some("Use `shr_arith(x, sh)` for signed arithmetic right shift, or `as_u32(x) >> sh` / `as_u64(x) >> sh` for logical shift.".into()),
                    );
                    return None;
                }
                let lv = self.eval_const_expr(lhs, expected_ty)?;
                let rv = self.eval_const_expr(rhs, expected_ty)?;
                match (lv, rv) {
                    (ConstVal::Int(a), ConstVal::Int(b)) => {
                        let res = match op {
                            BinOp::Add | BinOp::WrapAdd => a.wrapping_add(b),
                            BinOp::Sub | BinOp::WrapSub => a.wrapping_sub(b),
                            BinOp::Mul | BinOp::WrapMul => a.wrapping_mul(b),
                            BinOp::Div if b != 0 => a / b,
                            BinOp::Rem if b != 0 => a % b,
                            BinOp::BitAnd => a & b,
                            BinOp::BitOr => a | b,
                            BinOp::BitXor => a ^ b,
                            BinOp::Shl => a << (b as u32 & 63),
                            BinOp::Shr => ((a as u64) >> (b as u32 & 63)) as i128,
                            _ => return None,
                        };
                        Some(ConstVal::Int(mask_const_int(res, expected_ty)))
                    }
                    (ConstVal::Bool(a), ConstVal::Bool(b)) => match op {
                        BinOp::And => Some(ConstVal::Bool(a && b)),
                        BinOp::Or => Some(ConstVal::Bool(a || b)),
                        _ => None,
                    },
                    _ => None,
                }
            }
            _ => None,
        }
    }
}

fn mask_const_int(n: i128, ty: Ty) -> i128 {
    match ty {
        Ty::Scalar(ScalarTy::U8) => (n as u8) as i128,
        Ty::Scalar(ScalarTy::U32) => (n as u32) as i128,
        Ty::Scalar(ScalarTy::I32) => (n as i32) as i128,
        Ty::Scalar(ScalarTy::U64 | ScalarTy::Usize) => (n as u64) as i128,
        Ty::Scalar(ScalarTy::I64) => (n as i64) as i128,
        _ => n,
    }
}

fn magnitude(expr: &Expr) -> Option<i128> {
    match expr {
        Expr::Int(n, _) => Some(*n),
        Expr::Paren(inner, _) => magnitude(inner),
        _ => None,
    }
}

// Only a literal, optionally negated or complemented, can be lowered
// after its peer. A named constant already has an integer type.
fn literal_operand(expr: &Expr) -> bool {
    match expr {
        Expr::Int(..) => true,
        Expr::Paren(inner, _) => literal_operand(inner),
        Expr::Unary {
            op: UnaryOp::Neg | UnaryOp::BitNot,
            expr,
            ..
        } => magnitude(expr).is_some(),
        _ => false,
    }
}

impl<'a, 'b> FnElab<'a, 'b> {
    // @ref LLP 0034.007#mixed-integer-widths — Pilot truncates at the IR
    // result width, while C promotes the operands of a nested bitwise op.
    // Choose one width before verification, including in contract clauses.
    fn binary_operands(
        &mut self,
        op: BinOp,
        lhs: &Expr,
        rhs: &Expr,
        expected: Option<Ty>,
        mut lower: impl FnMut(&mut Self, &Expr, Option<Ty>) -> PureExpr,
    ) -> (PureExpr, PureExpr) {
        let shift = matches!(op, BinOp::Shl | BinOp::Shr);
        let (l, r) = if !shift && expected.is_none() && literal_operand(lhs) {
            let r = lower(self, rhs, None);
            let l = lower(self, lhs, Some(r.ty()));
            (l, r)
        } else {
            let l = lower(self, lhs, expected);
            let r = lower(self, rhs, Some(l.ty()));
            (l, r)
        };
        if !shift && l.ty().is_int() && r.ty().is_int() && l.ty() != r.ty() {
            let defs = self.elab.type_defs();
            let message = format!(
                "binary operands have different integer types: `{}` and `{}`",
                defs.spelling(l.ty()),
                defs.spelling(r.ty()),
            );
            self.elab.err("LSR0105", rhs.span(), message,
                Some("Use a typed constant or explicitly convert the operands to the same integer type."));
        }
        (l, r)
    }

    pub(crate) fn check_scalar_operands(&mut self, span: Span, operands: &[Ty]) {
        if operands.iter().any(|ty| matches!(ty, Ty::Sum(_))) {
            self.elab.err("LSR0105", span, "a sum cannot be used as a scalar",
                Some("Use match to handle each variant.".into()));
        }
    }

    pub(crate) fn collect_int_pat_values(&mut self, pat: &Pattern, out: &mut Vec<i128>) {
        match pat {
            Pattern::Int(n, _) => out.push(*n),
            Pattern::ConstIdent(name, sp) => {
                if let Some((_, _, ConstVal::Int(n), _)) = self.elab.const_by_name.get(name) {
                    let v = *n;
                    self.elab.used_imports.insert(name.clone());
                    out.push(v);
                } else if let Some((_, _, ConstVal::Byte(b), _)) = self.elab.const_by_name.get(name) {
                    let v = *b as i128;
                    self.elab.used_imports.insert(name.clone());
                    out.push(v);
                } else {
                    self.elab.err(
                        "LSR0102",
                        *sp,
                        format!("unknown integer constant `{name}` in `match` pattern"),
                        None,
                    );
                }
            }
            Pattern::Or(alts, _) => {
                for a in alts {
                    self.collect_int_pat_values(a, out);
                }
            }
            _ => {}
        }
    }
    // @ref LLP 0034.007#short-circuit-guards — a nested call argument can
    // contain a short circuit too. Keep every statement needed by its right
    // operand inside the selected branch, including other conditional calls.
    fn lower_logical(
        &mut self,
        op: BinOp,
        lhs: &Expr,
        rhs: &Expr,
        span: Span,
        out: &mut Vec<IrStmt>,
    ) -> PureExpr {
        let ty = Ty::Scalar(ScalarTy::Bool);
        let lhs = self.lower_condition(lhs, out);
        let start = out.len();
        let rhs = self.lower_condition(rhs, out);
        if out.len() == start {
            // A pure expression already short-circuits in Pilot and native code.
            return PureExpr::Binary {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
                ty,
                unchecked: false,
                site_id: 0,
                span,
            };
        }
        let mut eval = out.split_off(start);
        let dst = self.fresh_tmp(ty, span);
        self.locals[dst.0 as usize].is_mut = true;
        let is_or = op == BinOp::Or;
        out.push(IrStmt::Let { dst, value: PureExpr::Bool(is_or, span), span });
        eval.push(IrStmt::Assign { dst, value: rhs, span });
        let (then_body, else_body) = if is_or { (vec![], eval) } else { (eval, vec![]) };
        out.push(IrStmt::If { cond: lhs, then_body, else_body, span });
        PureExpr::Local(dst, ty, span)
    }

    pub(crate) fn lower_condition(&mut self, cond: &Expr, out: &mut Vec<IrStmt>) -> PureExpr {
        let ty = Ty::Scalar(ScalarTy::Bool);
        let expr = self.lower_expr_to_pure(cond, Some(ty), out);
        self.check_type(expr, ty)
    }

    /// Lower an arbitrary AST expression into ANF: effectful sub-operations emit statements into
    /// `out` and return a pure `PureExpr::Local(tmp)` referencing the result.
    pub(crate) fn lower_expr_to_pure(
        &mut self,
        expr: &Expr,
        expected: Option<Ty>,
        out: &mut Vec<IrStmt>,
    ) -> PureExpr {
        match expr {
            Expr::Int(v, sp) => {
                let ty = match expected {
                    Some(t) if t.is_int() => t,
                    _ => Ty::Scalar(ScalarTy::U32),
                };
                if let Ty::Scalar(s) = ty {
                    if let Some((min, max)) = s.bounds() {
                        if !(min..=max).contains(v) {
                            self.elab.err(
                                "LSR0105",
                                *sp,
                                format!(
                                    "integer literal {v} does not fit `{}`",
                                    self.elab.type_defs().spelling(ty)
                                ),
                                Some("Use a wider integer type or an explicit conversion."),
                            );
                        }
                    }
                }
                PureExpr::Int(*v, ty, *sp)
            }
            Expr::Float(v, sp) => {
                // @ref LLP 0038.002#widening — a contextual f32 literal
                // must acquire its input precision before a pure conversion.
                if expected == Some(Ty::Scalar(ScalarTy::F32)) {
                    if !v.is_finite() || v.abs() > f64::from(f32::MAX) {
                        self.elab.err(
                            "LSR0105",
                            *sp,
                            format!("float literal {v} does not fit `f32`"),
                            Some("Use an f64 input or a smaller magnitude."),
                        );
                    }
                    PureExpr::Float(f64::from(*v as f32), Ty::Scalar(ScalarTy::F32), *sp)
                } else {
                    PureExpr::Float(*v, Ty::Scalar(ScalarTy::F64), *sp)
                }
            }
            Expr::Bool(b, sp) => PureExpr::Bool(*b, *sp),
            Expr::Byte(b, sp) => PureExpr::Byte(*b, *sp),
            Expr::ByteStr(bs, sp) => PureExpr::ByteStr(bs.clone(), *sp),
            Expr::Str(s, sp) => PureExpr::ByteStr(s.as_bytes().to_vec(), *sp),
            Expr::Paren(inner, _) => self.lower_expr_to_pure(inner, expected, out),
            Expr::Ident(name, sp) => {
                if let Some(lid) = self.lookup(name) {
                    PureExpr::Local(lid, self.locals[lid.0 as usize].ty, *sp)
                } else if let Some((def_mod, cty, cval, is_ext)) = self.elab.const_by_name.get(name).cloned() {
                    // Fold scalar `const` directly into a `TypedIR` immediate (`LLP 0015.000 §1`,
                    // Grok Pass 2 #2) so Tier-1 Octagons see the exact same singleton point as raw literals!
                    self.elab.used_imports.insert(name.clone());
                    match cval {
                        ConstVal::Int(n) => {
                            let ty = match expected {
                                Some(t) if t.is_int() && cty == Ty::Hole => t,
                                _ => cty,
                            };
                            PureExpr::Int(n, ty, *sp)
                        }
                        ConstVal::Bool(b) => PureExpr::Bool(b, *sp),
                        ConstVal::Byte(b) => PureExpr::Byte(b, *sp),
                        ConstVal::RomBytes(bs) => {
                            let rom_len = bs.len() as u32;
                            PureExpr::RomRef {
                                defining_mod: def_mod,
                                name: name.clone(),
                                len: rom_len,
                                is_extern: is_ext,
                                span: *sp,
                            }
                        }
                    }
                } else {
                    self.elab.err("LSR0102", *sp, format!("unknown identifier `{name}`"), None);
                    PureExpr::Hole {
                        expected: expected.unwrap_or(Ty::Hole),
                        span: *sp,
                    }
                }
            }
            Expr::Unary { op, expr, span } => {
                // A signed minimum fits even though its positive magnitude
                // cannot be an intermediate value of the same type.
                if let (UnaryOp::Neg, Some(Ty::Scalar(s))) = (op, expected) {
                    if let Some((min, _)) = s.bounds() {
                        if min < 0 && magnitude(expr) == Some(-min) {
                            return PureExpr::Int(min, Ty::Scalar(s), *span);
                        }
                    }
                }
                let inner = self.lower_expr_to_pure(expr, expected, out);
                let inner = if *op == UnaryOp::Not {
                    self.check_type(inner, Ty::Scalar(ScalarTy::Bool))
                } else {
                    inner
                };
                self.check_scalar_operands(*span, &[inner.ty()]);
                let ty = match op {
                    UnaryOp::Not => Ty::Scalar(ScalarTy::Bool),
                    UnaryOp::Neg | UnaryOp::BitNot => inner.ty(),
                };
                PureExpr::Unary {
                    op: *op,
                    expr: Box::new(inner),
                    ty,
                    unchecked: false,
                    site_id: 0,
                    span: *span,
                }
            }
            Expr::Binary { op: op @ (BinOp::And | BinOp::Or), lhs, rhs, span } => {
                self.lower_logical(*op, lhs, rhs, *span, out)
            }
            Expr::Binary { op, lhs, rhs, span } => {
                let is_cmp = matches!(
                    op,
                    BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge
                );
                let op_exp = if is_cmp { None } else { expected };
                let (l, r) = self.binary_operands(*op, lhs, rhs, op_exp, |this, e, ty| {
                    this.lower_expr_to_pure(e, ty, out)
                });
                self.check_scalar_operands(*span, &[l.ty(), r.ty()]);
                if *op == BinOp::Shr && matches!(l.ty(), Ty::Scalar(ScalarTy::I32 | ScalarTy::I64)) {
                    self.elab.err(
                        "LSR0117",
                        *span,
                        "`>>` is unsigned logical right shift and is forbidden on signed integers (`i32`/`i64`)",
                        Some("Use `shr_arith(x, sh)` for signed arithmetic right shift, or `as_u32(x) >> sh` / `as_u64(x) >> sh` for logical shift.".into()),
                    );
                }
                let ty = if is_cmp {
                    Ty::Scalar(ScalarTy::Bool)
                } else {
                    l.ty()
                };
                PureExpr::Binary {
                    op: *op,
                    lhs: Box::new(l),
                    rhs: Box::new(r),
                    ty,
                    unchecked: false,
                    site_id: 0,
                    span: *span,
                }
            }
            Expr::Field { base, field, span } => {
                // Check unit sum variant `SumName.Variant`!
                if let Expr::Ident(sname, _) = base.as_ref() {
                    if let Some(&sid) = self.elab.sum_by_name.get(sname) {
                        if let Some((tag, arity)) = self.elab.sums[sid.0 as usize]
                            .variants
                            .iter()
                            .find(|v| v.name == *field)
                            .map(|v| (v.tag, v.fields.len()))
                        {
                            if arity != 0 {
                                self.elab.err(
                                    "LSR0106",
                                    *span,
                                    format!(
                                        "variant `{sname}.{field}` expects {arity} argument(s)"
                                    ),
                                    None,
                                );
                            }
                            return PureExpr::SumLit {
                                sum: sid,
                                variant: tag,
                                fields: Vec::new(),
                                span: *span,
                            };
                        }
                    }
                }
                let b = self.lower_expr_to_pure(base, None, out);
                match b.ty() {
                    Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_) if field == "len" => {
                        if let PureExpr::Local(lid, _, _) = b {
                            PureExpr::SliceLen { slice: lid, span: *span }
                        } else if let PureExpr::RomRef { len, .. } = b {
                            PureExpr::Int(len as i128, Ty::Scalar(ScalarTy::U32), *span)
                        } else {
                            PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span: *span }
                        }
                    }
                    Ty::FixedArray { len, .. } if field == "len" => {
                        PureExpr::Int(len as i128, Ty::Scalar(ScalarTy::U32), *span)
                    }
                    Ty::FrameBuffer(_) if field == "cap" => {
                        if let PureExpr::Local(lid, _, _) = b {
                            PureExpr::SliceLen { slice: lid, span: *span }
                        } else {
                            // Keep nested `t.writer.cap` rooted through a `BuiltinCall` so Tier-0
                            // `check_expr_reads` checks liveness of `t` (preventing silent `Ty::Hole`
                            // bypass of use-after-move on nested owned fields!).
                            let dst = self.fresh_tmp(Ty::Scalar(ScalarTy::U32), *span);
                            out.push(IrStmt::BuiltinCall {
                                dst: Some(dst),
                                name: "__frame_cap".to_owned(),
                                args: vec![(ParamMode::In, b)],
                                on_err_drops: Vec::new(),
                                requires_unchecked: false,
                                site_id: 0,
                                span: *span,
                            });
                            PureExpr::Local(dst, Ty::Scalar(ScalarTy::U32), *span)
                        }
                    }
                    Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_)
                        if field == "len" => {
                        if let PureExpr::Local(lid, _, _) = b {
                            PureExpr::ContainerLen {
                                container: lid,
                                span: *span,
                            }
                        } else {
                            PureExpr::Hole {
                                expected: Ty::Scalar(ScalarTy::U32),
                                span: *span,
                            }
                        }
                    }
                    Ty::Record(rid) | Ty::View { target: rid, .. } => {
                        if let Some((fidx, fty)) = self.find_field(rid, field) {
                            PureExpr::FieldGet {
                                base: Box::new(b),
                                record: rid,
                                field_idx: fidx,
                                ty: fty,
                                span: *span,
                            }
                        } else {
                            self.elab.err(
                                "LSR0106",
                                *span,
                                format!("no field `{field}` on record `{}`", self.elab.records[rid.0 as usize].name),
                                None,
                            );
                            PureExpr::Hole { expected: expected.unwrap_or(Ty::Hole), span: *span }
                        }
                    }
                    _ => PureExpr::Hole {
                        expected: expected.unwrap_or(Ty::Hole),
                        span: *span,
                    },
                }
            }
            Expr::Try { expr: inner, span } => {
                self.lower_call_expr(inner, true, expected, *span, out)
            }
            Expr::Call { .. } => self.lower_call_expr(expr, false, expected, expr.span(), out),
            Expr::Hole(sp) => PureExpr::Hole {
                expected: expected.unwrap_or(Ty::Hole),
                span: *sp,
            },
            _ => PureExpr::Hole {
                expected: expected.unwrap_or(Ty::Hole),
                span: expr.span(),
            },
        }
    }

    pub(crate) fn lower_contract_expr(&mut self, expr: &Expr, allow_result: bool) -> PureExpr {
        match expr {
            Expr::Ident(name, sp) if allow_result && name == "result" => {
                PureExpr::ResultVal(self.ret_ty, *sp)
            }
            Expr::Ident(name, sp) => {
                if let Some(lid) = self.lookup(name) {
                    PureExpr::Local(lid, self.locals[lid.0 as usize].ty, *sp)
                } else if let Some((_, cty, ConstVal::Int(n), _)) = self.elab.const_by_name.get(name) {
                    let ty = *cty;
                    let v = *n;
                    self.elab.used_imports.insert(name.clone());
                    PureExpr::Int(v, ty, *sp)
                } else if let Some((_, _, ConstVal::Bool(b), _)) = self.elab.const_by_name.get(name) {
                    let v = *b;
                    self.elab.used_imports.insert(name.clone());
                    PureExpr::Bool(v, *sp)
                } else {
                    // Quantified `forall` index var or `when` pattern binding: carry symbol bytes
                    // so the BMS linter can check arithmetic on quantified variables cleanly.
                    PureExpr::ByteStr(name.as_bytes().to_vec(), *sp)
                }
            }
            Expr::WhenIs {
                scrutinee,
                pattern,
                body,
                span,
            } => {
                let sc = self.lower_contract_expr(scrutinee, allow_result);
                let sid = match sc.ty() {
                    Ty::Sum(s) => s,
                    _ => SumId(0),
                };
                let (vtag, bindings) = match pattern {
                    Pattern::Variant { variant, bindings, .. } => {
                        let vdef = self.elab.sums.get(sid.0 as usize).and_then(|s| {
                            s.variants.iter().find(|v| v.name == *variant)
                        });
                        let tag = vdef.map(|v| v.tag).unwrap_or(0);
                        let bs = bindings
                            .iter()
                            .enumerate()
                            .map(|(i, b)| {
                                let t = vdef
                                    .and_then(|v| v.fields.get(i))
                                    .map(|(_, t)| *t)
                                    .unwrap_or(Ty::Hole);
                                (b.clone(), t)
                            })
                            .collect();
                        (tag, bs)
                    }
                    _ => (0, Vec::new()),
                };
                self.scopes.push(BTreeMap::new());
                for (bname, bty) in &bindings {
                    self.alloc_local(bname.clone(), *bty, false, false, false, ParamMode::In, *span);
                }
                let b = self.lower_contract_expr(body, allow_result);
                self.scopes.pop();
                PureExpr::WhenIs {
                    scrutinee: Box::new(sc),
                    sum: sid,
                    variant: vtag,
                    bindings,
                    body: Box::new(b),
                    span: *span,
                }
            }
            Expr::Forall {
                vars,
                guard,
                body,
                span,
            } => {
                let g = self.lower_contract_expr(guard, allow_result);
                let b = self.lower_contract_expr(body, allow_result);
                PureExpr::Forall {
                    vars: vars.clone(),
                    guard: Box::new(g),
                    body: Box::new(b),
                    span: *span,
                }
            }
            Expr::Paren(inner, _) => self.lower_contract_expr(inner, allow_result),
            Expr::Binary { op, lhs, rhs, span } => {
                let (l, r) = self.binary_operands(*op, lhs, rhs, None, |this, e, ty| {
                    if literal_operand(e) {
                        this.lower_expr_to_pure(e, ty, &mut Vec::new())
                    } else {
                        this.lower_contract_expr(e, allow_result)
                    }
                });
                self.check_scalar_operands(*span, &[l.ty(), r.ty()]);
                if *op == BinOp::Shr && matches!(l.ty(), Ty::Scalar(ScalarTy::I32 | ScalarTy::I64)) {
                    self.elab.err(
                        "LSR0117",
                        *span,
                        "`>>` is unsigned logical right shift and is forbidden on signed integers (`i32`/`i64`)",
                        Some("Use `shr_arith(x, sh)` for signed arithmetic right shift, or `as_u32(x) >> sh` / `as_u64(x) >> sh` for logical shift.".into()),
                    );
                }
                let ty = match op {
                    BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::And | BinOp::Or => {
                        Ty::Scalar(ScalarTy::Bool)
                    }
                    _ => l.ty(),
                };
                PureExpr::Binary {
                    op: *op,
                    lhs: Box::new(l),
                    rhs: Box::new(r),
                    ty,
                    unchecked: false,
                    site_id: 0,
                    span: *span,
                }
            }
            Expr::Unary { op, expr, span } => {
                let e = self.lower_contract_expr(expr, allow_result);
                let ty = if *op == UnaryOp::Not {
                    Ty::Scalar(ScalarTy::Bool)
                } else {
                    e.ty()
                };
                PureExpr::Unary {
                    op: *op,
                    expr: Box::new(e),
                    ty,
                    unchecked: false,
                    site_id: 0,
                    span: *span,
                }
            }
            Expr::Call { callee, args, span } => {
                // Allow pure `a.at(i)` reads in `forall` contracts while preserving BMS structure.
                let mut dummy = Vec::new();
                if let Expr::Field { field, .. } = callee.as_ref() {
                    if field == "at" {
                        if let Some(a0) = args.first() {
                            return self.lower_contract_expr(&a0.value, allow_result);
                        }
                    }
                }
                self.lower_expr_to_pure(expr, None, &mut dummy)
                    .into_span_fallback(*span)
            }
            _ => {
                let mut dummy = Vec::new();
                self.lower_expr_to_pure(expr, None, &mut dummy)
            }
        }
    }
}

trait PureSpanExt {
    fn into_span_fallback(self, _sp: Span) -> Self;
}

impl PureSpanExt for PureExpr {
    fn into_span_fallback(self, _sp: Span) -> Self {
        self
    }
}
