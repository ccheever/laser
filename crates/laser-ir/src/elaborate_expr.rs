//! Expression, call, and contract lowering for Laser v2 ANF `TypedIR`.
//!
//! Split from `elaborate.rs` to stay cleanly under the 1,500-line file cap (`rules/RULES.md`).

use std::collections::BTreeMap;

use laser_syntax::{BinOp, Expr, ParamMode, Pattern, Span, UnaryOp};

use crate::elaborate::FnElab;
use crate::ir::*;
use crate::types::*;

use crate::constants::magnitude;

// Only a literal, optionally negated or complemented, can be lowered
// after its peer. A named constant already has a declared width.
// @ref LLP 0041#exact3-correctness-reports — in a comparison there is
// no outer expected width. A left literal takes it from its typed peer.
fn literal_operand(expr: &Expr) -> bool {
    match expr {
        Expr::Int(..) | Expr::Float(..) => true,
        Expr::Paren(inner, _) => literal_operand(inner),
        Expr::Unary { op: UnaryOp::Neg, expr, .. } if matches!(**expr, Expr::Float(..)) => true,
        Expr::Unary {
            op: UnaryOp::Neg | UnaryOp::BitNot,
            expr,
            ..
        } => magnitude(expr).is_some(),
        _ => false,
    }
}

impl<'a, 'b> FnElab<'a, 'b> {
    // @ref LLP 0043.007#bounded-trial — remove the outer shift's
    // context only for a previously mismatched arithmetic pair. The
    // ordinary rule then types the literal from its peer, once.
    fn count_has_integer_peer(&self, expr: &Expr, outer: Ty) -> bool {
        fn bare(mut e: &Expr) -> &Expr {
            while let Expr::Paren(inner, _) = e {
                e = inner;
            }
            e
        }
        if !self.elab.k_imports || !outer.is_int() || outer.is_size() {
            return false;
        }
        let Expr::Binary {
            op:
                BinOp::Add
                | BinOp::Sub
                | BinOp::Mul
                | BinOp::Div
                | BinOp::Rem
                | BinOp::WrapAdd
                | BinOp::WrapSub
                | BinOp::WrapMul,
            lhs,
            rhs,
            ..
        } = bare(expr)
        else {
            return false;
        };
        let (Expr::Int(..), Expr::Ident(name, _)) = (bare(lhs), bare(rhs)) else {
            return false;
        };
        let peer = match self.binding(name) {
            Some(local) => local.map(|id| self.locals[id.0 as usize].ty),
            None => self.elab.const_by_name.get(name).map(|def| def.1),
        };
        peer.is_some_and(|ty| ty != outer && ty.is_int() && !ty.is_size())
    }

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
            let count = shift
                && (l.ty().is_size()
                    || matches!(rhs, Expr::Ident(..))
                    || self.count_has_integer_peer(rhs, l.ty()))
                && !literal_operand(rhs);
            let r = lower(self, rhs, (!count).then_some(l.ty()));
            (l, r)
        };
        if shift && (l.ty().is_size() || r.ty().is_size()) && !(l.ty().is_int() && r.ty().is_int()) {
            self.elab.err("LSR0105", rhs.span(), "a shift needs integer operands", None);
        }
        if !shift && l.ty() != r.ty() && ((l.ty().is_int() && r.ty().is_int()) || l.ty().is_size() || r.ty().is_size()) {
            let defs = self.elab.type_defs();
            let message = format!(
                "binary operands have different integer types: `{}` and `{}`",
                defs.spelling(l.ty()),
                defs.spelling(r.ty()),
            );
            self.elab.err("LSR0105", rhs.span(), message,
                Some("Use a typed constant or explicitly convert the operands to the same integer type."));
        }
        if !(l.ty().is_int() && r.ty().is_int()) && !l.ty().is_size() && !r.ty().is_size() {
            self.check_k_operator(op, l.ty(), r.ty(), rhs.span());
        }
        (l, r)
    }

    // @ref LLP 0041#scalar-operators — do not let C's conversions pick
    // a different operation from the one Pilot and the verifier see.
    pub(crate) fn check_k_operator(&mut self, op: BinOp, l: Ty, r: Ty, span: Span) {
        use BinOp::*;
        if !self.elab.k_imports
            || matches!(l, Ty::Hole | Ty::Sum(_))
            || matches!(r, Ty::Hole | Ty::Sum(_))
        {
            return;
        }
        let valid = match (l, r) {
            (a, b) if a.is_int() && b.is_int() => !matches!(op, And | Or),
            (Ty::Scalar(ScalarTy::Bool), t) if l == t => {
                matches!(op, And | Or | BitAnd | BitOr | BitXor | Eq | Ne)
            }
            (Ty::Scalar(ScalarTy::F32 | ScalarTy::F64), t) if l == t => {
                matches!(op, Add | Sub | Mul | Div | Eq | Ne | Lt | Le | Gt | Ge)
            }
            _ => false,
        };
        if !valid {
            let defs = self.elab.type_defs();
            self.elab.err(
                "LSR0105",
                span,
                format!(
                    "operator {op:?} cannot combine `{}` and `{}`",
                    defs.spelling(l),
                    defs.spelling(r)
                ),
                None,
            );
        }
    }

    fn unary(&mut self, op: UnaryOp, inner: PureExpr, span: Span) -> PureExpr {
        let ty = inner.ty();
        if ty.is_size() && op != UnaryOp::BitNot {
            self.elab.err("LSR0105", span, "cannot negate a size", None);
        } else if self.elab.k_imports && ty != Ty::Hole {
            match op {
                // Use the existing checked subtraction site, trace and
                // Lean rule for unsigned negation, including predicates.
                UnaryOp::Neg
                    if matches!(ty, Ty::Scalar(ScalarTy::U8 | ScalarTy::U32 | ScalarTy::U64)) =>
                {
                    if let PureExpr::Int(n, ..) = inner {
                        if n != 0 {
                            self.elab.err(
                                "LSR0105",
                                span,
                                format!(
                                    "integer literal -{n} does not fit `{}`",
                                    self.elab.type_defs().spelling(ty)
                                ),
                                Some("Use a signed type or an explicit wrapping subtraction."),
                            );
                        }
                    }
                    return PureExpr::Binary {
                        op: BinOp::Sub,
                        lhs: Box::new(PureExpr::Int(0, ty, span)),
                        rhs: Box::new(inner),
                        ty,
                        unchecked: false,
                        site_id: 0,
                        span,
                    };
                }
                UnaryOp::Not if ty == Ty::Scalar(ScalarTy::Bool) => (),
                UnaryOp::BitNot if ty.is_int() => (),
                UnaryOp::Neg
                    if matches!(
                        ty,
                        Ty::Scalar(ScalarTy::I32 | ScalarTy::I64 | ScalarTy::F32 | ScalarTy::F64)
                    ) =>
                {
                    ()
                }
                _ => self.elab.err(
                    "LSR0105",
                    span,
                    format!(
                        "operator {op:?} cannot be applied to `{}`",
                        self.elab.type_defs().spelling(ty)
                    ),
                    None,
                ),
            }
        }
        let ty = if op == UnaryOp::Not {
            Ty::Scalar(ScalarTy::Bool)
        } else {
            ty
        };
        PureExpr::Unary {
            op,
            expr: Box::new(inner),
            ty,
            unchecked: false,
            site_id: 0,
            span,
        }
    }

    pub(crate) fn check_scalar_operands(&mut self, span: Span, operands: &[Ty]) {
        if operands.iter().any(|ty| matches!(ty, Ty::Sum(_))) {
            self.elab.err("LSR0105", span, "a sum cannot be used as a scalar",
                Some("Use match to handle each variant.".into()));
        }
    }

    pub(crate) fn collect_int_pat_values(&mut self, pat: &Pattern, ty: Ty, out: &mut Vec<i128>) {
        match pat {
            Pattern::Int(n, _) => out.push(*n),
            Pattern::ConstIdent(name, sp) => {
                if let Some((_, declared, _, _)) = self.elab.const_by_name.get(name) {
                    if declared.is_size() != ty.is_size() {
                        self.elab.err("LSR0105", *sp, "cannot mix usize and fixed-width match patterns", None);
                        return;
                    }
                }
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
                    self.collect_int_pat_values(a, ty, out);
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

    pub(crate) fn direct_call(expr: &Expr) -> bool {
        matches!(expr, Expr::Call { callee, .. } if matches!(callee.as_ref(), Expr::Ident(..)))
    }

    // @ref LLP 0043.000#first-failure — consume the absence of a result
    // here. Every nested operand still has to supply a real value.
    pub(crate) fn call_result(&mut self, expr: &Expr, out: &mut Vec<IrStmt>) -> Option<PureExpr> {
        debug_assert!(self.elab.k_imports && Self::direct_call(expr));
        let value = self.lower_call_expr(expr, false, None, expr.span(), out);
        (value.ty() != Ty::Scalar(ScalarTy::Unit)).then_some(value)
    }

    // Only a receiver may refer to the backing itself. Ordinary uses,
    // including inferred copies, go through the expression check below.
    pub(crate) fn storage_receiver(&mut self, base: &Expr, out: &mut Vec<IrStmt>) -> PureExpr {
        let mut inner = base;
        while let Expr::Paren(child, _) = inner {
            inner = child;
        }
        if let Expr::Ident(name, span) = inner
            && let Some(id) = self.lookup(name)
            && let ty @ Ty::FixedRows { .. } = self.locals[id.0 as usize].ty
        {
            return PureExpr::Local(id, ty, *span);
        }
        self.lower_expr_to_pure(base, None, out)
    }

    /// Lower an arbitrary AST expression into ANF: effectful sub-operations emit statements into
    /// `out` and return a pure `PureExpr::Local(tmp)` referencing the result.
    pub(crate) fn lower_expr_to_pure(
        &mut self,
        expr: &Expr,
        expected: Option<Ty>,
        out: &mut Vec<IrStmt>,
    ) -> PureExpr {
        let value = self.lower_value(expr, expected, out);
        // @ref LLP 0041#missing-fields-and-literal-lengths — recovery holes
        // may carry the requested type but cannot be executable K values.
        if self.elab.k_imports && matches!(value, PureExpr::Hole { .. }) {
            self.elab.reject_unresolved(expr.span());
        }
        if self.elab.k_imports && value.ty() == Ty::Scalar(ScalarTy::Unit) {
            self.elab.err(
                "LSR0105",
                expr.span(),
                "a unit call produces no value",
                None,
            );
            return PureExpr::Hole {
                expected: Ty::Hole,
                span: expr.span(),
            };
        }
        // Index, length and budget lowering also goes through this path.
        // Do not let a size take a u32 slot via an implicit C conversion.
        if let Some(ty) = expected {
            if value.ty().is_size() != ty.is_size() {
                return self.check_type(value, ty);
            }
        }
        value
    }

    fn lower_value(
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
                // @ref LLP 0043.010#one-width-rule — use the same token
                // and width policy for a local, a return and a constant.
                let ty = if expected == Some(Ty::Scalar(ScalarTy::F32)) {
                    Ty::Scalar(ScalarTy::F32)
                } else {
                    Ty::Scalar(ScalarTy::F64)
                };
                let value = match crate::constants::float_literal(self.elab.src, *v, ty, *sp) {
                    Ok(ConstVal::F32(bits)) => f64::from(f32::from_bits(bits)),
                    Ok(ConstVal::F64(bits)) => f64::from_bits(bits),
                    Ok(_) => unreachable!("a floating literal only produces f32 or f64"),
                    Err(failure) => {
                        self.elab.err("LSR0105", *sp, failure.reason, None);
                        0.0
                    }
                };
                PureExpr::Float(value, ty, *sp)
            }
            Expr::Bool(b, sp) => PureExpr::Bool(*b, *sp),
            Expr::Byte(b, sp) => PureExpr::Byte(*b, *sp),
            Expr::ByteStr(bs, sp) => PureExpr::ByteStr(bs.clone(), *sp),
            Expr::Str(s, sp) => PureExpr::ByteStr(s.as_bytes().to_vec(), *sp),
            Expr::Paren(inner, _) => self.lower_expr_to_pure(inner, expected, out),
            Expr::Ident(name, sp) => {
                if let Some(binding) = self.binding(name) {
                    let Some(lid) = binding else {
                        self.elab.err(
                            "LSR0105",
                            *sp,
                            format!("cannot read `{name}`: a unit call produces no value"),
                            None,
                        );
                        return PureExpr::Hole {
                            expected: Ty::Hole,
                            span: *sp,
                        };
                    };
                    if matches!(self.locals[lid.0 as usize].ty, Ty::FixedRows { .. }) {
                        self.elab.err(
                            "LSR0105",
                            *sp,
                            "read one record or use .as_slice() on a local record array",
                            None,
                        );
                        return PureExpr::Hole {
                            expected: Ty::Hole,
                            span: *sp,
                        };
                    }
                    PureExpr::Local(lid, self.locals[lid.0 as usize].ty, *sp)
                } else if let Some((def_mod, cty, cval, is_ext)) = self.elab.const_by_name.get(name).cloned() {
                    // Fold scalar `const` directly into a `TypedIR` immediate (`LLP 0015.000 §1`,
                    // Grok Pass 2 #2) so Tier-1 Octagons see the exact same singleton point as raw literals!
                    self.elab.used_imports.insert(name.clone());
                    match cval {
                        ConstVal::Int(n) => PureExpr::Int(n, cty, *sp),
                        ConstVal::F32(_) | ConstVal::F64(_) if self.in_contract => {
                            self.elab.err("LSR0114", *sp, "floating constants are unsupported in contracts", None);
                            PureExpr::Hole { expected: cty, span: *sp }
                        }
                        ConstVal::F32(bits) => PureExpr::Float(f64::from(f32::from_bits(bits)), cty, *sp),
                        ConstVal::F64(bits) => PureExpr::Float(f64::from_bits(bits), cty, *sp),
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
                } else if let Some(&ty) = self.elab.invalid_constants.get(name) {
                    PureExpr::Hole { expected: ty, span: *sp }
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
                self.unary(*op, inner, *span)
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
                let mut boundary = out.len();
                let (mut l, r) = self.binary_operands(*op, lhs, rhs, op_exp, |this, e, ty| {
                    boundary = out.len();
                    this.lower_expr_to_pure(e, ty, out)
                });
                // The only reversed pair has a literal on the left.
                self.sequence_before([&mut l], boundary, out);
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
                let b = self.storage_receiver(base, out);
                if self.elab.k_imports
                    && field == "len"
                    && matches!(
                        b,
                        PureExpr::FieldGet {
                            ty: Ty::FixedArray { .. },
                            ..
                        }
                    )
                {
                    return self.fixed_field_access(&b, "len", &[], *span, out);
                }
                match b.ty() {
                    Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_) if field == "len" => {
                        if let PureExpr::Local(lid, _, _) = b {
                            let value = PureExpr::SliceLen {
                                slice: lid,
                                span: *span,
                            };
                            if self.elab.k_imports && self.locals[lid.0 as usize].is_temp {
                                // Materialize the length before ending a temporary view.
                                let ty = value.ty();
                                let dst = self.fresh_tmp(ty, *span);
                                out.push(IrStmt::Let {
                                    dst,
                                    value,
                                    span: *span,
                                });
                                PureExpr::Local(dst, ty, *span)
                            } else {
                                value
                            }
                        } else if let PureExpr::RomRef { len, .. } = b {
                            PureExpr::Int(len as i128, Ty::Scalar(ScalarTy::U32), *span)
                        } else if let PureExpr::ByteStr(bytes, _) = b {
                            PureExpr::Int(bytes.len() as i128, Ty::Scalar(ScalarTy::U32), *span)
                        } else {
                            PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span: *span }
                        }
                    }
                    Ty::FixedArray { len, .. } | Ty::FixedRows { len, .. } if field == "len" => {
                        PureExpr::Int(len as i128, Ty::Scalar(ScalarTy::U32), *span)
                    }
                    Ty::FrameBuffer(_) if field == "cap" => {
                        if let PureExpr::Local(lid, _, _) = b {
                            PureExpr::SliceLen { slice: lid, span: *span }
                        } else {
                            if self.elab.k_imports {
                                self.elab.err("LSR0107", *span, "nested frame capacity requires an explicit binding", None);
                                return PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span: *span };
                            }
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
                    ty => {
                        if self.elab.k_imports && ty != Ty::Hole {
                            let name = self.elab.type_defs().spelling(ty);
                            self.elab.err(
                                "LSR0106",
                                *span,
                                format!("no field `{field}` on `{name}`"),
                                None,
                            );
                        }
                        PureExpr::Hole {
                            expected: expected.unwrap_or(Ty::Hole),
                            span: *span,
                        }
                    }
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

    // @ref LLP 0041#invariants-on-dynamic-loops — every K clause
    // denotes a predicate. A decreases expression is a measure instead.
    pub(crate) fn lower_predicate(&mut self, expr: &Expr, allow_result: bool) -> PureExpr {
        let value = self.lower_contract_expr(expr, allow_result);
        if self.elab.k_imports {
            self.check_type_at(value, Ty::Scalar(ScalarTy::Bool), || {
                "contract condition".into()
            })
        } else {
            value
        }
    }

    pub(crate) fn lower_contract_expr(&mut self, expr: &Expr, allow_result: bool) -> PureExpr {
        // Contract builtins also lower arguments via ordinary expressions.
        let previous = std::mem::replace(&mut self.in_contract, true);
        let result = self.contract_expr(expr, allow_result);
        self.in_contract = previous;
        result
    }

    fn contract_expr(&mut self, expr: &Expr, allow_result: bool) -> PureExpr {
        match expr {
            Expr::Ident(name, sp) if allow_result && name == "result" => {
                PureExpr::ResultVal(self.ret_ty, *sp)
            }
            // @ref LLP 0043.043.000#length-evidence — the only numeric
            // result of a slice in a contract is its actual length.
            Expr::Field { base, field, span }
                if allow_result && field == "len"
                    && matches!(&**base, Expr::Ident(n, _) if n == "result")
                    && self.lookup("result").is_none()
                    && !self.quantified.iter().any(|n| n == "result")
                    && matches!(self.ret_ty, Ty::Slice { writable: false, .. }) =>
            {
                PureExpr::ResultVal(Ty::Scalar(ScalarTy::U32), *span)
            }
            // @ref LLP 0048.000#revision — a direct postcondition on
            // the return value. Do not rebind an existing source name.
            Expr::Field { base, field, span }
                if allow_result && self.elab.k_imports
                    && matches!(&**base, Expr::Ident(n, _) if n == "result")
                    && self.lookup("result").is_none()
                    && !self.quantified.iter().any(|n| n == "result")
                    && matches!(self.ret_ty, Ty::Record(_)) =>
            {
                let Ty::Record(record) = self.ret_ty else { unreachable!() };
                if let Some((field_idx, ty)) = self.find_field(record, field) {
                    PureExpr::FieldGet {
                        base: Box::new(PureExpr::ResultVal(self.ret_ty, *span)),
                        record, field_idx, ty, span: *span,
                    }
                } else {
                    self.elab.err("LSR0106", *span, format!("no field `{field}` on result"), None);
                    PureExpr::Hole { expected: Ty::Hole, span: *span }
                }
            }
            // Only a real quantified variable can use the symbolic
            // representation. Ordinary references need normal lookup.
            Expr::Ident(name, _) if self.elab.k_imports && !self.quantified.contains(name) => {
                self.lower_expr_to_pure(expr, None, &mut Vec::new())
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
                } else if matches!(self.elab.const_by_name.get(name),
                    Some((_, _, ConstVal::F32(_) | ConstVal::F64(_), _))) {
                    self.lower_expr_to_pure(expr, None, &mut Vec::new())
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
                // @ref LLP 0043.012.002#revision — resolve both the
                // nominal tag and the binding IDs just as in a match.
                let Ty::Sum(sid) = sc.ty() else {
                    self.elab.err("LSR0105", *span, "expected a sum in when-is", None);
                    return PureExpr::Bool(false, *span);
                };
                if !matches!(pattern, Pattern::Variant { .. }) {
                    self.elab.err("LSR0106", *span, "expected a named variant in when-is", None);
                    return PureExpr::Bool(false, *span);
                }
                self.scopes.push(BTreeMap::new());
                let (vtag, ids) = self.lower_pattern(pattern, sid, *span);
                let bindings = ids.into_iter().map(|id| (id, self.locals[id.0 as usize].ty)).collect();
                let b = self.lower_predicate(body, allow_result);
                self.scopes.pop();
                PureExpr::WhenIs {
                    scrutinee: Box::new(sc),
                    sum: sid,
                    variant: vtag.unwrap_or_default(),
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
                let outer = self.quantified.len();
                self.quantified.extend(vars.iter().cloned());
                let g = self.lower_predicate(guard, allow_result);
                let b = self.lower_predicate(body, allow_result);
                self.quantified.truncate(outer);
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
                    if matches!(op, BinOp::And | BinOp::Or) {
                        this.lower_predicate(e, allow_result)
                    } else if literal_operand(e) {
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
                let e = if *op == UnaryOp::Not {
                    self.lower_predicate(expr, allow_result)
                } else {
                    self.lower_contract_expr(expr, allow_result)
                };
                self.unary(*op, e, *span)
            }
            Expr::Call { callee, args, span } => {
                // Allow pure `a.at(i)` reads in `forall` contracts while preserving BMS structure.
                let mut dummy = Vec::new();
                if let Expr::Field { field, .. } = callee.as_ref() {
                    if !self.elab.k_imports && field == "at" {
                        if let Some(a0) = args.first() {
                            return self.lower_contract_expr(&a0.value, allow_result);
                        }
                    }
                }
                let value = self.lower_expr_to_pure(expr, None, &mut dummy);
                if self.elab.k_imports && !dummy.is_empty() {
                    self.elab.err("LSR0107", *span, "contract expression cannot discard a call or checked read", None);
                }
                value.into_span_fallback(*span)
            }
            _ => {
                let mut dummy = Vec::new();
                let value = self.lower_expr_to_pure(expr, None, &mut dummy);
                if self.elab.k_imports && !dummy.is_empty() {
                    self.elab.err("LSR0107", expr.span(), "contract expression cannot discard a call or checked read", None);
                }
                value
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
