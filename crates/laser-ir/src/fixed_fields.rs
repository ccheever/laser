//! @ref LLP 0043.014#value-and-access — private, bounded, inline storage.
use crate::elaborate::FnElab;
use crate::ir::*;
use crate::moves::reject;
use crate::types::*;
use laser_syntax::{CallArg, Span};

impl RecordDef {
    // @ref LLP 0046.012#revision — carry the full request independently
    // of the solved values, including during artifact revalidation.
    pub(crate) fn scratch_alignment(&self, natural: u32) -> u32 {
        match self.layout_request.as_deref() {
            Some([_, a @ (16 | 32 | 64), ..]) if self.has_fixed_field() => natural.max(*a),
            _ => natural,
        }
    }

    pub(crate) fn matches_layout_request(&self) -> bool {
        let Some(req) = &self.layout_request else { return true };
        let expected = [self.size, self.align].into_iter().chain(self.fields.iter().map(|f| f.offset));
        if self.fields.is_empty() || self.layout_kind != LayoutKind::Default
            || !expected.eq(req.iter().copied()) {
            return false;
        }
        if self.has_fixed_field() { return self.natural_fixed_layout(); }
        let mut end = 0u32;
        let mut align = 1;
        for f in &self.fields {
            let Ty::Scalar(s) = f.ty else { return false };
            if matches!(s, ScalarTy::Unit | ScalarTy::Usize(_)) {return false;}
            let (size,a) = s.size_align();
            if f.offset != align_up(end,a) || f.align != a || f.size != size {return false;}
            let Some(next) = f.offset.checked_add(size) else {return false};
            end = next;
            align = align.max(a);
        }
        self.align == align && self.size == align_up(end,align)
    }

    // @ref LLP 0043.014#guarded-count-revision — validate the whole
    // declaration. A bound on the array alone does not rule out overlap.
    pub(crate) fn natural_fixed_layout(&self) -> bool {
        if self.layout_kind != LayoutKind::Default
            || self.is_pub
            || self.export_abi
            || self.defining_mod.is_some()
            || !(1..=4096).contains(&self.size)
        {
            return false;
        }
        let (mut end, mut max_align) = (0u32, 1);
        for f in &self.fields {
            let (Ty::Scalar(s) | Ty::FixedArray { elem: s, .. }) = f.ty else {
                return false;
            };
            use ScalarTy::*;
            if !matches!(s, U8 | U32 | U64 | I32 | I64 | F32 | F64) {
                return false;
            }
            let (size, align) = ty_size_align(f.ty, &[]);
            if size == 0 || f.offset != align_up(end, align) || f.size != size || f.align != align {
                return false;
            }
            let Some(next) = f.offset.checked_add(size) else { return false };
            if next > 4096 || matches!(f.ty, Ty::FixedArray { len: 0, .. }) { return false; }
            end = next;
            max_align = max_align.max(align);
        }
        self.align == self.scratch_alignment(max_align) && self.size == align_up(end, self.align)
    }

    pub(crate) fn has_fixed_field(&self) -> bool {
        self.fields
            .iter()
            .any(|f| matches!(f.ty, Ty::FixedArray { .. }))
    }
}

// Inspect the complete layout including padding. Limit each record, without
// claiming a bound on stack frames or on how often a record can be copied.
pub(super) fn check(m: &IrModule, diags: &mut Vec<Diagnostic>) {
    if !m.closed_calls || !m.records.iter().any(RecordDef::has_fixed_field) {
        return;
    }
    let contains = |ty: Ty| match ty {
        Ty::Record(id)
        | Ty::ArenaHandle(id)
        | Ty::Ptr32(id)
        | Ty::RootSlot(id)
        | Ty::Arena(id)
        | Ty::Pool(id)
        | Ty::Handle(id)
        | Ty::FixedRows { row: id, .. }
        | Ty::SlabView(id)
        | Ty::RowEdit(id)
        | Ty::View { target: id, .. } => m
            .records
            .get(id.0 as usize)
            .is_some_and(RecordDef::has_fixed_field),
        Ty::Scalar(_) | Ty::Sum(_) | Ty::Slice { .. } | Ty::FrameBuffer(_)
        | Ty::HostArenaLease | Ty::SharedBytes | Ty::ArenaScalar(_) | Ty::OwnByteBuf
        | Ty::AllocCap | Ty::IbexRealm | Ty::Cage | Ty::V128U8 | Ty::V256U8
        | Ty::FixedArray { .. } | Ty::ViewBundle | Ty::Hole => false,
    };
    let requested = m.records.iter().any(|r| r.layout_request.is_some() && r.has_fixed_field());
    for r in &m.records {
        if r.fields.iter().any(|f| contains(f.ty)) {
            reject(
                diags,
                r.span,
                "a record with fixed storage cannot be nested",
            );
        }
        if !r.has_fixed_field() {
            continue;
        }
        let mut names = std::collections::BTreeSet::new();
        if r.fields.iter().any(|f| !names.insert(&f.name)) {
            reject(
                diags,
                r.span,
                "duplicate field in a record with fixed storage",
            );
        }
        if r.layout_request.is_some() && (!m.externs.is_empty() || !m.imported_fns.is_empty()
            || !m.imported_roms.is_empty() || m.records.iter().any(|d|d.defining_mod.is_some())) {
            reject(diags,r.span,"explicit scratch layouts require a standalone K module");
        }
        if !r.natural_fixed_layout() {
            reject(
                diags,
                r.span,
                "fixed fields require a private numeric record of at most 4096 bytes including padding",
            );
        }
    }
    for sum in &m.sums {
        if sum
            .variants
            .iter()
            .any(|variant| variant.fields.iter().any(|(_, ty)| contains(*ty)))
        {
            reject(
                diags,
                sum.span,
                "a record with fixed storage cannot be a sum payload",
            );
        }
    }
    for f in &m.functions {
        let exposed = f.export_abi || (requested && f.is_pub);
        if contains(f.ret_ty) && (exposed || !matches!(f.ret_ty, Ty::Record(_))) {
            reject(
                diags,
                f.span,
                "a record with fixed storage requires a private value result",
            );
        }
        for l in &f.locals {
            if contains(l.ty) && (!matches!(l.ty, Ty::Record(_)) || (l.is_param && exposed)) {
                reject(
                    diags,
                    l.span,
                    "a record with fixed storage requires a private value or edit parameter",
                );
            }
        }
    }
}

impl IrStmt {
    // @ref LLP 0043.014#execution-and-proof — derive the extent from
    // the backing declaration and check the destination independently.
    pub fn fixed_view_len(&self, locals: &[LocalDecl], records: &[RecordDef]) -> Option<u32> {
        let Self::FixedAsSlice {
            array,
            field,
            dst,
            writable,
            ..
        } = *self
        else {
            return None;
        };
        let root = locals.get(array.0 as usize)?.ty;
        let ty = match field {
            None => root,
            Some(i) => {
                let Ty::Record(r) = root else { return None };
                let rec = RecordDef::resolved(records, r)?;
                let f = rec.fields.get(i as usize)?;
                let (size, align) = ty_size_align(f.ty, records);
                if size == 0
                    || f.size != size
                    || f.align != align
                    || f.offset % align != 0
                    || f.offset.checked_add(size)? > rec.size
                {
                    return None;
                }
                f.ty
            }
        };
        let dest = locals.get(dst.0 as usize)?.ty;
        match ty {
            Ty::FixedArray { elem, len } if dest == (Ty::Slice { elem, writable }) => Some(len),
            Ty::FixedRows { row, len }
                if field.is_none()
                    && dest == if writable { Ty::RowEdit(row) } else { Ty::SlabView(row) } =>
            {
                Some(len)
            }
            _ => None,
        }
    }
}

impl FnElab<'_, '_> {
    fn save_operand(&mut self, value: PureExpr, out: &mut Vec<IrStmt>) -> PureExpr {
        if matches!(
            value,
            PureExpr::Int(..) | PureExpr::Byte(..) | PureExpr::Local(..)
        ) {
            return value;
        }
        let ty = value.ty();
        let span = value.span();
        let dst = self.fresh_tmp(ty, span);
        out.push(IrStmt::Let { dst, value, span });
        PureExpr::Local(dst, ty, span)
    }

    // @ref LLP 0043.014#trial-revision — evaluate an index and then
    // the replacement before taking a transient loan on the current root.
    pub(crate) fn fixed_field_access(
        &mut self,
        base: &PureExpr,
        op: &str,
        args: &[CallArg],
        span: Span,
        out: &mut Vec<IrStmt>,
    ) -> PureExpr {
        let PureExpr::FieldGet {
            base,
            field_idx,
            ty: Ty::FixedArray { elem, .. },
            ..
        } = base
        else {
            unreachable!()
        };
        let error = PureExpr::Hole {
            expected: Ty::Hole,
            span,
        };
        let PureExpr::Local(array, Ty::Record(_), _) = **base else {
            self.elab.err(
                "LSR0106",
                span,
                "fixed array field access requires a named record",
                None,
            );
            return error;
        };
        let arity = match op {
            "at" => 1,
            "set" => 2,
            "as_slice" | "as_mut_slice" | "len" => 0,
            _ => {
                self.elab.err(
                    "LSR0107",
                    span,
                    format!("unknown fixed array field method `{op}`"),
                    None,
                );
                return error;
            }
        };
        if self.locals[array.0 as usize].is_temp
            || args.len() != arity
            || args.iter().any(|a| a.label.is_some() || a.mode.is_some())
        {
            self.elab.err(
                "LSR0106",
                span,
                "expected a named record and positional arguments to a fixed field operation",
                None,
            );
            return error;
        }
        let elem = *elem;
        let mut index = args.first().map(|a| {
            let v = self.read_index(Some(a), span, out);
            self.save_operand(v, out)
        });
        let value = args.get(1).map(|a| {
            let boundary = out.len();
            let v = self.lower_expr_to_pure(&a.value, Some(Ty::Scalar(elem)), out);
            self.sequence_before(index.iter_mut(), boundary, out);
            let v = self.check_type(v, Ty::Scalar(elem));
            self.save_operand(v, out)
        });
        let writable = matches!(op, "as_mut_slice" | "set");
        let ty = Ty::Slice { elem, writable };
        let slice = self.fresh_tmp(ty, span);
        out.push(IrStmt::FixedAsSlice {
            dst: slice,
            array,
            field: Some(*field_idx),
            writable,
            span,
        });
        match (index, value) {
            (Some(index), Some(value)) => {
                out.push(IrStmt::SliceStore {
                    slice,
                    index,
                    value,
                    unchecked: false,
                    site_id: 0,
                    span,
                });
                PureExpr::Bool(true, span)
            }
            (Some(index), None) => {
                let ty = Ty::Scalar(elem);
                let dst = self.fresh_tmp(ty, span);
                out.push(IrStmt::SliceLoad {
                    dst,
                    slice,
                    index,
                    unchecked: false,
                    site_id: 0,
                    span,
                });
                PureExpr::Local(dst, ty, span)
            }
            _ if op == "len" => self.save_operand(PureExpr::SliceLen { slice, span }, out),
            _ => PureExpr::Local(slice, ty, span),
        }
    }
}
