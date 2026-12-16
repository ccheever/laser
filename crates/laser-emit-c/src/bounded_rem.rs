//! Optional native strength reduction for a bounded loop index modulo an
//! invariant u32. The original check still runs at the expression site.
//! @ref LLP 0018.000#summary — no changes to the verification mask or audit build.
use crate::emit::CEmitter;
use laser_ir::*;
use laser_syntax::{BinOp, ParamMode};
use std::fmt::Write as _;

const U32_TY: Ty = Ty::Scalar(ScalarTy::U32);

impl CEmitter<'_> {
    pub(crate) fn remainder_iv(
        &self,
        iv: LocalId,
        start: &PureExpr,
        end: &PureExpr,
        f: &IrFunction,
    ) -> Option<LocalId> {
        let local = &f.locals[iv.0 as usize];
        // Counted loops emit iv++ and a strict iv < end. Only apply this
        // within their bodies. 128 is a cost threshold, not a proof premise.
        (self.opts.guard_loops
            && !self.opts.force_all_checks
            && !self.opts.audit_deleted_checks
            && !local.is_mut
            && !local.is_param
            && local.ty == U32_TY
            && matches!(start, PureExpr::Int(0, U32_TY, _))
            && matches!(end, PureExpr::Int(128..=65536, U32_TY, _)))
        .then_some(iv)
    }

    pub(crate) fn bounded_rem(
        &mut self,
        expr: &PureExpr,
        f: &IrFunction,
        pad: &str,
    ) -> Option<String> {
        let iv = self.bounded_iv?;
        let PureExpr::Binary {
            op: BinOp::Rem,
            lhs,
            rhs,
            unchecked,
            ty: U32_TY,
            ..
        } = expr
        else {
            return None;
        };
        let (PureExpr::Local(x, U32_TY, _), PureExpr::Local(d, U32_TY, _)) = (&**lhs, &**rhs)
        else {
            return None;
        };
        let param = &f.locals[d.0 as usize];
        if *x != iv
            || param.is_project
            || param.is_mut
            || !param.is_param
            || param.mode != ParamMode::In
            || param.ty != U32_TY
        {
            return None;
        }
        self.bounded_remainders += 1;
        let (x, d) = (format!("l_{}", x.0), format!("l_{}", d.0));
        if *unchecked {
            self.checks_elided += 1;
        } else {
            self.checks_emitted += 1;
            let trap = self.emit_trap_return("LASER_TRAP_DIVZERO", f);
            writeln!(self.c, "{pad}if ({d} == 0u) {{ {trap} }}").unwrap();
        }
        // For 1 <= d <= 65535, let B = 2^32, m = ceil(B/d), md = B + e.
        // Then 0 <= e < d and xe < B. If x = qd + r, then
        // (xm)d = qdB + rB + xe. Since rB + xe < dB, low32(xm) * d
        // equals rB + xe, whose high half is r. For d > 65535, x < d.
        // Use u64 even when d = 1 (m = B). Keep the reciprocal total if
        // hoisted across a guard, early exit or conditional by the C compiler.
        let id = self.next_tmp();
        writeln!(
            self.c,
            "{pad}const uint64_t _recip_{id} = (UINT64_C(4294967295) / ({d} ? {d} : 1u)) + 1u;"
        )
        .unwrap();
        writeln!(
            self.c,
            "{pad}const uint32_t _low_{id} = (uint32_t)({x} * _recip_{id});"
        )
        .unwrap();
        // Fail back to native remainder for a wider dividend even if the
        // counted-loop representation changes. Clang removes this branch.
        Some(format!(
            "({x} > UINT32_C(65535) ? {x} % ({d} ? {d} : 1u) : {d} > UINT32_C(65535) ? {x} : (uint32_t)(((uint64_t)_low_{id} * {d}) >> 32))"
        ))
    }
}
