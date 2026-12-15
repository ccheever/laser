//! Call, method, constructor, and builtin lowering for Laser v2 ANF `TypedIR`
//! (`LLP 0023.000 §1.1`). Split from `elaborate_expr.rs` to stay cleanly under 1,000 LOC.

use laser_syntax::{BinOp, CallArg, Expr, ParamMode, Span};

use crate::elaborate::FnElab;
use crate::ir::*;
use crate::types::*;

impl<'a, 'b> FnElab<'a, 'b> {
    // @ref LLP 0041#storage-read-indices — an expected type guides literals.
    // An identifier or call can still have a different type. Preserve a byte
    // index and its known range without an implicit narrowing conversion.
    pub(crate) fn read_index(
        &mut self,
        arg: Option<&laser_syntax::CallArg>,
        span: Span,
        out: &mut Vec<IrStmt>,
    ) -> PureExpr {
        let expected = Ty::Scalar(ScalarTy::U32);
        let Some(arg) = arg else {
            return PureExpr::Hole { expected, span };
        };
        let index = self.lower_expr_to_pure(&arg.value, Some(expected), out);
        if self.elab.k_imports && index.ty() != Ty::Scalar(ScalarTy::U8) {
            self.check_type_at(index, expected, || "storage index or extent".into())
        } else {
            index
        }
    }

    // @ref LLP 0043.025.011#temporary-edit — a writable row descriptor
    // exists only in a direct call slot. Do not make it a general expression.
    fn call_operand(
        &mut self,
        arg: &CallArg,
        param: Option<&(String, ParamMode, Ty, bool)>,
        out: &mut Vec<IrStmt>,
    ) -> PureExpr {
        if self.elab.k_imports
            && let Some((label, ParamMode::InOut, Ty::RowEdit(_), false)) = param
            && let Expr::Call { callee, args, span } = &arg.value
            && let Expr::Field { base, field, .. } = callee.as_ref()
            && field == "as_mut_slice" && args.is_empty()
            && let Expr::Ident(name, _) = base.as_ref()
            && let Some(array) = self.lookup(name)
            && let Ty::FixedRows { row, .. } = self.locals[array.0 as usize].ty
        {
            if arg.mode != Some(ParamMode::InOut) || arg.label.as_ref() != Some(label) {
                self.elab.err("LSR0107", arg.span, format!("use `edit {label}:` for a writable row slice"), None);
            }
            let ty = Ty::RowEdit(row);
            let dst = self.fresh_tmp(ty, *span);
            out.push(IrStmt::FixedAsSlice {
                dst, array, field: None, writable: true, span: *span,
            });
            return PureExpr::Local(dst, ty, *span);
        }
        self.lower_expr_to_pure(&arg.value, param.map(|p| p.2), out)
    }

    pub(crate) fn lower_call_expr(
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
                    let vtag = self.elab.sums[sid.0 as usize]
                        .variants
                        .iter()
                        .find(|v| v.name == *field)
                        .map(|v| v.tag);
                    if let Some(tag) = vtag {
                        return self.lower_constructor(Ty::Sum(sid), Some(tag), args, span, out);
                    }
                }
            }

            let base_p = self.storage_receiver(base, out);
            if self.elab.k_imports
                && matches!(
                    base_p,
                    PureExpr::FieldGet {
                        ty: Ty::FixedArray { .. },
                        ..
                    }
                )
            {
                if field == "len" {
                    self.elab
                        .err("LSR0106", span, "use .len without parentheses", None);
                    return PureExpr::Hole {
                        expected: Ty::Hole,
                        span,
                    };
                }
                return self.fixed_field_access(&base_p, field, args, span, out);
            }
            if field == "eq_at" {
                return self.lower_byte_window(base_p, args, span, out);
            }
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
                // @ref LLP 0017.000#11-decision-1--sound-inoutout-lowering-ownership-rules-trap-semantics--byte-range-export-disjointness — setters require exclusive receiver access.
                if matches!(
                    (bty, field.as_str()),
                    (
                        Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_),
                        "set" | "push"
                    ) | (
                        Ty::FixedArray { .. } | Ty::FixedRows { .. },
                        "set" | "as_mut_slice"
                    ) | (Ty::Pool(_), "insert" | "remove" | "set" | "update")
                ) {
                    let loc = &self.locals[blid.0 as usize];
                    if (loc.is_param && loc.mode == ParamMode::In) || (!loc.is_param && !loc.is_mut) {
                        self.elab.err("LSR1003", span, format!("cannot call {field} on read-only storage {}", loc.name), None);
                    }
                }
                // Never discard an extra argument, even when the declared
                // result of this expression is unused.
                if self.elab.k_imports {
                    if let Some(n) = method_arity(bty, field) {
                        if args.len() != n || args.iter().any(|a| a.mode.is_some() || a.label.is_some()) {
                            self.elab.err("LSR0106", span, format!("expected {n} positional argument(s) to {field} without modes"), None);
                            return PureExpr::Hole { expected: expected.unwrap_or(Ty::Hole), span };
                        }
                    }
                }
                match (bty, field.as_str()) {
                    (Ty::Slice { elem, writable }, "tail" | "tail_mut") => {
                        let req_mut = field == "tail_mut";
                        if req_mut && !writable {
                            self.elab.err("LSR1003", span, "cannot `.tail_mut(...)` on read-only `Slice`", None);
                        }
                        let off = self.read_index(args.first(), span, out);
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
                        let len = self.read_index(args.first(), span, out);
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
                    (Ty::ArenaScalar(ScalarTy::U8), "as_slice" | "as_mut_slice")
                        if self.elab.k_imports =>
                    {
                        let writable = field == "as_mut_slice";
                        let ty = Ty::Slice {
                            elem: ScalarTy::U8,
                            writable,
                        };
                        let dst = self.fresh_tmp(ty, span);
                        out.push(IrStmt::ArenaAsSlice {
                            dst,
                            arena: blid,
                            writable,
                            span,
                        });
                        return PureExpr::Local(dst, ty, span);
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
                            field: None,
                            writable: req_mut,
                            span,
                        });
                        return PureExpr::Local(dst, rty, span);
                    }
                    (Ty::Slice { elem, .. } | Ty::FixedArray { elem, .. }, "at") => {
                        let idx = self.read_index(args.first(), span, out);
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
                        let mut idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let boundary = out.len();
                        let val = args
                            .get(1)
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(elem)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(elem), span });
                        self.sequence_before([&mut idx], boundary, out);
                        // @ref LLP 0033#1-summary — a byte table index has the same
                        // unsigned value in Pilot and C. Retain the u8 local so
                        // the checker sees its range at both read and write.
                        let idx = match idx {
                            PureExpr::Local(_, Ty::Scalar(ScalarTy::U8), _) => idx,
                            _ => self.check_type(idx, Ty::Scalar(ScalarTy::U32)),
                        };
                        let val = self.check_type(val, Ty::Scalar(elem));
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
                        let idx = self.read_index(args.first(), span, out);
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
                    (Ty::FixedRows { row, .. }, "as_slice") => {
                        let ty = Ty::SlabView(row);
                        let dst = self.fresh_tmp(ty, span);
                        out.push(IrStmt::FixedAsSlice {
                            dst,
                            array: blid,
                            field: None,
                            writable: false,
                            span,
                        });
                        return PureExpr::Local(dst, ty, span);
                    }
                    (Ty::RowEdit(rid) | Ty::FixedRows { row: rid, .. }, op @ ("at" | "set")) => {
                        let write = op == "set";
                        let arity = if write { 2 } else { 1 };
                        let row = Ty::Record(rid);
                        if args.len() != arity || args.iter().any(|a| a.mode.is_some() || a.label.is_some()) {
                            self.elab.err("LSR0106", span, format!("row {op} expects {arity} positional arguments without modes"), None);
                            return PureExpr::Hole { expected: if write { Ty::Scalar(ScalarTy::Bool) } else { row }, span };
                        }
                        let u32_ty = Ty::Scalar(ScalarTy::U32);
                        let index = self.lower_expr_to_pure(&args[0].value, Some(u32_ty), out);
                        let index = self.check_type(index, u32_ty);
                        if write {
                            let mut index = index;
                            let boundary = out.len();
                            let value = self.lower_expr_to_pure(&args[1].value, Some(row), out);
                            self.sequence_before([&mut index], boundary, out);
                            let value = self.check_type(value, row);
                            out.push(IrStmt::SliceStore {
                                slice: blid, index, value, unchecked: false, site_id: 0, span,
                            });
                            return PureExpr::Bool(true, span);
                        }
                        let dst = self.fresh_tmp(row, span);
                        out.push(IrStmt::SliceLoad {
                            dst, slice: blid, index, unchecked: false, site_id: 0, span,
                        });
                        return PureExpr::Local(dst, row, span);
                    }
                    (Ty::SlabView(rid), "at") => {
                        let idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let idx = if self.elab.k_imports {
                            self.check_type_at(idx, Ty::Scalar(ScalarTy::U32), || {
                                "row index".into()
                            })
                        } else {
                            idx
                        };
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
                            let local = &self.locals[blid.0 as usize];
                            if self.elab.k_imports && local.is_param {
                                let name = &local.name;
                                self.elab.err("LSR1003", span, format!("cannot write to read-only slice parameter `{name}`"),
                                    Some(&format!("If mutation is intended, declare `edit {name}`. Each parameter needs its own edit.")));
                            } else {
                                self.elab.err(
                                    "LSR1003",
                                    span,
                                    "cannot `.set(...)` on read-only `in Slice`",
                                    None,
                                );
                            }
                        }
                        let mut idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let boundary = out.len();
                        let val = args
                            .get(1)
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(elem)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(elem), span });
                        self.sequence_before([&mut idx], boundary, out);
                        let idx = self.check_type(idx, Ty::Scalar(ScalarTy::U32));
                        let val = self.check_type(val, Ty::Scalar(elem));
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
                        let idx = self.read_index(args.first(), span, out);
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
                        let val = self.check_type(val, Ty::Record(rid));
                        out.push(IrStmt::ArenaPush {
                            dst: Some(dst),
                            arena: blid,
                            value: val,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Scalar(ScalarTy::Bool), span);
                    }
                    (Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_), "clear" | "pop") => {
                        if !args.is_empty() {
                            self.elab.err("LSR0107", span, format!("`Arena.{field}()` takes 0 arguments"), None);
                        }
                        let loc = &self.locals[blid.0 as usize];
                        if (loc.is_param && loc.mode == ParamMode::In) || (!loc.is_param && !loc.is_mut) {
                            self.elab.err(
                                "LSR1003",
                                span,
                                format!("cannot `.{field}()` on read-only `Arena` `{}`", loc.name),
                                Some("Declare the arena with `var` or pass it as `inout`.".into()),
                            );
                        }
                        if self.elab.type_defs().ownership(bty) == OwnershipKind::LinearProtocol {
                            self.elab.err(
                                "LSR1006",
                                span,
                                format!("cannot `.{field}()` linear protocol `Arena` `{}`", loc.name),
                                Some("Linear protocol elements must be explicitly consumed, not bulk-cleared.".into()),
                            );
                        }
                        if field == "pop" {
                            let dst = self.fresh_tmp(Ty::Scalar(ScalarTy::Bool), span);
                            out.push(IrStmt::ArenaPop { dst, arena: blid, span });
                            return PureExpr::Local(dst, Ty::Scalar(ScalarTy::Bool), span);
                        }
                        out.push(IrStmt::ArenaClear { arena: blid, span });
                        return PureExpr::Bool(true, span);
                    }
                    (Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_), "fill") => {
                        let elem_ty = match bty {
                            Ty::Arena(rid) => Ty::Record(rid),
                            Ty::ArenaScalar(sc) => Ty::Scalar(sc),
                            Ty::ArenaHandle(rid) => Ty::Handle(rid),
                            _ => unreachable!(),
                        };
                        if args.len() != 2 {
                            self.elab.err("LSR0107", span, "`Arena.fill(count, value)` requires exactly 2 arguments", None);
                        }
                        let loc = &self.locals[blid.0 as usize];
                        if (loc.is_param && loc.mode == ParamMode::In) || (!loc.is_param && !loc.is_mut) {
                            self.elab.err(
                                "LSR1003",
                                span,
                                format!("cannot `.fill(...)` on read-only `Arena` `{}`", loc.name),
                                Some("Declare the arena with `var` or pass it as `inout`.".into()),
                            );
                        }
                        if self.elab.type_defs().ownership(elem_ty) != OwnershipKind::Copy {
                            self.elab.err(
                                "LSR1014",
                                span,
                                format!("`Arena.fill(...)` requires a `Copy` element type (found non-Copy element in `{}`)", loc.name),
                                Some("Only Copy scalars, Copy records, and handles can be bulk-filled.".into()),
                            );
                        }
                        let mut cnt = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let boundary = out.len();
                        let val = args
                            .get(1)
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(elem_ty), out))
                            .unwrap_or(PureExpr::Hole { expected: elem_ty, span });
                        self.sequence_before([&mut cnt], boundary, out);
                        let dst = self.fresh_tmp(Ty::Scalar(ScalarTy::Bool), span);
                        let cnt = self.check_type(cnt, Ty::Scalar(ScalarTy::U32));
                        let val = self.check_type(val, elem_ty);
                        out.push(IrStmt::ArenaFill {
                            dst: Some(dst),
                            arena: blid,
                            count: cnt,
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
                        let val = self.check_type(val, Ty::Scalar(sc));
                        out.push(IrStmt::ArenaPush {
                            dst: Some(dst),
                            arena: blid,
                            value: val,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Scalar(ScalarTy::Bool), span);
                    }
                    (Ty::Arena(rid), "get" | "at") => {
                        let idx = self.read_index(args.first(), span, out);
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
                        let idx = self.read_index(args.first(), span, out);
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
                        let mut idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let boundary = out.len();
                        let val = args
                            .get(1)
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Record(rid)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Record(rid), span });
                        self.sequence_before([&mut idx], boundary, out);
                        let idx = self.check_type(idx, Ty::Scalar(ScalarTy::U32));
                        let val = self.check_type(val, Ty::Record(rid));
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
                        let mut idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let boundary = out.len();
                        let val = args
                            .get(1)
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(sc)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(sc), span });
                        self.sequence_before([&mut idx], boundary, out);
                        let idx = self.check_type(idx, Ty::Scalar(ScalarTy::U32));
                        let val = self.check_type(val, Ty::Scalar(sc));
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
                        let val = self.check_type(val, Ty::Handle(rid));
                        out.push(IrStmt::ArenaPush {
                            dst: Some(dst),
                            arena: blid,
                            value: val,
                            span,
                        });
                        return PureExpr::Local(dst, Ty::Scalar(ScalarTy::Bool), span);
                    }
                    (Ty::ArenaHandle(rid), "get" | "at") => {
                        let idx = self.read_index(args.first(), span, out);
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
                        let mut idx = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(ScalarTy::U32)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Scalar(ScalarTy::U32), span });
                        let boundary = out.len();
                        let val = args
                            .get(1)
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Handle(rid)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Handle(rid), span });
                        self.sequence_before([&mut idx], boundary, out);
                        let idx = self.check_type(idx, Ty::Scalar(ScalarTy::U32));
                        let val = self.check_type(val, Ty::Handle(rid));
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
                        let val = self.check_type(val, Ty::Record(rid));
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
                        let mut h = args
                            .first()
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Handle(rid)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Handle(rid), span });
                        let boundary = out.len();
                        let val = args
                            .get(1)
                            .map(|a| self.lower_expr_to_pure(&a.value, Some(Ty::Record(rid)), out))
                            .unwrap_or(PureExpr::Hole { expected: Ty::Record(rid), span });
                        self.sequence_before([&mut h], boundary, out);
                        let h = self.check_type(h, Ty::Handle(rid));
                        let val = self.check_type(val, Ty::Record(rid));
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
                    (Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_), _) => {
                        self.elab.err("LSR0107", span, format!("unknown Arena method `{field}`"), None);
                        return PureExpr::Hole { expected: expected.unwrap_or(Ty::Hole), span };
                    }
                    _ if self.elab.k_imports => {
                        self.elab.err("LSR0107", span, format!("unknown method `{field}` for this receiver"), None);
                        return PureExpr::Hole { expected: expected.unwrap_or(Ty::Hole), span };
                    }
                    _ => {
                        // Builtin container/capability method (e.g. `pool.is_live(h)`, `root_alloc.sub_budget(...)`).
                        let mut cargs = vec![(ParamMode::In, PureExpr::Local(blid, bty, span))];
                        for a in args {
                            let pe = self.lower_expr_to_pure(&a.value, None, out);
                            cargs.push((a.mode.unwrap_or(ParamMode::In), pe));
                        }
                        if expected.is_some_and(Ty::is_size) || cargs.iter().any(|(_, a)| a.ty().is_size()) {
                            self.elab.err("LSR0105", span, "a size requires a typed call boundary", None);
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
                return self.lower_constructor(Ty::Record(rid), None, args, span, out);
            }
            let resolved = match self.local_call(name, args, span) {
                Ok(call) => call,
                Err(()) => return PureExpr::Hole { expected: Ty::Hole, span },
            };
            if let Some((cid, skip)) = resolved {
                let sig_params = self.elab.fn_sigs[cid.0 as usize].params.clone();
                let sig_ret = self.elab.fn_sigs[cid.0 as usize].ret_ty;
                let mut cargs = Vec::new();
                let runtime = args.iter().enumerate()
                    .filter_map(|(j, arg)| (Some(j) != skip).then_some(arg));
                for (i, a) in runtime.enumerate() {
                    let param = sig_params.get(i);
                    let mode = a.mode.or_else(|| param.map(|p| p.1)).unwrap_or(ParamMode::In);
                    let boundary = out.len();
                    let pe = self.call_operand(a, param, out);
                    self.sequence_before(
                        cargs
                            .iter_mut()
                            .filter_map(|(mode, value)| (*mode == ParamMode::In).then_some(value)),
                        boundary,
                        out,
                    );
                    let pe = self.check_arg(pe, name, param);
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
                    None if self.elab.k_imports => PureExpr::Hole {
                        expected: Ty::Scalar(ScalarTy::Unit),
                        span,
                    },
                    None => PureExpr::Bool(true, span),
                };
            }
            if self.elab.k_imports && ((name == "fixed_new" && !args.is_empty())
                || ((name == "arena_new" || name == "pool_new") && args.len() > 1))
            {
                self.elab.err("LSR0106", span, format!("too many arguments to {name}"), None);
                return PureExpr::Hole { expected: expected.unwrap_or(Ty::Hole), span };
            }
            if name == "fixed_new" {
                let (elem, len) = match expected {
                    Some(Ty::FixedArray { elem, len }) => (elem, len),
                    _ => (ScalarTy::U8, 1),
                };
                return PureExpr::FixedZero {
                    elem: Ty::Scalar(elem),
                    len,
                    span,
                };
            }
            if name == "arena_new" {
                let rty = expected.unwrap_or(Ty::ArenaScalar(ScalarTy::U32));
                let budget = self.storage_limit(args, rty, false, span, out);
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
                let rty = expected.unwrap_or(Ty::Hole);
                let cap = self.storage_limit(args, rty, true, span, out);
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
                // @ref LLP 0041#operand-order — lowering the count can edit
                // the value or run before an earlier arithmetic failure.
                let mut xv = self.lower_expr_to_pure(&args[0].value, val_exp, out);
                let boundary = out.len();
                let shv = self.lower_expr_to_pure(&args[1].value, Some(Ty::Scalar(ScalarTy::U32)), out);
                self.sequence_before([&mut xv], boundary, out);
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
                self.check_scalar_operands(span, &[inner.ty()]);
                // @ref LLP 0041#missing-fields-and-literal-lengths — both
                // execution paths must have an integer conversion to perform.
                if self.elab.k_imports
                    && !inner.ty().is_int()
                    && !matches!(inner.ty(), Ty::Hole | Ty::Sum(_))
                    && !(inner.ty() == Ty::Scalar(ScalarTy::Bool) && name.starts_with("as_"))
                {
                    self.elab.err(
                        "LSR0105",
                        span,
                        format!(
                            "`{name}` needs an integer operand or a boolean for an as_ conversion"
                        ),
                        None,
                    );
                }
                if inner.ty().is_size() && name != "as_u64" {
                    self.elab.err("LSR0105", span, "use as_u64 or u32_from_usize to convert a size", None);
                }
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
            if (name == "v128_load_u" || name == "v256_load_u") && args.len() == 2 {
                let (width, vty) = if name == "v256_load_u" {
                    (32u8, Ty::V256U8)
                } else {
                    (16u8, Ty::V128U8)
                };
                let sl = self.lower_expr_to_pure(&args[0].value, None, out);
                let off = self.read_index(args.get(1), span, out);
                let slid = match sl {
                    PureExpr::Local(l, _, _) => l,
                    _ => LocalId(0),
                };
                let dst = self.fresh_tmp(vty, span);
                out.push(IrStmt::V128LoadU {
                    dst,
                    slice: slid,
                    index: off,
                    width,
                    unchecked: false,
                    site_id: 0,
                    span,
                });
                return PureExpr::Local(dst, vty, span);
            }
            if name == "v128_or" && args.len() == 2 {
                let mut a = self.lower_expr_to_pure(&args[0].value, Some(Ty::V128U8), out);
                let boundary = out.len();
                let b = self.lower_expr_to_pure(&args[1].value, Some(Ty::V128U8), out);
                self.sequence_before([&mut a], boundary, out);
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
                let mut off =
                    self.lower_expr_to_pure(&args[1].value, Some(Ty::Scalar(ScalarTy::U32)), out);
                let boundary = out.len();
                let val = self.lower_expr_to_pure(&args[2].value, Some(Ty::Scalar(ScalarTy::U64)), out);
                self.sequence_before([&mut off], boundary, out);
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
                // @ref LLP 0034.004#native-k-modules — Beam may infer inout.
                // K needs both an explicit edit and the provider's label.
                if self.elab.k_imports {
                    for (arg, (label, mode, _, _)) in args.iter().zip(&imp.params) {
                        if *mode == ParamMode::InOut
                            && (arg.mode != Some(*mode) || arg.label.as_ref() != Some(label))
                        {
                            self.elab.err(
                                "LSR0107", arg.span,
                                format!("{name} mutates {label}. Use `edit {label}:` at the call"),
                                None,
                            );
                        }
                    }
                }
                let mut cargs = Vec::new();
                for (i, a) in args.iter().enumerate() {
                    let param = imp.params.get(i);
                    let mode = a.mode.or_else(|| param.map(|p| p.1)).unwrap_or(ParamMode::In);
                    let boundary = out.len();
                    let pe = self.call_operand(a, param, out);
                    self.sequence_before(
                        cargs
                            .iter_mut()
                            .filter_map(|(mode, value)| (*mode == ParamMode::In).then_some(value)),
                        boundary,
                        out,
                    );
                    let pe = self.check_arg(pe, name, param);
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
                    None if self.elab.k_imports => PureExpr::Hole {
                        expected: Ty::Scalar(ScalarTy::Unit),
                        span,
                    },
                    None => PureExpr::Bool(true, span),
                };
            }
            if matches!(name.as_str(), "usize_from_u32" | "usize_from_u64" | "u32_from_usize") {
                return self.size_conversion(name, args, span, out);
            }
            // Typed pure builtin intrinsics (`LLP 0027.000` Step 12.0c + Step 12.1): enforce exact
            // arity, parameter modes (`in`), and parameter types rather than falling through to
            // untyped generic `BuiltinCall`!
            if let Some(spec) = crate::builtins::lookup_source_builtin(name) {
                if args.len() != spec.params.len() {
                    self.elab.err(
                        "LSR0106",
                        span,
                        format!(
                            "builtin `{}` expects {} argument(s), got {}",
                            spec.name,
                            spec.params.len(),
                            args.len()
                        ),
                        None,
                    );
                }
                let mut cargs = Vec::with_capacity(args.len());
                for (i, a) in args.iter().enumerate() {
                    if let Some(m) = a.mode {
                        if m != ParamMode::In {
                            self.elab.err(
                                "LSR0107",
                                a.span,
                                format!("builtin `{}` parameter {} requires `in` mode", spec.name, i),
                                None,
                            );
                        }
                    }
                    let exp = spec.params.get(i).copied();
                    let boundary = out.len();
                    let pe = self.lower_expr_to_pure(&a.value, exp, out);
                    self.sequence_before(
                        cargs
                            .iter_mut()
                            .filter_map(|(mode, value)| (*mode == ParamMode::In).then_some(value)),
                        boundary,
                        out,
                    );
                    let pe = if let Some(ety) = exp {
                        self.check_type(pe, ety)
                    } else {
                        pe
                    };
                    cargs.push((ParamMode::In, pe));
                }
                let dst = if spec.ret == Ty::Scalar(ScalarTy::Unit) {
                    None
                } else {
                    Some(self.fresh_tmp(spec.ret, span))
                };
                out.push(IrStmt::BuiltinCall {
                    dst,
                    name: spec.name.to_string(),
                    args: cargs,
                    on_err_drops: Vec::new(),
                    requires_unchecked: false,
                    site_id: 0,
                    span,
                });
                return match dst {
                    Some(d) => PureExpr::Local(d, spec.ret, span),
                    None if self.elab.k_imports => PureExpr::Hole {
                        expected: Ty::Scalar(ScalarTy::Unit),
                        span,
                    },
                    None => PureExpr::Bool(true, span),
                };
            }
            // @ref LLP 0041.005#closed-calls — only Beam has the legacy
            // host/protocol fallback. A result annotation cannot bind a name.
            if self.elab.k_imports {
                self.elab.err("LSR0102", span, format!("unknown K function `{name}`"),
                    Some("Declare the function or import it from its defining module."));
                return PureExpr::Hole { expected: expected.unwrap_or(Ty::Hole), span };
            }
            // Generic host/protocol builtin (`publish`, `discard`, `lease_arena`, `eval_turn`, `reclaim`, etc.)
            let mut cargs = Vec::new();
            for a in args {
                let pe = self.lower_expr_to_pure(&a.value, None, out);
                cargs.push((a.mode.unwrap_or(ParamMode::In), pe));
            }
            if expected.is_some_and(Ty::is_size) || cargs.iter().any(|(_, a)| a.ty().is_size()) {
                self.elab.err("LSR0105", span, "a size requires a typed call boundary", None);
            }
            let rty = expected.unwrap_or(match name.as_str() {
                "publish" => Ty::SharedBytes,
                "lease_arena" => Ty::HostArenaLease,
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

        if self.elab.k_imports {
            self.elab.err("LSR0107", span, "unsupported call target in K", None);
        }
        PureExpr::Hole {
            expected: expected.unwrap_or(Ty::Hole),
            span,
        }
    }
}

// RowEdit checks its own signatures. Unknown receiver/method pairs must
// reach the receiver-specific diagnostic or Beam's provider resolution.
fn method_arity(receiver: Ty, field: &str) -> Option<usize> {
    use Ty::*;
    match (receiver, field) {
        (FixedRows { .. }, "as_slice") => Some(0),
        (FixedArray { .. } | ArenaScalar(ScalarTy::U8), "as_slice" | "as_mut_slice")
        | (Arena(_) | ArenaScalar(_) | ArenaHandle(_), "clear" | "pop") => Some(0),
        (Slice { .. }, "tail" | "tail_mut" | "take" | "take_mut")
        | (Slice { .. } | FixedArray { .. } | SlabView(_), "at")
        | (Slice { elem: ScalarTy::U8, .. } | FixedArray { elem: ScalarTy::U8, .. },
            "read_u16_le" | "read_i16_le" | "read_u32_le" | "read_i32_le" | "read_u64_le")
        | (Arena(_) | ArenaScalar(_) | ArenaHandle(_), "get" | "at" | "push")
        | (Pool(_), "insert" | "get" | "remove" | "is_live") => Some(1),
        (Slice { .. } | FixedArray { .. }, "set")
        | (Arena(_) | ArenaScalar(_) | ArenaHandle(_), "set" | "fill")
        | (Pool(_), "set" | "update") => Some(2),
        _ => None,
    }
}
