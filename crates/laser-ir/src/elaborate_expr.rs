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

impl<'a, 'b> FnElab<'a, 'b> {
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
                PureExpr::Int(*v, ty, *sp)
            }
            Expr::Float(v, sp) => {
                let ty = match expected {
                    Some(Ty::Scalar(ScalarTy::F32)) => Ty::Scalar(ScalarTy::F32),
                    _ => Ty::Scalar(ScalarTy::F64),
                };
                PureExpr::Float(*v, ty, *sp)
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
                let inner = self.lower_expr_to_pure(expr, expected, out);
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
            Expr::Binary { op, lhs, rhs, span } => {
                let is_cmp_or_log = matches!(
                    op,
                    BinOp::Eq | BinOp::Ne | BinOp::Lt | BinOp::Le | BinOp::Gt | BinOp::Ge | BinOp::And | BinOp::Or
                );
                let op_exp = if is_cmp_or_log { None } else { expected };
                let l = self.lower_expr_to_pure(lhs, op_exp, out);
                let r = self.lower_expr_to_pure(rhs, Some(l.ty()), out);
                if *op == BinOp::Shr && matches!(l.ty(), Ty::Scalar(ScalarTy::I32 | ScalarTy::I64)) {
                    self.elab.err(
                        "LSR0117",
                        *span,
                        "`>>` is unsigned logical right shift and is forbidden on signed integers (`i32`/`i64`)",
                        Some("Use `shr_arith(x, sh)` for signed arithmetic right shift, or `as_u32(x) >> sh` / `as_u64(x) >> sh` for logical shift.".into()),
                    );
                }
                let ty = if is_cmp_or_log {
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
                        if let Some(vdef) = self.elab.sums[sid.0 as usize]
                            .variants
                            .iter()
                            .find(|v| v.name == *field)
                        {
                            return PureExpr::SumLit {
                                sum: sid,
                                variant: vdef.tag,
                                fields: Vec::new(),
                                span: *span,
                            };
                        }
                    }
                }
                let b = self.lower_expr_to_pure(base, None, out);
                match b.ty() {
                    Ty::Slice { .. } | Ty::SlabView(_) if field == "len" => {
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
                            PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span: *span }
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

    fn lower_call_expr(
        &mut self,
        expr: &Expr,
        is_try: bool,
        expected: Option<Ty>,
        span: Span,
        out: &mut Vec<IrStmt>,
    ) -> PureExpr {
        let Expr::Call { callee, args, .. } = expr else {
            return self.lower_expr_to_pure(expr, expected, out);
        };

        // 1. Method calls on slices/slabs (`slice.at(i)`, `slice.set(i, v)`, `slice.eq_at(i, b"...")`)
        //    and sum variant constructors (`Sum.Variant(a: x)`).
        if let Expr::Field { base, field, .. } = callee.as_ref() {
            if let Expr::Ident(sname, _) = base.as_ref() {
                if let Some(&sid) = self.elab.sum_by_name.get(sname) {
                    let vinfo = self.elab.sums[sid.0 as usize]
                        .variants
                        .iter()
                        .find(|v| v.name == *field)
                        .map(|v| (v.tag, v.fields.clone()));
                    if let Some((tag, vfields)) = vinfo {
                        let mut fexprs = Vec::new();
                        for (i, a) in args.iter().enumerate() {
                            let fty = vfields.get(i).map(|(_, t)| *t);
                            fexprs.push(self.lower_expr_to_pure(&a.value, fty, out));
                        }
                        return PureExpr::SumLit {
                            sum: sid,
                            variant: tag,
                            fields: fexprs,
                            span,
                        };
                    }
                }
            }

            let base_p = self.lower_expr_to_pure(base, None, out);
            // If method is called directly on a module-level ROM `const` (`OPCODE_ROM.read_u32_le(off)`),
            // bind it to a fresh `Slice[u8]` temp local so Tier-1 Octagons see its exact `len`!
            let base_p = match base_p {
                PureExpr::RomRef { .. } => {
                    let rty = base_p.ty();
                    let tmp = self.fresh_tmp(rty, span);
                    out.push(IrStmt::Let {
                        dst: tmp,
                        value: base_p,
                        span,
                    });
                    PureExpr::Local(tmp, rty, span)
                }
                other => other,
            };
            if let PureExpr::Local(blid, bty, _) = base_p {
                match (bty, field.as_str()) {
                    (Ty::Slice { elem, writable }, "tail" | "tail_mut") => {
                        let req_mut = field == "tail_mut";
                        if req_mut && !writable {
                            self.elab.err("LSR1003", span, "cannot `.tail_mut(...)` on read-only `Slice`", None);
                        }
                        let off = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let rty = Ty::Slice {
                            elem,
                            writable: req_mut && writable,
                        };
                        let dst = self.fresh_tmp(rty, span);
                        out.push(IrStmt::SliceTail {
                            dst,
                            slice: blid,
                            off,
                            writable: req_mut && writable,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Local(dst, rty, span);
                    }
                    (Ty::Slice { elem, writable }, "take" | "take_mut") => {
                        let req_mut = field == "take_mut";
                        if req_mut && !writable {
                            self.elab.err("LSR1003", span, "cannot `.take_mut(...)` on read-only `Slice`", None);
                        }
                        let len = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let rty = Ty::Slice {
                            elem,
                            writable: req_mut && writable,
                        };
                        let dst = self.fresh_tmp(rty, span);
                        out.push(IrStmt::SliceTake {
                            dst,
                            slice: blid,
                            len,
                            writable: req_mut && writable,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Local(dst, rty, span);
                    }
                    (Ty::FixedArray { elem, .. }, "as_slice" | "as_mut_slice") => {
                        let req_mut = field == "as_mut_slice";
                        let rty = Ty::Slice {
                            elem,
                            writable: req_mut,
                        };
                        let dst = self.fresh_tmp(rty, span);
                        out.push(IrStmt::FixedAsSlice {
                            dst,
                            array: blid,
                            writable: req_mut,
                            span,
                        });
                        return PureExpr::Local(dst, rty, span);
                    }
                    (Ty::Slice { elem, .. }, "at") => {
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let dst = self.fresh_tmp(Ty::Scalar(elem), span);
                        out.push(IrStmt::SliceLoad {
                            dst,
                            slice: blid,
                            index: idx,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Scalar(elem), span);
                    }
                    (Ty::FixedArray { elem, .. }, "at") => {
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let dst = self.fresh_tmp(Ty::Scalar(elem), span);
                        out.push(IrStmt::SliceLoad {
                            dst,
                            slice: blid,
                            index: idx,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Scalar(elem), span);
                    }
                    (Ty::FixedArray { elem, .. }, "set") => {
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let val = args
                            .get(1)
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(elem)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(elem), span });
                        out.push(IrStmt::SliceStore {
                            slice: blid,
                            index: idx,
                            value: val,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Bool(true, span);
                    }
                    (Ty::FixedArray { elem: ScalarTy::U8, .. }, "eq_at") => {
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let needle = match args.get(1).map(|a| &a.value) {
                            Some(Expr::ByteStr(bs, _)) => bs.clone(),
                            _ => Vec::new(),
                        };
                        let dst = self.fresh_tmp(Ty::Scalar(ScalarTy::Bool), span);
                        out.push(IrStmt::SliceEqAt {
                            dst,
                            slice: blid,
                            index: idx,
                            needle,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Scalar(ScalarTy::Bool), span);
                    }
                    (
                        Ty::FixedArray { elem: ScalarTy::U8, .. },
                        "read_u16_le" | "read_i16_le" | "read_u32_le" | "read_i32_le" | "read_u64_le",
                    ) => {
                        let (width, signed, rty) = match field.as_str() {
                            "read_u16_le" => (2u8, false, Ty::Scalar(ScalarTy::U32)),
                            "read_i16_le" => (2u8, true, Ty::Scalar(ScalarTy::I32)),
                            "read_u32_le" => (4u8, false, Ty::Scalar(ScalarTy::U32)),
                            "read_i32_le" => (4u8, true, Ty::Scalar(ScalarTy::I32)),
                            _ => (8u8, false, Ty::Scalar(ScalarTy::U64)),
                        };
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let dst = self.fresh_tmp(rty, span);
                        out.push(IrStmt::SliceReadLe {
                            dst,
                            slice: blid,
                            index: idx,
                            width,
                            signed,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Local(dst, rty, span);
                    }
                    (Ty::SlabView(rid), "at") => {
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let dst = self.fresh_tmp(Ty::Record(rid), span);
                        out.push(IrStmt::SliceLoad {
                            dst,
                            slice: blid,
                            index: idx,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Record(rid), span);
                    }
                    (Ty::Slice { elem, writable }, "set") => {
                        if !writable {
                            self.elab.err("LSR1003", span, "cannot `.set(...)` on read-only `in Slice`", None);
                        }
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let val = args
                            .get(1)
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(elem)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(elem), span });
                        out.push(IrStmt::SliceStore {
                            slice: blid,
                            index: idx,
                            value: val,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Bool(true, span);
                    }
                    (Ty::Slice { elem: ScalarTy::U8, .. }, "eq_at") => {
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let needle = match args.get(1).map(|a| &a.value) {
                            Some(Expr::ByteStr(bs, _)) => bs.clone(),
                            _ => Vec::new(),
                        };
                        let dst = self.fresh_tmp(Ty::Scalar(ScalarTy::Bool), span);
                        out.push(IrStmt::SliceEqAt {
                            dst,
                            slice: blid,
                            index: idx,
                            needle,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Scalar(ScalarTy::Bool), span);
                    }
                    (
                        Ty::Slice { elem: ScalarTy::U8, .. },
                        "read_u16_le" | "read_i16_le" | "read_u32_le" | "read_i32_le" | "read_u64_le",
                    ) => {
                        let (width, signed, rty) = match field.as_str() {
                            "read_u16_le" => (2u8, false, Ty::Scalar(ScalarTy::U32)),
                            "read_i16_le" => (2u8, true, Ty::Scalar(ScalarTy::I32)),
                            "read_u32_le" => (4u8, false, Ty::Scalar(ScalarTy::U32)),
                            "read_i32_le" => (4u8, true, Ty::Scalar(ScalarTy::I32)),
                            _ => (8u8, false, Ty::Scalar(ScalarTy::U64)),
                        };
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let dst = self.fresh_tmp(rty, span);
                        out.push(IrStmt::SliceReadLe {
                            dst,
                            slice: blid,
                            index: idx,
                            width,
                            signed,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Local(dst, rty, span);
                    }
                    (Ty::Arena(rid), "push") => {
                        let val = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Record(rid)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Record(rid), span });
                        let dst = self.fresh_tmp(Ty::Scalar(ScalarTy::Bool), span);
                        out.push(IrStmt::ArenaPush {
                            dst: Some(dst),
                            arena: blid,
                            value: val,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Scalar(ScalarTy::Bool), span);
                    }
                    (Ty::ArenaScalar(sc), "push") => {
                        let val = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(sc)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(sc), span });
                        let dst = self.fresh_tmp(Ty::Scalar(ScalarTy::Bool), span);
                        out.push(IrStmt::ArenaPush {
                            dst: Some(dst),
                            arena: blid,
                            value: val,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Scalar(ScalarTy::Bool), span);
                    }
                    (Ty::Arena(rid), "get" | "at") => {
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let dst = self.fresh_tmp(Ty::Record(rid), span);
                        out.push(IrStmt::ArenaGet {
                            dst,
                            arena: blid,
                            index: idx,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Record(rid), span);
                    }
                    (Ty::ArenaScalar(sc), "get" | "at") => {
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let dst = self.fresh_tmp(Ty::Scalar(sc), span);
                        out.push(IrStmt::ArenaGet {
                            dst,
                            arena: blid,
                            index: idx,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Scalar(sc), span);
                    }
                    (Ty::Arena(rid), "set") => {
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let val = args
                            .get(1)
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Record(rid)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Record(rid), span });
                        out.push(IrStmt::ArenaSet {
                            arena: blid,
                            index: idx,
                            value: val,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Bool(true, span);
                    }
                    (Ty::ArenaScalar(sc), "set") => {
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let val = args
                            .get(1)
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(sc)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(sc), span });
                        out.push(IrStmt::ArenaSet {
                            arena: blid,
                            index: idx,
                            value: val,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Bool(true, span);
                    }
                    (Ty::ArenaHandle(rid), "push") => {
                        let val = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Handle(rid)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Handle(rid), span });
                        let dst = self.fresh_tmp(Ty::Scalar(ScalarTy::Bool), span);
                        out.push(IrStmt::ArenaPush {
                            dst: Some(dst),
                            arena: blid,
                            value: val,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Scalar(ScalarTy::Bool), span);
                    }
                    (Ty::ArenaHandle(rid), "get" | "at") => {
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let dst = self.fresh_tmp(Ty::Handle(rid), span);
                        out.push(IrStmt::ArenaGet {
                            dst,
                            arena: blid,
                            index: idx,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Handle(rid), span);
                    }
                    (Ty::ArenaHandle(rid), "set") => {
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let val = args
                            .get(1)
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Handle(rid)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Handle(rid), span });
                        out.push(IrStmt::ArenaSet {
                            arena: blid,
                            index: idx,
                            value: val,
                            unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Bool(true, span);
                    }
                    (Ty::Pool(rid), "insert") => {
                        let val = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Record(rid)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Record(rid), span });
                        let dst = self.fresh_tmp(Ty::Handle(rid), span);
                        out.push(IrStmt::PoolInsert {
                            dst,
                            pool: blid,
                            value: val,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Handle(rid), span);
                    }
                    (Ty::Pool(rid), "get") => {
                        let h = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Handle(rid)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Handle(rid), span });
                        let dst = self.fresh_tmp(Ty::Record(rid), span);
                        out.push(IrStmt::PoolGet {
                            dst,
                            pool: blid,
                            handle: h,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Record(rid), span);
                    }
                    (Ty::Pool(rid), "set" | "update") => {
                        let h = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Handle(rid)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Handle(rid), span });
                        let val = args
                            .get(1)
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Record(rid)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Record(rid), span });
                        out.push(IrStmt::PoolUpdate {
                            pool: blid,
                            handle: h,
                            value: val,
                            span,
                        });
                        return PureExpr::Bool(true, span);
                    }
                    (Ty::Pool(rid), "remove") => {
                        let h = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Handle(rid)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Handle(rid), span });
                        let dst = self.fresh_tmp(Ty::Scalar(ScalarTy::Bool), span);
                        out.push(IrStmt::PoolRemove {
                            dst: Some(dst),
                            pool: blid,
                            handle: h,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Scalar(ScalarTy::Bool), span);
                    }
                    (Ty::Pool(rid), "is_live") => {
                        let h = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Handle(rid)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Handle(rid), span });
                        let dst = self.fresh_tmp(Ty::Scalar(ScalarTy::Bool), span);
                        out.push(IrStmt::PoolIsLive {
                            dst,
                            pool: blid,
                            handle: h,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Scalar(ScalarTy::Bool), span);
                    }
                    _ => {
                        // Builtin container/capability method (e.g. `pool.is_live(h)`, `root_alloc.sub_budget(...)`).
                        let mut cargs = vec![(ParamMode::In, PureExpr::Local(blid, bty, span))];
                        for a in args {
                            let pe = self.lower_expr_to_pure(&a.value, None, out);
                            cargs.push((a.mode.unwrap_or(ParamMode::In), pe));
                        }
                        let rty = expected.unwrap_or(match field.as_str() {
                            "is_live" => Ty::Scalar(ScalarTy::Bool),
                            "sub_budget" => Ty::AllocCap,
                            _ => Ty::Hole,
                        });
                        let dst = self.fresh_tmp(rty, span);
                        out.push(IrStmt::BuiltinCall {
                            dst: Some(dst),
                            name: field.clone(),
                            args: cargs,
                            on_err_drops: Vec::new(),
                            requires_unchecked: false,
                            site_id: 0,
                            span,
                        });
                        return PureExpr::Local(dst, rty, span);
                    }
                }
            }
        }

        // 2. Direct identifier call: Record constructor, user function, or builtin (`cage_load`, `publish`, ...).
        if let Expr::Ident(name, _) = callee.as_ref() {
            if let Some(&rid) = self.elab.record_by_name.get(name) {
                self.elab.used_imports.insert(name.clone());
                let fields = self.elab.records[rid.0 as usize].fields.clone();
                let mut fexprs = Vec::new();
                for (i, a) in args.iter().enumerate() {
                    let fty = fields.get(i).map(|f| f.ty);
                    fexprs.push(self.lower_expr_to_pure(&a.value, fty, out));
                }
                return PureExpr::RecordLit {
                    record: rid,
                    fields: fexprs,
                    span,
                };
            }
            if let Some(&cid) = self.elab.fn_by_name.get(name) {
                self.check_named_arg_rule(name, cid, args, span);
                let sig_params = self.elab.fn_sigs[cid.0 as usize].params.clone();
                let sig_ret = self.elab.fn_sigs[cid.0 as usize].ret_ty;
                let mut cargs = Vec::new();
                for (i, a) in args.iter().enumerate() {
                    let exp = sig_params.get(i).map(|p| p.2);
                    let mode = a.mode.or_else(|| sig_params.get(i).map(|p| p.1)).unwrap_or(ParamMode::In);
                    let pe = self.lower_expr_to_pure(&a.value, exp, out);
                    cargs.push((mode, pe));
                }
                let dst = if sig_ret == Ty::Scalar(ScalarTy::Unit) {
                    None
                } else {
                    Some(self.fresh_tmp(sig_ret, span))
                };
                out.push(IrStmt::Call {
                    dst,
                    callee: cid,
                    args: cargs,
                    is_try,
                    on_err_drops: Vec::new(),
                    requires_unchecked: false,
                    site_id: 0,
                    span,
                });
                return match dst {
                    Some(d) => PureExpr::Local(d, sig_ret, span),
                    None => PureExpr::Bool(true, span),
                };
            }
            if name == "fixed_new" {
                let (elem, len) = match expected {
                    Some(Ty::FixedArray { elem, len }) => (elem, len),
                    _ => (ScalarTy::U8, 1),
                };
                return PureExpr::FixedZero { elem, len, span };
            }
            if name == "arena_new" {
                let budget = args
                    .first()
                    .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                    .unwrap_or(PureExpr::Int(0, Ty::Scalar(ScalarTy::U32), span));
                let rty = expected.unwrap_or(Ty::ArenaScalar(ScalarTy::U32));
                let elem = match rty {
                    Ty::Arena(rid) => Ty::Record(rid),
                    Ty::ArenaScalar(sc) => Ty::Scalar(sc),
                    Ty::ArenaHandle(rid) => Ty::Handle(rid),
                    _ => Ty::Scalar(ScalarTy::U32),
                };
                let dst = self.fresh_tmp(rty, span);
                out.push(IrStmt::ArenaNew {
                    dst,
                    elem,
                    budget_bytes: budget,
                    span,
                });
                return PureExpr::Local(dst, rty, span);
            }
            if name == "pool_new" {
                let cap = args
                    .first()
                    .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                    .unwrap_or(PureExpr::Int(64, Ty::Scalar(ScalarTy::U32), span));
                let rty = expected.unwrap_or(Ty::Hole);
                let rid = match rty {
                    Ty::Pool(r) => r,
                    _ => RecordId(0),
                };
                let dst = self.fresh_tmp(rty, span);
                out.push(IrStmt::PoolNew {
                    dst,
                    elem: rid,
                    cap,
                    span,
                });
                return PureExpr::Local(dst, rty, span);
            }
            if name == "shr_arith" {
                if args.len() != 2 {
                    self.elab.err(
                        "LSR0106",
                        span,
                        format!("`shr_arith` expects 2 arguments (value, shift), found {}", args.len()),
                        None,
                    );
                    return PureExpr::Hole {
                        expected: expected.unwrap_or(Ty::Scalar(ScalarTy::I32)),
                        span,
                    };
                }
                let val_exp = match expected {
                    Some(Ty::Scalar(ScalarTy::I64)) => Some(Ty::Scalar(ScalarTy::I64)),
                    Some(Ty::Scalar(ScalarTy::I32)) => Some(Ty::Scalar(ScalarTy::I32)),
                    _ => None,
                };
                let xv = self.lower_expr_to_pure(&args[0].value, val_exp, out);
                let shv = self.lower_expr_to_pure(&args[1].value, Some(Ty::Scalar(ScalarTy::U32)), out);
                let (signed_sc, unsigned_sc, shift_bits, shift_mask) = match xv.ty() {
                    Ty::Scalar(ScalarTy::I32) => (ScalarTy::I32, ScalarTy::U32, 31i128, 31i128),
                    Ty::Scalar(ScalarTy::I64) => (ScalarTy::I64, ScalarTy::U64, 63i128, 63i128),
                    other => {
                        self.elab.err(
                            "LSR0105",
                            args[0].value.span(),
                            format!("`shr_arith` first argument must be `i32` or `i64`, found `{other:?}`"),
                            None,
                        );
                        return PureExpr::Hole {
                            expected: expected.unwrap_or(Ty::Scalar(ScalarTy::I32)),
                            span,
                        };
                    }
                };
                if shv.ty() != Ty::Scalar(ScalarTy::U32) {
                    self.elab.err(
                        "LSR0105",
                        args[1].value.span(),
                        format!("`shr_arith` shift count must be `u32`, found `{:?}`", shv.ty()),
                        None,
                    );
                }
                // Pure two's-complement bit desugaring (`LLP 0022.000 §1.2`):
                //   ua = as_uW(x)
                //   sh_m = as_uW(sh) & (W - 1)
                //   s = 0 -% (ua >> (W - 1))         // 0 if x >= 0, all-ones if x < 0
                //   res = as_iW(((ua ^ s) >> sh_m) ^ s)
                // Zero branches, zero UB, zero `LASER_RT_H` / Pilot / Lean proof churn, and
                // exact non-vacuous bit-level evaluation in `Semantics.lean`!
                let uty = Ty::Scalar(unsigned_sc);
                let ua_tmp = self.fresh_tmp(uty, span);
                out.push(IrStmt::Let {
                    dst: ua_tmp,
                    value: PureExpr::Cast {
                        expr: Box::new(xv),
                        to: unsigned_sc,
                        sign_ext_bits: 0,
                        span,
                    },
                    span,
                });
                let ua_ref = || PureExpr::Local(ua_tmp, uty, span);
                let sh_u = if unsigned_sc == ScalarTy::U32 {
                    shv
                } else {
                    PureExpr::Cast {
                        expr: Box::new(shv),
                        to: ScalarTy::U64,
                        sign_ext_bits: 0,
                        span,
                    }
                };
                let shm_tmp = self.fresh_tmp(uty, span);
                out.push(IrStmt::Let {
                    dst: shm_tmp,
                    value: PureExpr::Binary {
                        op: BinOp::BitAnd,
                        lhs: Box::new(sh_u),
                        rhs: Box::new(PureExpr::Int(shift_mask, uty, span)),
                        ty: uty,
                        unchecked: true,
                        site_id: 0,
                        span,
                    },
                    span,
                });
                let s_tmp = self.fresh_tmp(uty, span);
                out.push(IrStmt::Let {
                    dst: s_tmp,
                    value: PureExpr::Binary {
                        op: BinOp::WrapSub,
                        lhs: Box::new(PureExpr::Int(0, uty, span)),
                        rhs: Box::new(PureExpr::Binary {
                            op: BinOp::Shr,
                            lhs: Box::new(ua_ref()),
                            rhs: Box::new(PureExpr::Int(shift_bits, uty, span)),
                            ty: uty,
                            unchecked: true,
                            site_id: 0,
                            span,
                        }),
                        ty: uty,
                        unchecked: true,
                        site_id: 0,
                        span,
                    },
                    span,
                });
                let s_ref = || PureExpr::Local(s_tmp, uty, span);
                let shifted = PureExpr::Binary {
                    op: BinOp::BitXor,
                    lhs: Box::new(PureExpr::Binary {
                        op: BinOp::Shr,
                        lhs: Box::new(PureExpr::Binary {
                            op: BinOp::BitXor,
                            lhs: Box::new(ua_ref()),
                            rhs: Box::new(s_ref()),
                            ty: uty,
                            unchecked: true,
                            site_id: 0,
                            span,
                        }),
                        rhs: Box::new(PureExpr::Local(shm_tmp, uty, span)),
                        ty: uty,
                        unchecked: true,
                        site_id: 0,
                        span,
                    }),
                    rhs: Box::new(s_ref()),
                    ty: uty,
                    unchecked: true,
                    site_id: 0,
                    span,
                };
                return PureExpr::Cast {
                    expr: Box::new(shifted),
                    to: signed_sc,
                    sign_ext_bits: 0,
                    span,
                };
            }
            if matches!(
                name.as_str(),
                "as_u8" | "as_u32" | "as_i32" | "as_u64" | "as_i64" | "sext_i8_i32" | "sext_i16_i32"
            ) && args.len() == 1
            {
                let inner = self.lower_expr_to_pure(&args[0].value, None, out);
                let (to, sext) = match name.as_str() {
                    "as_u8" => (ScalarTy::U8, 0),
                    "as_u32" => (ScalarTy::U32, 0),
                    "as_i32" => (ScalarTy::I32, 0),
                    "as_u64" => (ScalarTy::U64, 0),
                    "as_i64" => (ScalarTy::I64, 0),
                    "sext_i8_i32" => (ScalarTy::I32, 8),
                    _ => (ScalarTy::I32, 16),
                };
                return PureExpr::Cast {
                    expr: Box::new(inner),
                    to,
                    sign_ext_bits: sext,
                    span,
                };
            }
            if name == "v128_load_u" && args.len() == 2 {
                let sl = self.lower_expr_to_pure(&args[0].value, None, out);
                let off = self.lower_expr_to_pure(&args[1].value, Some(Ty::Scalar(ScalarTy::U32)), out);
                let slid = match sl {
                    PureExpr::Local(l, _, _) => l,
                    _ => LocalId(0),
                };
                let dst = self.fresh_tmp(Ty::V128U8, span);
                out.push(IrStmt::V128LoadU {
                    dst,
                    slice: slid,
                    index: off,
                    unchecked: false,
                    site_id: 0,
                    span,
                });
                return PureExpr::Local(dst, Ty::V128U8, span);
            }
            if name == "v128_or" && args.len() == 2 {
                let a = self.lower_expr_to_pure(&args[0].value, Some(Ty::V128U8), out);
                let b = self.lower_expr_to_pure(&args[1].value, Some(Ty::V128U8), out);
                let dst = self.fresh_tmp(Ty::V128U8, span);
                out.push(IrStmt::V128Or {
                    dst,
                    lhs: a,
                    rhs: b,
                    span,
                });
                return PureExpr::Local(dst, Ty::V128U8, span);
            }
            if name == "v128_all_ascii" && args.len() == 1 {
                let v = self.lower_expr_to_pure(&args[0].value, Some(Ty::V128U8), out);
                let dst = self.fresh_tmp(Ty::Scalar(ScalarTy::Bool), span);
                out.push(IrStmt::V128AllAscii { dst, val: v, span });
                return PureExpr::Local(dst, Ty::Scalar(ScalarTy::Bool), span);
            }
            if name == "cage_load" && args.len() == 2 {
                let cage = self.lower_expr_to_pure(&args[0].value, Some(Ty::Cage), out);
                let off = self.lower_expr_to_pure(&args[1].value, Some(Ty::Scalar(ScalarTy::U32)), out);
                let clid = match cage {
                    PureExpr::Local(l, _, _) => l,
                    _ => LocalId(0),
                };
                let dst = self.fresh_tmp(Ty::Scalar(ScalarTy::U64), span);
                out.push(IrStmt::CageLoad {
                    dst,
                    cage: clid,
                    offset: off,
                    unchecked: false,
                    site_id: 0,
                    span,
                });
                return PureExpr::Local(dst, Ty::Scalar(ScalarTy::U64), span);
            }
            if name == "cage_store_barrier" && args.len() == 3 {
                let cage = self.lower_expr_to_pure(&args[0].value, Some(Ty::Cage), out);
                let off = self.lower_expr_to_pure(&args[1].value, Some(Ty::Scalar(ScalarTy::U32)), out);
                let val = self.lower_expr_to_pure(&args[2].value, Some(Ty::Scalar(ScalarTy::U64)), out);
                let clid = match cage {
                    PureExpr::Local(l, _, _) => l,
                    _ => LocalId(0),
                };
                out.push(IrStmt::CageStoreBarrier {
                    cage: clid,
                    offset: off,
                    value: val,
                    unchecked: false,
                    site_id: 0,
                    span,
                });
                return PureExpr::Bool(true, span);
            }
            if let Some(&imp_idx) = self.elab.imported_fn_by_name.get(name) {
                self.elab.used_imports.insert(name.clone());
                let imp = self.elab.imported_fns[imp_idx].clone();
                let req_named = imp.params.len() >= 4
                    || imp.params.windows(2).any(|w| w[0].2 == w[1].2);
                self.check_call_signature(name, &imp.params, req_named, args, span);
                let mut cargs = Vec::new();
                for (i, a) in args.iter().enumerate() {
                    let exp = imp.params.get(i).map(|p| p.2);
                    let mode = a.mode.or_else(|| imp.params.get(i).map(|p| p.1)).unwrap_or(ParamMode::In);
                    let pe = self.lower_expr_to_pure(&a.value, exp, out);
                    let pe = if let Some(ety) = exp {
                        self.check_type(pe, ety)
                    } else {
                        pe
                    };
                    cargs.push((mode, pe));
                }
                let dst = if imp.ret_ty == Ty::Scalar(ScalarTy::Unit) {
                    None
                } else {
                    Some(self.fresh_tmp(imp.ret_ty, span))
                };
                out.push(IrStmt::BuiltinCall {
                    dst,
                    name: format!("__modcall_{}", imp.name),
                    args: cargs,
                    on_err_drops: Vec::new(),
                    requires_unchecked: false,
                    site_id: 0,
                    span,
                });
                return match dst {
                    Some(d) => PureExpr::Local(d, imp.ret_ty, span),
                    None => PureExpr::Bool(true, span),
                };
            }
            // Generic builtin (`publish`, `discard`, `lease_arena`, `eval_turn`, `reclaim`, `f64_from_bits`, `f64_to_bits`, etc.)
            let mut cargs = Vec::new();
            for a in args {
                let pe = self.lower_expr_to_pure(&a.value, None, out);
                cargs.push((a.mode.unwrap_or(ParamMode::In), pe));
            }
            let rty = expected.unwrap_or(match name.as_str() {
                "publish" => Ty::SharedBytes,
                "lease_arena" => Ty::HostArenaLease,
                "f64_from_bits" | "i32_to_f64" | "u32_to_f64" | "f64_fmod" => Ty::Scalar(ScalarTy::F64),
                "f64_to_bits" => Ty::Scalar(ScalarTy::U64),
                "f64_to_js_i32" => Ty::Scalar(ScalarTy::I32),
                "discard" | "free_buf" => Ty::Scalar(ScalarTy::Unit),
                _ => Ty::Hole,
            });
            let dst = if rty == Ty::Scalar(ScalarTy::Unit) {
                None
            } else {
                Some(self.fresh_tmp(rty, span))
            };
            out.push(IrStmt::BuiltinCall {
                dst,
                name: name.clone(),
                args: cargs,
                on_err_drops: Vec::new(),
                requires_unchecked: false,
                site_id: 0,
                span,
            });
            return match dst {
                Some(d) => PureExpr::Local(d, rty, span),
                None => PureExpr::Bool(true, span),
            };
        }

        PureExpr::Hole {
            expected: expected.unwrap_or(Ty::Hole),
            span,
        }
    }

    /// Lower a pure contract expression (`requires`, `ensures`, `invariant`, `forall`, `when is`).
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
                let l = self.lower_contract_expr(lhs, allow_result);
                let r = self.lower_contract_expr(rhs, allow_result);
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
