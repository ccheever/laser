//! Stratified ANF `TypedIR` for Laser v2 (`LLP 0011.000 §3`).
//!
//! Every effectful or trapping operation (memory load/store, cage op, checked arithmetic, call,
//! lexical lock) is a top-level statement; expressions inside `PureExpr` are strictly pure and
//! side-effect free (Low* §3.2 stratification).
//!
//! @ref LLP 0011.000#3-canonical-typedir--hazelnut-total-elaboration — ANF TypedIR

use laser_syntax::{BinOp, ParamMode, Span, UnaryOp};

use crate::types::{
    CertifySet, Diagnostic, FacetSet, FnId, LocalId, RecordDef, RecordId, ScalarTy, SumDef, SumId,
    Ty,
};

#[derive(Clone, Debug)]
pub struct LocalDecl {
    pub id: LocalId,
    pub name: String,
    pub ty: Ty,
    pub is_mut: bool,
    pub is_param: bool,
    pub is_project: bool,
    /// @ref LLP 0041.005#checked-windows — a spelling cannot end a named loan.
    pub is_temp: bool,
    /// A compiler-generated integer field read uses only spare proof slots.
    pub field_snapshot: bool,
    pub mode: ParamMode,
    pub span: Span,
}

/// Pure, side-effect-free value expression (never reads mutable memory, never traps, never calls).
#[derive(Clone, Debug)]
pub enum PureExpr {
    Int(i128, Ty, Span),
    Float(f64, Ty, Span),
    Bool(bool, Span),
    Byte(u8, Span),
    ByteStr(Vec<u8>, Span),
    /// Reference to a module-level `const` ROM byte slice (`const OPCODE_ROM: Slice[u8] = b"..."`).
    /// Emitted once per module (`static const` if private; non-static + `extern` if `pub const`!).
    RomRef {
        defining_mod: String,
        name: String,
        len: u32,
        is_extern: bool,
        span: Span,
    },
    Local(LocalId, Ty, Span),
    FieldGet {
        base: Box<PureExpr>,
        record: RecordId,
        field_idx: u32,
        ty: Ty,
        span: Span,
    },
    SliceLen {
        slice: LocalId,
        span: Span,
    },
    /// `arena.len` or `pool.len` (pure `u32` container length).
    ContainerLen {
        container: LocalId,
        span: Span,
    },
    /// Pure integer cast (`as_u32`, `as_i32`, `as_u64`, `as_i64`, `as_u8`, `as_i8_to_i32`).
    Cast {
        expr: Box<PureExpr>,
        to: ScalarTy,
        /// When true, sign-extend from low 8 bits (`u8 -> i8 -> i32`) or low 16 bits (`u16 -> i16 -> i32`).
        sign_ext_bits: u8,
        span: Span,
    },
    Unary {
        op: UnaryOp,
        expr: Box<PureExpr>,
        ty: Ty,
        /// Filled by `laser-verify` when signed `UnaryOp::Neg` is proved `> INT_MIN`.
        unchecked: bool,
        /// Module-unique intrinsic `SiteId` assigned once after elaboration (`LLP 0019.000 §1.1`).
        site_id: u32,
        span: Span,
    },
    Binary {
        op: BinOp,
        lhs: Box<PureExpr>,
        rhs: Box<PureExpr>,
        ty: Ty,
        /// Filled by `laser-verify` Tier-1 DBM/Octagons when no-overflow/no-div-zero is proved.
        unchecked: bool,
        /// Module-unique intrinsic `SiteId` assigned once after elaboration (`LLP 0019.000 §1.1`).
        site_id: u32,
        span: Span,
    },
    RecordLit {
        record: RecordId,
        fields: Vec<PureExpr>,
        span: Span,
    },
    SumLit {
        sum: SumId,
        variant: u32,
        fields: Vec<PureExpr>,
        span: Span,
    },
    /// Contract-only: `result` in `ensures:`. For a slice return,
    /// `ResultVal(u32)` denotes `result.len`, never the address.
    ResultVal(Ty, Span),
    /// Contract-only: `when result is Sum.Variant(b) => cond`.
    WhenIs {
        scrutinee: Box<PureExpr>,
        sum: SumId,
        variant: u32,
        bindings: Vec<(LocalId, Ty)>,
        body: Box<PureExpr>,
        span: Span,
    },
    /// Contract-only: validated BMS array-property `forall`.
    Forall {
        vars: Vec<String>,
        guard: Box<PureExpr>,
        body: Box<PureExpr>,
        span: Span,
    },
    /// Zero-initialized inline fixed array `fixed_new()` (`FixedArray[T, N]`).
    FixedZero {
        elem: Ty,
        len: u32,
        span: Span,
    },
    /// Hazelnut empty/recovered hole (total elaboration, zero fail-fast).
    Hole {
        expected: Ty,
        span: Span,
    },
    /// Hazelnut non-empty error hole wrapping a type-mismatched subexpression.
    ErrorWrap {
        inner: Box<PureExpr>,
        expected: Ty,
        actual: Ty,
        span: Span,
    },
}

impl PureExpr {
    /// CheckIR represents a slice argument by its length. These values
    /// have no run-time operand to evaluate and no address fact to export.
    pub fn constant_slice_len(&self) -> Option<u32> {
        match self {
            Self::RomRef { len, .. } => Some(*len),
            Self::ByteStr(bytes, _) => u32::try_from(bytes.len()).ok(),
            _ => None,
        }
    }

    pub fn ty(&self) -> Ty {
        match self {
            Self::Int(_, t, _)
            | Self::Float(_, t, _)
            | Self::Local(_, t, _)
            | Self::FieldGet { ty: t, .. }
            | Self::Unary { ty: t, .. }
            | Self::Binary { ty: t, .. }
            | Self::ResultVal(t, _) => *t,
            Self::Bool(_, _) | Self::WhenIs { .. } | Self::Forall { .. } => {
                Ty::Scalar(crate::types::ScalarTy::Bool)
            }
            Self::Byte(_, _) => Ty::Scalar(crate::types::ScalarTy::U8),
            Self::ByteStr(_, _) | Self::RomRef { .. } => Ty::Slice {
                elem: crate::types::ScalarTy::U8,
                writable: false,
            },
            Self::SliceLen { .. } | Self::ContainerLen { .. } => {
                Ty::Scalar(crate::types::ScalarTy::U32)
            }
            Self::Cast { to, .. } => Ty::Scalar(*to),
            Self::RecordLit { record, .. } => Ty::Record(*record),
            Self::SumLit { sum, .. } => Ty::Sum(*sum),
            Self::FixedZero { elem, len, .. } => match *elem {
                Ty::Scalar(elem) => Ty::FixedArray { elem, len: *len },
                Ty::Record(row) => Ty::FixedRows { row, len: *len },
                _ => Ty::Hole,
            },
            Self::Hole { expected, .. } => *expected,
            Self::ErrorWrap { .. } => Ty::Hole,
        }
    }

    pub fn span(&self) -> Span {
        match self {
            Self::Int(_, _, s)
            | Self::Float(_, _, s)
            | Self::Bool(_, s)
            | Self::Byte(_, s)
            | Self::ByteStr(_, s)
            | Self::RomRef { span: s, .. }
            | Self::Local(_, _, s)
            | Self::FieldGet { span: s, .. }
            | Self::SliceLen { span: s, .. }
            | Self::ContainerLen { span: s, .. }
            | Self::Cast { span: s, .. }
            | Self::Unary { span: s, .. }
            | Self::Binary { span: s, .. }
            | Self::RecordLit { span: s, .. }
            | Self::SumLit { span: s, .. }
            | Self::FixedZero { span: s, .. }
            | Self::ResultVal(_, s)
            | Self::WhenIs { span: s, .. }
            | Self::Forall { span: s, .. }
            | Self::Hole { span: s, .. }
            | Self::ErrorWrap { span: s, .. } => *s,
        }
    }
}

/// Stratified effectful statement in `TypedIR`.
#[derive(Clone, Debug)]
pub enum IrStmt {
    Let {
        dst: LocalId,
        value: PureExpr,
        span: Span,
    },
    Assign {
        dst: LocalId,
        value: PureExpr,
        span: Span,
    },
    FieldAssign {
        base: LocalId,
        record: RecordId,
        field_idx: u32,
        /// Further (parent type, field index) pairs in traversal order.
        /// Ownership checks conservatively lock the first field.
        nested: Vec<(RecordId, u32)>,
        value: PureExpr,
        span: Span,
    },
    /// `dst = slice.at(index)` (or `slab.at(index)`).
    SliceLoad {
        dst: LocalId,
        slice: LocalId,
        index: PureExpr,
        unchecked: bool,
        site_id: u32,
        span: Span,
    },
    /// `slice.set(index, value)`.
    SliceStore {
        slice: LocalId,
        index: PureExpr,
        value: PureExpr,
        unchecked: bool,
        site_id: u32,
        span: Span,
    },
    /// `dst = slice.eq_at(index, literal_bytes)` (zero-alloc byte window compare).
    SliceEqAt {
        dst: LocalId,
        slice: LocalId,
        index: PureExpr,
        needle: Vec<u8>,
        unchecked: bool,
        site_id: u32,
        span: Span,
    },
    /// `dst = slice.tail(off)` / `ms.tail_mut(off)`: 2-variable Octagon-provable (`0 <= off <= slice.len`).
    SliceTail {
        dst: LocalId,
        slice: LocalId,
        off: PureExpr,
        writable: bool,
        unchecked: bool,
        site_id: u32,
        span: Span,
    },
    /// `dst = slice.take(len)` / `ms.take_mut(len)`: 2-variable Octagon-provable (`0 <= len <= slice.len`).
    SliceTake {
        dst: LocalId,
        slice: LocalId,
        len: PureExpr,
        writable: bool,
        unchecked: bool,
        site_id: u32,
        span: Span,
    },
    /// @ref LLP 0041.007#scope — loan of the current initialized byte prefix.
    ArenaAsSlice {
        dst: LocalId,
        arena: LocalId,
        writable: bool,
        span: Span,
    },
    /// `dst = fixed_arr.as_slice()` / `fixed_arr.as_mut_slice()`: zero-check lexical view (`dst.len == N`).
    FixedAsSlice {
        dst: LocalId,
        array: LocalId,
        /// @ref LLP 0043.014#execution-and-proof — ordinal in the root record.
        field: Option<u32>,
        writable: bool,
        span: Span,
    },
    /// `dst = slice.read_u16_le(off)` / `read_u32_le(off)` / `read_u64_le(off)` / `read_i16_le(off)` / `read_i32_le(off)`.
    /// Strict-aliasing-clean `memcpy` in C11; Tier-1 verifies `0 <= off && off + width <= slice.len`!
    SliceReadLe {
        dst: LocalId,
        slice: LocalId,
        index: PureExpr,
        width: u8,
        signed: bool,
        unchecked: bool,
        site_id: u32,
        span: Span,
    },
    /// Portable SIMD unaligned byte-slice load (`width = 16` for `v128_load_u`, `width = 32` for
    /// `v256_load_u`, `LLP 0030.000` Step 15.1 — zero new `IrStmt` variants, `0` lines in `lean/`).
    /// Tier-1 & Lean verify `0 <= off && off + width <= slice.len`!
    V128LoadU {
        dst: LocalId,
        slice: LocalId,
        index: PureExpr,
        width: u8,
        unchecked: bool,
        site_id: u32,
        span: Span,
    },
    /// Portable 128-bit SIMD bitwise OR (`dst = v128_or(a, b)`).
    V128Or {
        dst: LocalId,
        lhs: PureExpr,
        rhs: PureExpr,
        span: Span,
    },
    /// Portable 128-bit SIMD high-bit test (`dst = v128_all_ascii(v)`).
    V128AllAscii {
        dst: LocalId,
        val: PureExpr,
        span: Span,
    },
    /// Tier-2 `Arena[T]` lifecycle & operations (`LLP 0014 §2 A2`).
    ArenaNew {
        dst: LocalId,
        elem: Ty,
        budget_bytes: PureExpr,
        span: Span,
    },
    ArenaPush {
        dst: Option<LocalId>,
        arena: LocalId,
        value: PureExpr,
        span: Span,
    },
    /// Remove the last Copy element if present. The result reports whether one existed.
    ArenaPop {
        dst: LocalId,
        arena: LocalId,
        span: Span,
    },
    /// Reset `arena.len = 0` while retaining allocated capacity (`LLP 0029.000` Step 14.0b).
    ArenaClear {
        arena: LocalId,
        span: Span,
    },
    /// Destructively overwrite slots `[0..count)` of `arena` with `Copy` `value`, growing once if
    /// needed under unified `bytes_budget` + `INT32_MAX` checks (`LLP 0029.000` Step 14.0b).
    ArenaFill {
        dst: Option<LocalId>,
        arena: LocalId,
        count: PureExpr,
        value: PureExpr,
        span: Span,
    },
    ArenaGet {
        dst: LocalId,
        arena: LocalId,
        index: PureExpr,
        unchecked: bool,
        site_id: u32,
        span: Span,
    },
    ArenaSet {
        arena: LocalId,
        index: PureExpr,
        value: PureExpr,
        unchecked: bool,
        site_id: u32,
        span: Span,
    },
    /// Tier-2 generational `Pool[T]` lifecycle & operations (`LLP 0014 §2 A2`).
    PoolNew {
        dst: LocalId,
        elem: RecordId,
        cap: PureExpr,
        span: Span,
    },
    PoolInsert {
        dst: LocalId,
        pool: LocalId,
        value: PureExpr,
        span: Span,
    },
    PoolGet {
        dst: LocalId,
        pool: LocalId,
        handle: PureExpr,
        span: Span,
    },
    PoolUpdate {
        pool: LocalId,
        handle: PureExpr,
        value: PureExpr,
        span: Span,
    },
    PoolRemove {
        dst: Option<LocalId>,
        pool: LocalId,
        handle: PureExpr,
        span: Span,
    },
    PoolIsLive {
        dst: LocalId,
        pool: LocalId,
        handle: PureExpr,
        span: Span,
    },
    /// `dst = cage_load(in cage, offset)` (`no_gc` only).
    CageLoad {
        dst: LocalId,
        cage: LocalId,
        offset: PureExpr,
        unchecked: bool,
        site_id: u32,
        span: Span,
    },
    /// `cage_store_barrier(in cage, offset, value)` (`no_gc` only; emits write barrier).
    CageStoreBarrier {
        cage: LocalId,
        offset: PureExpr,
        value: PureExpr,
        unchecked: bool,
        site_id: u32,
        span: Span,
    },
    Call {
        dst: Option<LocalId>,
        callee: FnId,
        args: Vec<(ParamMode, PureExpr)>,
        is_try: bool,
        /// Explicit RAII drops executed in reverse lexical order if this call propagates an
        /// error/trap (`LLP 0015.001 §2` — populated by `drops.rs`, never synthesized in C emit!).
        on_err_drops: Vec<LocalId>,
        /// Filled by `laser-verify` when ALL callee `requires:` clauses are proved at this call site!
        /// When `false` and the callee has non-empty `requires:`, `emit.rs` emits call-site guards.
        requires_unchecked: bool,
        site_id: u32,
        span: Span,
    },
    BuiltinCall {
        dst: Option<LocalId>,
        name: String,
        args: Vec<(ParamMode, PureExpr)>,
        /// Explicit RAII drops executed in reverse lexical order if this call propagates an error.
        on_err_drops: Vec<LocalId>,
        /// Filled by `laser-verify` when ALL imported callee `requires:` clauses are proved here!
        requires_unchecked: bool,
        site_id: u32,
        span: Span,
    },
    If {
        cond: PureExpr,
        then_body: Vec<IrStmt>,
        else_body: Vec<IrStmt>,
        span: Span,
    },
    ForCounted {
        iv: LocalId,
        start: PureExpr,
        end: PureExpr,
        invariants: Vec<PureExpr>,
        body: Vec<IrStmt>,
        span: Span,
    },
    While {
        cond: PureExpr,
        /// For a lowered condition, the body prefix through the exit
        /// branch. Pilot checks invariants only when this guard passes.
        guard_len: usize,
        invariants: Vec<PureExpr>,
        decreases: Option<PureExpr>,
        body: Vec<IrStmt>,
        span: Span,
    },
    WithLock {
        root: LocalId,
        mutable: bool,
        binding: LocalId,
        init_call: Option<Box<IrStmt>>,
        out_dst: Option<LocalId>,
        body: Vec<IrStmt>,
        span: Span,
    },
    Match {
        scrutinee: PureExpr,
        sum: SumId,
        arms: Vec<IrMatchArm>,
        span: Span,
    },
    /// Exhaustive integer/byte `match` lowered directly to ISO C11 `switch` (`LLP 0015.000 §2`).
    /// Duplicate case values are rejected during elaboration (`LSR0115`).
    SwitchInt {
        scrutinee: PureExpr,
        arms: Vec<IrIntArm>,
        default: Vec<IrStmt>,
        span: Span,
    },
    Return {
        value: Option<PureExpr>,
        span: Span,
    },
    Give {
        value: PureExpr,
        span: Span,
    },
    Fail {
        value: PureExpr,
        span: Span,
    },
    Tailcall {
        callee_name: String,
        callee_id: Option<FnId>,
        args: Vec<(ParamMode, PureExpr)>,
        span: Span,
    },
    /// Explicit RAII drop inserted in `TypedIR` during elaboration (`LLP 0014 §1.1`).
    /// Never synthesized ad-hoc in C codegen so Pilot, ASan/UBSan, Sunfish hashes, and
    /// future lift-back checkers observe the exact same cleanup operations!
    DropLocal {
        local: LocalId,
        span: Span,
    },
    Break(Span),
    Continue(Span),
}

#[derive(Clone, Debug)]
pub struct IrMatchArm {
    pub variant: Option<u32>,
    pub bindings: Vec<LocalId>,
    pub body: Vec<IrStmt>,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct IrIntArm {
    pub values: Vec<i128>,
    pub body: Vec<IrStmt>,
    pub span: Span,
}

/// Top-level `const` item (`LLP 0015.000 §1`): scalar constants fold directly to `TypedIR`
/// immediates; ROM byte slices emit a single module-scope `const uint8_t[]` symbol!
#[derive(Clone, Debug)]
pub enum ConstVal {
    F32(u32),
    F64(u64),
    Int(i128),
    Bool(bool),
    Byte(u8),
    RomBytes(Vec<u8>),
}

#[derive(Clone, Debug)]
pub struct ConstDef {
    pub name: String,
    pub is_pub: bool,
    pub ty: Ty,
    pub value: ConstVal,
    pub span: Span,
}

#[derive(Clone, Debug)]
pub struct ImportedRomMeta {
    pub defining_mod: String,
    pub name: String,
    pub len: u32,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug)]
pub struct OperationOrigin {
    pub template: String,
    pub target: String,
}

/// @ref LLP 0046.040.002.000#review-revision — ordered whole
/// parameter slots. No representation in the runtime calling convention.
#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub struct Validation {
    pub validator: FnId,
    pub inputs: Vec<LocalId>,
}

#[derive(Clone, Debug)]
pub struct IrFunction {
    pub id: FnId,
    /// Static K specialization only. Ordinary and synthesized functions use None.
    pub operation: Option<Box<OperationOrigin>>,
    pub name: String,
    pub is_pub: bool,
    pub export_abi: bool,
    pub params: Vec<LocalId>,
    pub ret_ty: Ty,
    pub facets: FacetSet,
    pub certify: CertifySet,
    pub validated: Vec<Validation>,
    pub view_method: bool,
    pub requires: Vec<PureExpr>,
    pub ensures: Vec<PureExpr>,
    pub locals: Vec<LocalDecl>,
    pub body: Vec<IrStmt>,
    pub header_span: Span,
    pub span: Span,
}

impl IrFunction {
    /// @ref LLP 0043.043.000#length-evidence — only after Law 1a.
    pub fn returns_window(&self) -> bool {
        matches!(self.ret_ty, Ty::Slice { writable: false, .. })
            && self.params.iter().any(|p| self.locals[p.0 as usize].is_project)
    }
}

#[derive(Clone, Debug)]
pub struct ImportedFnMeta {
    pub module: String,
    pub name: String,
    pub params: Vec<(String, ParamMode, Ty, bool)>,
    pub ret_ty: Ty,
    pub facets: FacetSet,
    pub certify: CertifySet,
    /// Parameter-indexed (`LocalId(param_idx)`) canonical preconditions & postconditions (`LLP 0018.000 §1.1`).
    pub requires: Vec<PureExpr>,
    pub ensures: Vec<PureExpr>,
}

/// Complete checked `TypedIR` module produced by total elaboration (`laser-ir`).
#[derive(Clone, Debug)]
pub struct IrModule {
    /// K modules permit declared imports and typed operations only.
    pub closed_calls: bool,
    /// Concrete only when this module actually depends on the target.
    pub pointer_width: Option<crate::PointerWidth>,
    pub name: String,
    pub source: String,
    pub consts: Vec<ConstDef>,
    pub imported_roms: Vec<ImportedRomMeta>,
    pub records: Vec<RecordDef>,
    pub sums: Vec<SumDef>,
    pub aggregate_order: Vec<crate::aggregates::Aggregate>,
    pub functions: Vec<IrFunction>,
    pub imported_fns: Vec<ImportedFnMeta>,
    pub externs: Vec<(String, FacetSet)>,
    pub diagnostics: Vec<Diagnostic>,
}

impl IrModule {
    pub fn has_errors(&self) -> bool {
        self.diagnostics
            .iter()
            .any(|d| d.severity == crate::types::Severity::Error)
    }

    pub fn validate_record_slots(&self) -> Result<(), String> {
        crate::shared_records::validate(self)?;
        self.validate_k_statements()?;
        let check = |ty| {
            if let Ty::Record(id) = ty {
                if RecordDef::resolved(&self.records, id).is_none() {
                    return Err(format!("{}: unresolved record layout {}", self.name, id.0));
                }
            }
            Ok(())
        };
        for f in &self.functions {
            check(f.ret_ty)?;
            for l in &f.locals {
                check(l.ty)?;
            }
        }
        for f in &self.imported_fns {
            check(f.ret_ty)?;
            for (_, _, ty, _) in &f.params {
                check(*ty)?;
            }
        }
        Ok(())
    }

    /// @ref LLP 0043.012#second-revision — typed K matches reach the same
    /// coverage and binding checks at the proof and emission boundaries.
    pub fn validate_k_matches(&self) -> Result<(), String> {
        self.validate_k_statements()
    }

    /// @ref LLP 0043.014#execution-and-proof — recheck projections
    /// before serializing proofs and before selecting compiled artifacts.
    pub fn validate_k_statements(&self) -> Result<(), String> {
        // @ref LLP 0046.012#revision — revalidate the request and all
        // private placement restrictions at proof and artifact boundaries.
        if self.records.iter().any(|r| !r.matches_layout_request()
            || (r.has_fixed_field() && r.align > 8 && !r.natural_fixed_layout())) {
            return Err(format!("{}: record layout differs from request", self.name));
        }
        if self.records.iter().any(|r| r.layout_request.is_some() && r.has_fixed_field()) {
            let mut diags = vec![];
            crate::fixed_fields::check(self, &mut diags);
            if !self.closed_calls || !diags.is_empty() {
                return Err(format!("{}: explicit scratch requires private K storage", self.name));
            }
        }
        if !self.closed_calls {
            return Ok(());
        }
        for r in &self.records {
            if r.has_fixed_field() && !r.natural_fixed_layout() {
                return Err(format!("{}: invalid fixed record layout for {}",self.name,r.name));
            }
        }
        for f in &self.functions {
            let invalid = || format!("{}: invalid K match in {}", self.name, f.name);
            let mut work = vec![&f.body];
            let mut bound = std::collections::BTreeSet::new();
            while let Some(body) = work.pop() {
                for stmt in body {
                    match stmt {
                        IrStmt::FixedAsSlice { .. }
                            if stmt.fixed_view_len(&f.locals, &self.records).is_none() =>
                        {
                            return Err(format!(
                                "{}: invalid fixed field projection in {}",
                                self.name, f.name
                            ));
                        }
                        IrStmt::If {
                            then_body,
                            else_body,
                            ..
                        } => work.extend([then_body, else_body]),
                        IrStmt::While { body, .. }
                        | IrStmt::ForCounted { body, .. }
                        | IrStmt::WithLock { body, .. } => work.push(body),
                        IrStmt::SwitchInt { arms, default, .. } => {
                            work.push(default);
                            work.extend(arms.iter().map(|a| &a.body));
                        }
                        IrStmt::Match {
                            scrutinee,
                            sum,
                            arms,
                            ..
                        } => {
                            let def = self.sums.get(sum.0 as usize).ok_or_else(invalid)?;
                            if def.id != *sum
                                || scrutinee.ty() != Ty::Sum(*sum)
                                || arms.is_empty()
                                || arms.len() != def.variants.len()
                            {
                                return Err(invalid());
                            }
                            let mut seen = vec![false; arms.len()];
                            for arm in arms {
                                let tag = arm.variant.ok_or_else(invalid)? as usize;
                                let variant = def.variants.get(tag).ok_or_else(invalid)?;
                                if variant.tag as usize != tag
                                    || seen[tag]
                                    || variant.fields.len() != arm.bindings.len()
                                {
                                    return Err(invalid());
                                }
                                seen[tag] = true;
                                for (id, (_, ty)) in arm.bindings.iter().zip(&variant.fields) {
                                    let l = f.locals.get(id.0 as usize).ok_or_else(invalid)?;
                                    if l.id != *id
                                        || l.ty != *ty
                                        || l.is_mut
                                        || l.is_param
                                        || l.is_temp
                                        || l.span.start != arm.span.start
                                        || !bound.insert(*id)
                                    {
                                        return Err(invalid());
                                    }
                                }
                                work.push(&arm.body);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    }

    pub fn record(&self, id: RecordId) -> &RecordDef {
        &self.records[id.0 as usize]
    }

    pub fn sum(&self, id: SumId) -> &SumDef {
        &self.sums[id.0 as usize]
    }

    pub fn func(&self, id: FnId) -> &IrFunction {
        &self.functions[id.0 as usize]
    }

    pub fn type_defs(&self) -> crate::aggregates::TypeDefs<'_> {
        crate::aggregates::TypeDefs {
            records: &self.records,
            sums: &self.sums,
        }
    }
}
