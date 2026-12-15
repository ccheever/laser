//! @ref LLP 0036.004#revised-trial — group the writer checks, never
//! the evaluation of values. A failed guard runs the original loop.
use crate::emit::CEmitter;
use laser_ir::*;
use laser_syntax::BinOp;
use std::fmt::Write;

const U32: Ty = Ty::Scalar(ScalarTy::U32);

pub(crate) struct Range<'a> {
    cursor: LocalId,
    iv: LocalId,
    site: u32,
    value: &'a PureExpr,
}

impl CEmitter<'_> {
    pub(crate) fn output_range<'a>(
        &self,
        f: &IrFunction,
        iv: LocalId,
        start: &PureExpr,
        end: &PureExpr,
        body: &'a [IrStmt],
    ) -> Option<Range<'a>> {
        if !self.guard_ranges || self.opts.force_all_checks || self.opts.audit_deleted_checks {
            return None;
        }
        let output = self.output_slot(f)?;
        let [
            IrStmt::SliceStore {
                slice,
                index: PureExpr::Local(n, U32, _),
                value,
                site_id,
                ..
            },
            IrStmt::Assign {
                dst,
                value:
                    PureExpr::Binary {
                        op: BinOp::Add,
                        lhs,
                        rhs,
                        ty: U32,
                        ..
                    },
                ..
            },
        ] = body
        else {
            return None;
        };
        let local = |id: LocalId| {
            f.locals.get(id.0 as usize).filter(|l| {
                l.id == id && l.ty == U32 && !l.is_param && !l.is_project && !l.field_snapshot
            })
        };
        if *slice != output
            || n == &iv
            || n != dst
            || !local(*n)?.is_mut
            || local(iv).is_none()
            || !matches!(start, PureExpr::Int(0, U32, _))
            || end.ty() != U32
            || value.ty() != Ty::Scalar(ScalarTy::U64)
            || !matches!(**lhs, PureExpr::Local(id,U32,_) if id == *n)
            || !matches!(**rhs, PureExpr::Int(1, U32, _))
        {
            return None;
        }
        Some(Range {
            cursor: *n,
            iv,
            site: *site_id,
            value,
        })
    }

    /// The caller emits the ordinary scalar loop inside the open else
    /// block. Check counts describe portable sites once, on that path.
    pub(crate) fn open_range(
        &mut self,
        r: Range<'_>,
        f: &IrFunction,
        end: u32,
        header: &str,
        indent: usize,
    ) {
        let pad = "    ".repeat(indent);
        let n = r.cursor.0;
        self.range_sites.push(r.site);
        writeln!(self.c, "{pad}if (_end_{end} != 0 && l_{n} == laser_written && (uint64_t)laser_written + _end_{end} <= laser_output.len) {{").unwrap();
        // Keep the address relative to a single native-width base.
        // The guarded sum fits in u32, so the addition cannot wrap.
        writeln!(self.c, "{pad}    const size_t laser_start = laser_written;").unwrap();
        writeln!(self.c, "{pad}    {header}").unwrap();
        let counts = (
            self.checks_emitted,
            self.checks_elided,
            self.bounded_remainders,
        );
        let value = self.emit_checked_expr(r.value, f, indent + 2);
        (
            self.checks_emitted,
            self.checks_elided,
            self.bounded_remainders,
        ) = counts;
        // A trap in the value leaves the preceding stores intact. There
        // are k slots, so even the final increment fits in uint32_t.
        writeln!(
            self.c,
            "{pad}        laser_output.ptr[laser_start + l_{}] = {value};",
            r.iv.0
        )
        .unwrap();
        writeln!(self.c, "{pad}        ++laser_written;").unwrap();
        writeln!(self.c, "{pad}        ++l_{n};").unwrap();
        writeln!(self.c, "{pad}    }}\n{pad}}} else {{").unwrap();
    }
}
