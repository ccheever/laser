//! Checked byte-window comparisons shared by slices and fixed arrays.
use laser_syntax::{CallArg, Expr, ParamMode, Span};

use crate::elaborate::FnElab;
use crate::ir::*;
use crate::types::*;

const BOOL: Ty = Ty::Scalar(ScalarTy::Bool);
const OFFSET: Ty = Ty::Scalar(ScalarTy::U32);

impl FnElab<'_, '_> {
    fn byte_local(&mut self, value: PureExpr, out: &mut Vec<IrStmt>) -> LocalId {
        if let PureExpr::Local(id, ..) = value {
            return id;
        }
        let span = value.span();
        let dst = self.fresh_tmp(value.ty(), span);
        out.push(IrStmt::Let { dst, value, span });
        dst
    }

    // @ref LLP 0041.005#checked-windows — never erase a nonliteral argument.
    pub(crate) fn lower_byte_window(
        &mut self,
        base: PureExpr,
        args: &[CallArg],
        span: Span,
        out: &mut Vec<IrStmt>,
    ) -> PureExpr {
        let error = PureExpr::Hole {
            expected: BOOL,
            span,
        };
        let receiver = base.ty();
        if !matches!(
            receiver,
            Ty::Slice {
                elem: ScalarTy::U8,
                ..
            } | Ty::FixedArray {
                elem: ScalarTy::U8,
                ..
            }
        ) {
            self.elab.err(
                "LSR0107",
                span,
                "eq_at requires a byte slice or fixed byte array receiver",
                None,
            );
            return error;
        }
        if args.len() != 2 || args.iter().any(|a| a.mode.is_some() || a.label.is_some()) {
            self.elab.err(
                "LSR0106",
                span,
                "expected eq_at(offset, needle) with two positional inputs",
                None,
            );
            return error;
        }
        let slice = self.byte_local(base, out);
        let index = self.lower_expr_to_pure(&args[0].value, Some(OFFSET), out);
        let index = self.check_type(index, OFFSET);
        if let Expr::ByteStr(bytes, _) = &args[1].value {
            let dst = self.fresh_tmp(BOOL, span);
            out.push(IrStmt::SliceEqAt {
                dst,
                slice,
                index,
                needle: bytes.clone(),
                unchecked: false,
                site_id: 0,
                span,
            });
            return PureExpr::Local(dst, BOOL, span);
        }
        // Force even a checked arithmetic offset before lowering a needle
        // that can trap or edit a local. Reading a literal cannot be delayed
        // observably, and keeping it in place helps the bounds prover.
        let off = match index {
            PureExpr::Int(..) => index,
            // Reading a named needle cannot edit the offset. Keep the
            // original variable so replay can use the caller's guard.
            PureExpr::Local(..) if matches!(args[1].value, Expr::Ident(..)) => index,
            _ => {
                let dst = self.fresh_tmp(OFFSET, index.span());
                out.push(IrStmt::Let {
                    dst,
                    span: index.span(),
                    value: index,
                });
                PureExpr::Local(dst, OFFSET, args[0].span)
            }
        };
        let bytes = Ty::Slice {
            elem: ScalarTy::U8,
            writable: false,
        };
        let value = self.lower_expr_to_pure(&args[1].value, Some(bytes), out);
        let actual = value.ty();
        if !matches!(
            actual,
            Ty::Slice {
                elem: ScalarTy::U8,
                ..
            }
        ) {
            self.elab.err(
                "LSR0105",
                args[1].span,
                "eq_at needle must be a byte slice",
                None,
            );
            return error;
        }
        let needle = self.byte_local(value, out);
        let source = if matches!(receiver, Ty::FixedArray { .. }) {
            let dst = self.fresh_tmp(bytes, span);
            out.push(IrStmt::FixedAsSlice {
                dst,
                array: slice,
                field: None,
                writable: false,
                span,
            });
            dst
        } else {
            slice
        };
        // Prove offset <= len, then count <= len - offset. Never compute
        // their potentially overflowing sum. Both checks permit equality.
        let tail = if matches!(off, PureExpr::Int(0, ..)) {
            source
        } else {
            let dst = self.fresh_tmp(bytes, span);
            out.push(IrStmt::SliceTail {
                dst,
                slice: source,
                off,
                writable: false,
                unchecked: false,
                site_id: 0,
                span,
            });
            dst
        };
        let window = self.fresh_tmp(bytes, span);
        out.push(IrStmt::SliceTake {
            dst: window,
            slice: tail,
            len: PureExpr::SliceLen {
                slice: needle,
                span,
            },
            writable: false,
            unchecked: false,
            site_id: 0,
            span,
        });
        let dst = self.fresh_tmp(BOOL, span);
        out.push(IrStmt::BuiltinCall {
            dst: Some(dst),
            name: "$equal_bytes".into(),
            args: vec![
                (ParamMode::In, PureExpr::Local(window, bytes, span)),
                (ParamMode::In, PureExpr::Local(needle, actual, span)),
            ],
            on_err_drops: Vec::new(),
            requires_unchecked: false,
            site_id: 0,
            span,
        });
        PureExpr::Local(dst, BOOL, span)
    }
}
