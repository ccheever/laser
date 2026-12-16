//! Core `TypedIR` types, 3-level privilege lattice, layout solver, and diagnostics.
//!
//! @ref LLP 0011.000#3-canonical-typedir--hazelnut-total-elaboration — TypedIR and Hazelnut holes
//! @ref LLP 0011.000#4-privilege-lattice-ownership-laws-16--flux-mode-refinements — 3-level privilege lattice

use laser_syntax::Span;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct RecordId(pub u32);

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct SumId(pub u32);

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct FnId(pub u32);

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub struct LocalId(pub u32);

/// Osvald 3-level privilege lattice (`LLP 0013.000` / `LLP 0011.000 §4.1`).
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum Privilege {
    /// Owned values, POD records, sums, `Span`, `Handle`, `HostArenaLease`, `Shared*`, capabilities.
    FirstClass = 0,
    /// Read-only lexical views (`in Slice[T]`, `SlabView[T]`, `View[T]`, `in Cage`).
    SecondClassShared = 1,
    /// Exclusive mutable lexical views (`out`/`inout Slice[T]`, `MutView[T]`, `Ptr32`, `ViewBundle`).
    SecondClassExclusive = 2,
}

/// Ownership discipline separating copyable values, affine RAII containers (`Arena`/`Pool`/`Own`),
/// and strictly linear protocol tokens (`FrameBuffer`/`HostArenaLease`) (`LLP 0011` Phase 2.0).
#[derive(Copy, Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum OwnershipKind {
    /// Freely copyable POD values, scalars, `Span`, `Handle[T]`, `Shared*`.
    Copy,
    /// Single-owner `move` (use-after-move is an error), automatically dropped at lexical scope
    /// exit and on every early `return`/`fail` path (`Arena[T]`, `Pool[T]`, `Own[ByteBuf]`).
    AffineRaii,
    /// Must be explicitly consumed (`publish`/`discard`/`reclaim`) on EVERY `return`/`fail` path!
    LinearProtocol,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum ScalarTy {
    Unit,
    Bool,
    U8,
    I32,
    U32,
    I64,
    U64,
    Usize(PointerWidth),
    F32,
    F64,
}

// @ref LLP 0041.004#one-decision-before-verification — never use
// the compiler host's word size when interpreting a target program.
#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
pub enum PointerWidth {
    W32,
    W64,
}

impl PointerWidth {
    pub const fn bits(self) -> u32 {
        match self {
            Self::W32 => 32,
            Self::W64 => 64,
        }
    }
}

impl ScalarTy {
    pub const fn representation(self) -> Self {
        match self {
            Self::Usize(PointerWidth::W32) => Self::U32,
            Self::Usize(PointerWidth::W64) => Self::U64,
            other => other,
        }
    }

    pub const fn is_int(self) -> bool {
        matches!(
            self,
            Self::U8 | Self::I32 | Self::U32 | Self::I64 | Self::U64 | Self::Usize(_)
        )
    }

    pub const fn is_signed(self) -> bool {
        matches!(self, Self::I32 | Self::I64)
    }

    pub const fn bounds(self) -> Option<(i128, i128)> {
        match self {
            Self::U8 => Some((0, 255)),
            Self::I32 => Some((i32::MIN as i128, i32::MAX as i128)),
            Self::U32 | Self::Usize(PointerWidth::W32) => Some((0, u32::MAX as i128)),
            Self::I64 => Some((i64::MIN as i128, i64::MAX as i128)),
            Self::U64 | Self::Usize(PointerWidth::W64) => Some((0, u64::MAX as i128)),
            _ => None,
        }
    }

    pub const fn size_align(self) -> (u32, u32) {
        match self {
            Self::Unit => (0, 1),
            Self::Bool | Self::U8 => (1, 1),
            Self::I32 | Self::U32 | Self::Usize(PointerWidth::W32) | Self::F32 => (4, 4),
            Self::I64 | Self::U64 | Self::Usize(PointerWidth::W64) | Self::F64 => (8, 8),
        }
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum Ty {
    Scalar(ScalarTy),
    Record(RecordId),
    Sum(SumId),
    /// Read-only or writable contiguous 2-word slice `(ptr, len)` (Cyclone `0013.000`).
    Slice { elem: ScalarTy, writable: bool },
    /// Read-only `IBSL v1` `TypedSlab` view over a `slab` record.
    SlabView(RecordId),
    /// @ref LLP 0040.002#editable-records — an exclusive initialized row buffer.
    RowEdit(RecordId),
    /// Single-root lexical view of a record (`View[T]` or `MutView[T]`).
    View { target: RecordId, mutable: bool },
    /// Linear single-writer `FrameBuffer[elem]` (Law 4).
    FrameBuffer(ScalarTy),
    /// Linear `HostArenaLease` token safe across fuel suspension (Law 5).
    HostArenaLease,
    /// Immutable refcounted `SharedBytes` (Tier 3, `Sync`).
    SharedBytes,
    /// Tier-2 generational handle `Handle[T]` = `(idx: u32, gen: u32)`.
    Handle(RecordId),
    /// Tier-2 generational pool `Pool[T]`.
    Pool(RecordId),
    /// Tier-2 chunked arena `Arena[T]`.
    Arena(RecordId),
    /// Tier-2 scalar arena `Arena[u32]` (for flat worklists / PC tables in A2!).
    ArenaScalar(ScalarTy),
    /// Tier-2 handle arena `Arena[Handle[T]]` (for PC -> Pool handle maps in A2!).
    ArenaHandle(RecordId),
    /// Owned heap buffer `Own[ByteBuf]`.
    OwnByteBuf,
    /// First-class affine capability (`AllocCap`, `NetCap`, etc.).
    AllocCap,
    /// `ibex3` VM realm handle (`!Send`, `!Sync`).
    IbexRealm,
    /// `ibex3` GC cage view (`SecondClassShared`, `no_gc` only).
    Cage,
    /// Cage-resident compressed pointer (`SecondClassExclusive`, invalidated on `may_gc`).
    Ptr32(RecordId),
    /// Traced VM root slot surviving `may_gc`.
    RootSlot(RecordId),
    /// Portable 128-bit SIMD vector (`u8x16`).
    V128U8,
    /// Portable 256-bit SIMD vector (`u8x32`, `LLP 0030.000` Step 15.1 — internal value type).
    V256U8,
    /// Inline fixed-size scalar array `FixedArray[T, N]` (`LLP 0016 §1.5`, zero heap alloc).
    FixedArray { elem: ScalarTy, len: u32 },
    /// @ref LLP 0040.002.001#revised-trial — backing local, never a parameter.
    FixedRows {
        row: RecordId,
        len: u32,
    },
    /// Strictly `SecondClassExclusive` bundle of views (`LLP 0013.000` Trap A).
    ViewBundle,
    /// Hazelnut gradual hole type (`~` consistent with every type for total elaboration).
    Hole,
}

impl Ty {
    /// @ref LLP 0043.025.002#imported-declarations — identity dependencies
    /// of shared K signatures. Eligibility still requires a checked layout.
    pub fn k_record_dependency(self) -> Option<RecordId> {
        match self {
            Self::Record(r) | Self::Arena(r) | Self::SlabView(r) | Self::RowEdit(r) => Some(r),
            _ => None,
        }
    }

    pub const fn representation(self) -> Self {
        match self {
            Self::Scalar(s) => Self::Scalar(s.representation()),
            other => other,
        }
    }

    pub const fn is_size(self) -> bool {
        matches!(self, Self::Scalar(ScalarTy::Usize(_)))
    }

    pub const fn privilege(self) -> Privilege {
        match self {
            Self::Slice { writable: false, .. }
            | Self::SlabView(_)
            | Self::View { mutable: false, .. }
            | Self::Cage => Privilege::SecondClassShared,
            Self::RowEdit(_)
            | Self::Slice { writable: true, .. }
            | Self::View { mutable: true, .. }
            | Self::Ptr32(_)
            | Self::ViewBundle => Privilege::SecondClassExclusive,
            _ => Privilege::FirstClass,
        }
    }

    /// Ownership of a type resolved compositionally against `records` (`LLP 0014 §1.1`).
    ///
    /// Rules:
    /// - `FrameBuffer` / `HostArenaLease` are strictly `LinearProtocol`.
    /// - A record containing any `LinearProtocol` field is `LinearProtocol`; else if it contains
    ///   any `AffineRaii` field it is `AffineRaii`; else `Copy`.
    /// - An `Arena[T]` / `Pool[T]` holding a `LinearProtocol` element `T` is ITSELF
    ///   `LinearProtocol` on all normal paths (preventing silent cancellation via `DropLocal`!).
    ///   Otherwise `Arena[T]`, `Pool[T]`, `Own[ByteBuf]` are `AffineRaii`.
    pub fn ownership_in(self, records: &[RecordDef]) -> OwnershipKind {
        match self {
            Self::FrameBuffer(_) | Self::HostArenaLease => OwnershipKind::LinearProtocol,
            Self::OwnByteBuf | Self::ArenaScalar(_) | Self::ArenaHandle(_) => {
                OwnershipKind::AffineRaii
            }
            Self::Arena(rid) | Self::Pool(rid) => {
                if Self::Record(rid).ownership_in(records) == OwnershipKind::LinearProtocol {
                    OwnershipKind::LinearProtocol
                } else {
                    OwnershipKind::AffineRaii
                }
            }
            Self::Record(rid) => {
                let Some(rec) = records.get(rid.0 as usize) else {
                    return OwnershipKind::Copy;
                };
                let mut kind = OwnershipKind::Copy;
                for f in &rec.fields {
                    match f.ty.ownership_in(records) {
                        OwnershipKind::LinearProtocol => return OwnershipKind::LinearProtocol,
                        OwnershipKind::AffineRaii => kind = OwnershipKind::AffineRaii,
                        OwnershipKind::Copy => {}
                    }
                }
                kind
            }
            _ => OwnershipKind::Copy,
        }
    }

    pub const fn ownership(self) -> OwnershipKind {
        match self {
            Self::FrameBuffer(_) | Self::HostArenaLease => OwnershipKind::LinearProtocol,
            Self::Arena(_)
            | Self::ArenaScalar(_)
            | Self::ArenaHandle(_)
            | Self::Pool(_)
            | Self::OwnByteBuf => OwnershipKind::AffineRaii,
            _ => OwnershipKind::Copy,
        }
    }

    /// True for single-owner resources (`LinearProtocol` or `AffineRaii`) that forbid use-after-move.
    pub const fn is_owned_move(self) -> bool {
        !matches!(self.ownership(), OwnershipKind::Copy)
    }

    /// True strictly for protocol tokens that MUST be explicitly consumed on every exit path.
    pub const fn is_linear(self) -> bool {
        matches!(self.ownership(), OwnershipKind::LinearProtocol)
    }

    /// Hazelnut gradual consistency `τ ~ τ'` (`LLP 0013.007 §1`).
    pub fn consistent_with(self, other: Self) -> bool {
        if matches!(self, Self::Hole) || matches!(other, Self::Hole) {
            return true;
        }
        // Read-only Slice[T] accepts writable Slice[T] when passed `in` (covariance on `in`).
        if let (
            Self::Slice { elem: e1, writable: false },
            Self::Slice { elem: e2, writable: true },
        ) = (self, other)
        {
            return e1 == e2;
        }
        self == other
    }

    pub fn is_int(self) -> bool {
        matches!(self, Self::Scalar(s) if s.is_int())
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum LayoutKind {
    Default,
    SlabIbslV1,
    ReprC,
}

#[derive(Clone, Debug)]
pub struct FieldLayout {
    pub name: String,
    pub ty: Ty,
    pub offset: u32,
    pub size: u32,
    pub align: u32,
}

impl FieldLayout {
    pub(crate) fn pending(name: &str, ty: Ty) -> Self {
        Self {
            name: name.to_owned(),
            ty,
            offset: 0,
            size: 0,
            align: 1,
        }
    }
}

#[derive(Clone, Debug)]
pub struct RecordDef {
    /// Original sibling for a direct native K import. The local copy
    /// stays private even when a public function mentions it.
    pub defining_mod: Option<String>,
    pub ownership: OwnershipKind,
    pub id: RecordId,
    pub name: String,
    pub is_pub: bool,
    pub export_abi: bool,
    pub layout_kind: LayoutKind,
    /// Requested size, alignment and every field offset in declaration order.
    pub layout_request: Option<Vec<u32>>,
    pub fields: Vec<FieldLayout>,
    pub size: u32,
    pub align: u32,
    pub span: Span,
}

impl RecordDef {
    // @ref LLP 0040.001.000#calls-with-an-explicit-shared-declaration
    // A nonempty record awaiting layout cannot select the small-record ABI.
    pub fn resolved(records: &[Self], id: RecordId) -> Option<&Self> {
        records
            .get(id.0 as usize)
            .filter(|r| r.id == id && r.align != 0 && (r.size != 0 || r.fields.is_empty()))
    }

    pub fn origin<'a>(&'a self, module_name: &'a str) -> &'a str {
        self.defining_mod.as_deref().unwrap_or(module_name)
    }
}

#[derive(Clone, Debug)]
pub struct VariantDef {
    pub tag: u32,
    pub name: String,
    pub fields: Vec<(String, Ty)>,
}

#[derive(Clone, Debug)]
pub struct SumDef {
    pub ownership: OwnershipKind,
    pub size: u32,
    pub align: u32,
    pub id: SumId,
    pub name: String,
    pub is_pub: bool,
    pub variants: Vec<VariantDef>,
    pub span: Span,
}

impl SumDef {
    /// @ref LLP 0035.001#closed-outcomes — a tag alone must describe
    /// every value. Only dense, declaration-ordered tags use this ABI.
    pub fn is_fieldless(&self) -> bool {
        !self.variants.is_empty()
            && self.variants.iter().enumerate().all(|(i, v)| {
                v.fields.is_empty() && v.tag as usize == i
            })
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Default)]
pub struct FacetSet {
    pub fuel: bool,
    pub no_gc: bool,
    pub may_gc: bool,
    pub raw: bool,
    pub fail_sum: Option<SumId>,
    pub must_tail: bool,
    pub preserve_none: bool,
}

#[derive(Copy, Clone, Debug, Eq, PartialEq, Default)]
pub struct CertifySet {
    pub no_alloc: bool,
    pub bounds_eliminated: bool,
    pub no_trap: bool,
}

impl CertifySet {
    pub fn is_empty(&self) -> bool {
        !self.no_alloc && !self.bounds_eliminated && !self.no_trap
    }
}

#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub enum Severity {
    Error,
    Warning,
}

#[derive(Clone, Debug)]
pub struct Diagnostic {
    pub code: &'static str,
    pub severity: Severity,
    pub span: Span,
    pub message: String,
    pub hint: Option<String>,
}

/// Compute deterministic natural-alignment layout (8-byte stride rounding for `SlabIbslV1`).
pub fn solve_record_layout(
    fields: &[(String, Ty)],
    records: &[RecordDef],
    kind: LayoutKind,
) -> (Vec<FieldLayout>, u32, u32) {
    let mut off = 0u32;
    let mut max_align = if kind == LayoutKind::SlabIbslV1 { 8 } else { 1 };
    let mut out = Vec::with_capacity(fields.len());
    for (name, ty) in fields {
        let (sz, al) = ty_size_align(*ty, records);
        max_align = max_align.max(al);
        off = align_up(off, al);
        out.push(FieldLayout {
            name: name.clone(),
            ty: *ty,
            offset: off,
            size: sz,
            align: al,
        });
        off = off.saturating_add(sz);
    }
    let total = align_up(off, max_align);
    (out, total, max_align)
}

pub fn ty_size_align(ty: Ty, records: &[RecordDef]) -> (u32, u32) {
    match ty {
        Ty::Scalar(s) => s.size_align(),
        Ty::Record(rid) => records
            .get(rid.0 as usize)
            .map(|r| (r.size, r.align))
            .unwrap_or((8, 8)),
        // 64-bit native descriptor sizes (used for param-passing heuristics; _Static_assert is
        // suppressed on aggregates with target-dependent sizes so 32-bit/wasm32 stay sound!).
        Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) => (48 + 1024, 16),
        Ty::Pool(_) => (64 + 2048, 8),
        Ty::Handle(_) => (8, 4), // (idx: u32, gen: u32)
        Ty::Ptr32(_) | Ty::RootSlot(_) => (4, 4),
        Ty::V128U8 => (16, 16),
        Ty::V256U8 => (32, 16),
        Ty::FixedRows { row, len } => {
            let (size, align) = ty_size_align(Ty::Record(row), records);
            (size.saturating_mul(len), align)
        }
        Ty::FixedArray { elem, len } => {
            let (sz, al) = elem.size_align();
            (sz.saturating_mul(len.max(1)), al)
        }
        Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_) | Ty::SharedBytes => (16, 8), // 2-word (ptr, len)
        _ => (8, 8),
    }
}

#[inline]
pub const fn align_up(v: u32, align: u32) -> u32 {
    if align <= 1 {
        return v;
    }
    let rem = v % align;
    if rem == 0 {
        v
    } else {
        v.saturating_add(align - rem)
    }
}
