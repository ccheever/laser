//! Finalize by-value aggregate dependencies before checking any function body.
//!
//! Resolves record/sum topological declaration order, layout sizes/alignments, and
//! compositional `Copy < AffineRaii < LinearProtocol` ownership fixed points across
//! both `record` and `sum` types.
//!
//! @ref LLP 0031.000#summary — Step 16.2 compositional aggregate ownership consolidation
//! @ref LLP 0014#11-explicit-typedir-droplocal-compositional-linearity--self-contained-cancellation-consumers — containers inherit linearity

use std::collections::VecDeque;

use crate::types::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Aggregate {
    Record(RecordId),
    Sum(SumId),
}

/// Both tables are local to the same module. A sum has the strictest ownership
/// of any variant, even when the particular tag is unknown at a call boundary.
#[derive(Clone, Copy)]
pub struct TypeDefs<'a> {
    pub records: &'a [RecordDef],
    pub sums: &'a [SumDef],
}

impl TypeDefs<'_> {
    // @ref LLP 0034.002#checking-mixed-programs — a record index is local
    // to one elaboration. It cannot tell the caller which type to supply.
    pub(crate) fn spelling(self, ty: Ty) -> String {
        let scalar = |s: ScalarTy| match s {
            ScalarTy::Usize(_) => "usize".into(),
            _ => format!("{s:?}").to_ascii_lowercase(),
        };
        let record = |r: RecordId| {
            self.records.get(r.0 as usize).map_or("?", |v| v.name.as_str())
        };
        match ty {
            Ty::Scalar(s) => scalar(s),
            Ty::Record(r) => record(r).into(),
            Ty::Sum(s) => self.sums.get(s.0 as usize).map_or("?", |v| v.name.as_str()).into(),
            Ty::Slice { elem, writable } => {
                let name = if writable { "MutSlice" } else { "Slice" };
                format!("{name}[{}]", scalar(elem))
            }
            Ty::View { target, mutable } => {
                let name = if mutable { "MutView" } else { "View" };
                format!("{name}[{}]", record(target))
            }
            Ty::RowEdit(r) => format!("Slice[{}]", record(r)),
            Ty::SlabView(r) => format!("SlabView[{}]", record(r)),
            Ty::FrameBuffer(s) => format!("FrameBuffer[{}]", scalar(s)),
            Ty::Arena(r) => format!("Arena[{}]", record(r)),
            Ty::ArenaScalar(s) => format!("Arena[{}]", scalar(s)),
            Ty::ArenaHandle(r) => format!("Arena[Handle[{}]]", record(r)),
            Ty::Handle(r) => format!("Handle[{}]", record(r)),
            Ty::Pool(r) => format!("Pool[{}]", record(r)),
            Ty::Ptr32(r) => format!("Ptr32[{}]", record(r)),
            Ty::RootSlot(r) => format!("RootSlot[{}]", record(r)),
            Ty::FixedRows { row, len } => format!("FixedArray[{}, {len}]", record(row)),
            Ty::FixedArray { elem, len } => format!("FixedArray[{}, {len}]", scalar(elem)),
            Ty::OwnByteBuf => "Own[ByteBuf]".into(),
            Ty::V128U8 => "v128".into(),
            Ty::V256U8 => "v256".into(),
            Ty::Hole => "~".into(),
            Ty::Cage | Ty::IbexRealm | Ty::ViewBundle | Ty::SharedBytes
            | Ty::HostArenaLease | Ty::AllocCap => format!("{ty:?}"),
        }
    }

    // Separate the payload from its owner. Even an arena of Copy values
    // owns its backing. Looking up a payload never traverses that edge.
    pub(crate) fn record_ownership(self, r: RecordId) -> OwnershipKind {
        self.records.get(r.0 as usize).map_or(OwnershipKind::Copy, |r| r.ownership)
    }

    /// Single authoritative ownership resolution across scalars, containers, records, and sums.
    pub fn ownership(self, ty: Ty) -> OwnershipKind {
        use OwnershipKind::*;
        match ty {
            Ty::Record(r) => self.record_ownership(r),
            Ty::Sum(s) => self.sums.get(s.0 as usize).map_or(Copy, |s| s.ownership),
            Ty::Arena(r) | Ty::Pool(r) => self.record_ownership(r).max(AffineRaii),
            Ty::FrameBuffer(_) | Ty::HostArenaLease => LinearProtocol,
            Ty::OwnByteBuf | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) => AffineRaii,
            _ => Copy,
        }
    }

    /// True iff dropping a value of `ty` in C11 requires calling `laser_arena_drop` or
    /// `laser_pool_drop` (recursing through `Record` / `Sum`). Excludes `OwnByteBuf` (which has
    /// no C drop function) so shared `_laser_error_N:` blocks never emit empty cleanup labels!
    pub fn has_droppable_storage(self, ty: Ty) -> bool {
        if self.ownership(ty) != OwnershipKind::AffineRaii {
            return false;
        }
        match ty {
            Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) => true,
            Ty::Record(r) => self
                .records
                .get(r.0 as usize)
                .is_some_and(|rec| rec.fields.iter().any(|f| self.has_droppable_storage(f.ty))),
            Ty::Sum(s) => self.sums.get(s.0 as usize).is_some_and(|sum| {
                sum.variants
                    .iter()
                    .any(|v| v.fields.iter().any(|&(_, fty)| self.has_droppable_storage(fty)))
            }),
            _ => false,
        }
    }

    /// True iff `ty`'s C11 `sizeof` depends on host pointer width (`size_t` / pointers) or
    /// runtime-header descriptor sizes (`LaserArena`/`LaserPool`/`LaserSlice*`), so emitting a
    /// hardcoded 64-bit `_Static_assert(sizeof(T) == N)` would break 32-bit / `wasm32` targets!
    pub fn has_target_dependent_size(self, ty: Ty) -> bool {
        match ty {
            Ty::Slice { .. }
            | Ty::SlabView(_) | Ty::RowEdit(_)
            | Ty::SharedBytes
            | Ty::Arena(_)
            | Ty::ArenaScalar(_)
            | Ty::ArenaHandle(_)
            | Ty::Pool(_) => true,
            Ty::Record(r) => self.records.get(r.0 as usize).is_some_and(|rec| {
                rec.fields.is_empty()
                    || rec.fields.iter().any(|f| self.has_target_dependent_size(f.ty))
            }),
            Ty::Sum(s) => self.sums.get(s.0 as usize).is_some_and(|sum| {
                sum.variants
                    .iter()
                    .any(|v| v.fields.iter().any(|&(_, fty)| self.has_target_dependent_size(fty)))
            }),
            _ => false,
        }
    }

    pub fn layout(self, ty: Ty) -> (u32, u32) {
        if let Ty::Sum(id) = ty {
            if let Some(s) = self.sums.get(id.0 as usize) {
                return (s.size, s.align);
            }
        }
        ty_size_align(ty, self.records)
    }
}

pub(crate) fn resolve_aggregates(
    records: &mut [RecordDef],
    sums: &mut [SumDef],
    diags: &mut Vec<Diagnostic>,
) -> Vec<Aggregate> {
    // By-value layout needs a topological order (also used for C declarations).
    // Handle and pool references do not require a complete element layout.
    let nodes: Vec<_> = records
        .iter()
        .map(|r| Aggregate::Record(r.id))
        .chain(sums.iter().map(|s| Aggregate::Sum(s.id)))
        .collect();
    let mut pending = vec![0usize; nodes.len()];
    let mut users = vec![Vec::new(); nodes.len()];
    let mut ready = VecDeque::new();
    for (i, &node) in nodes.iter().enumerate() {
        let mut dependency = |ty: Ty| {
            let idx = match ty {
                Ty::Record(r) => r.0 as usize,
                Ty::Sum(s) => records.len() + s.0 as usize,
                _ => return,
            };
            if let Some(list) = users.get_mut(idx) {
                list.push(i);
                pending[i] += 1;
            }
        };
        match node {
            Aggregate::Record(r) => {
                for f in &records[r.0 as usize].fields {
                    dependency(f.ty);
                }
            }
            Aggregate::Sum(s) => {
                for v in &sums[s.0 as usize].variants {
                    for &(_, ty) in &v.fields {
                        dependency(ty);
                    }
                }
            }
        }
        if pending[i] == 0 {
            ready.push_back(i);
        }
    }

    let mut order = Vec::new();
    while let Some(i) = ready.pop_front() {
        let node = nodes[i];
        order.push(node);
        let defs = TypeDefs { records, sums };
        match node {
            Aggregate::Record(id) => {
                let r = &records[id.0 as usize];
                let fields: Vec<_> = r.fields.iter().map(|f| (f.name.clone(), f.ty)).collect();
                let (fields, size, align) = solve_record_layout_defs(&fields, defs, r.layout_kind);
                let r = &mut records[id.0 as usize];
                r.fields = fields;
                // @ref LLP 0046.012#revision — record alignment affects stride
                // before a dependent type, function or proof sees the layout.
                r.align = r.scratch_alignment(align);
                r.size = if r.align == align {
                    size
                } else {
                    size.checked_add(r.align - 1).map(|n| n & !(r.align - 1)).unwrap_or(u32::MAX)
                };
            }
            Aggregate::Sum(id) => {
                let mut payload = 0u32;
                let mut alignment = 4u32;
                for v in &sums[id.0 as usize].variants {
                    let (_, size, align) =
                        solve_record_layout_defs(&v.fields, defs, LayoutKind::Default);
                    payload = payload.max(size);
                    alignment = alignment.max(align);
                }
                let s = &mut sums[id.0 as usize];
                s.align = alignment;
                s.size = alignment.saturating_add(align_up(payload, alignment));
            }
        }
        for &user in &users[i] {
            pending[user] -= 1;
            if pending[user] == 0 {
                ready.push_back(user);
            }
        }
    }
    if let Some(i) = pending.iter().position(|&n| n != 0) {
        let span = match nodes[i] {
            Aggregate::Record(r) => records[r.0 as usize].span,
            Aggregate::Sum(s) => sums[s.0 as usize].span,
        };
        diags.push(Diagnostic {
            code: "LSR0105",
            severity: Severity::Error,
            span,
            message: "recursive by-value aggregate has no finite layout".into(),
            hint: None,
        });
    }

    // Indirect container edges can cycle. The finite Copy < Affine < Linear
    // lattice reaches a fixed point even in that case, without recursive walks.
    loop {
        let mut changed = false;
        for &node in &order {
            let defs = TypeDefs { records, sums };
            let (slot, kind) = match node {
                Aggregate::Record(r) => {
                    let i = r.0 as usize;
                    let kind = records[i].fields.iter().map(|f| defs.ownership(f.ty)).max();
                    (&mut records[i].ownership, kind)
                }
                Aggregate::Sum(s) => {
                    let i = s.0 as usize;
                    let kind = sums[i]
                        .variants
                        .iter()
                        .flat_map(|v| &v.fields)
                        .map(|&(_, ty)| defs.ownership(ty))
                        .max();
                    (&mut sums[i].ownership, kind)
                }
            };
            if let Some(k) = kind {
                changed |= *slot != k;
                *slot = k;
            }
        }
        if !changed {
            break;
        }
    }
    order
}

pub(crate) fn solve_record_layout_defs(
    fields: &[(String, Ty)],
    defs: TypeDefs<'_>,
    kind: LayoutKind,
) -> (Vec<FieldLayout>, u32, u32) {
    let mut off = 0u32;
    let mut max_align = if kind == LayoutKind::SlabIbslV1 { 8 } else { 1 };
    let mut out = Vec::with_capacity(fields.len());
    for (name, ty) in fields {
        let (size, align) = defs.layout(*ty);
        max_align = max_align.max(align);
        off = align_up(off, align);
        out.push(FieldLayout {
            name: name.clone(),
            ty: *ty,
            offset: off,
            size,
            align,
        });
        off = off.saturating_add(size);
    }
    (out, align_up(off, max_align), max_align)
}
