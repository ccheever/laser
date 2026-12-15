//! Single authoritative C11 parameter-passing ABI table (`LLP 0017.000 §1.1`).
//!
//! Shared across `emit.rs`, `emit_expr.rs`, `ffi.rs`, and `laser-sunfish` `.lsri` hashing so
//! caller, callee, C `.h` header, Rust `.rs` wrapper, and cached object files ALWAYS agree!
//!
//! Rules (`LLP 0017.000 §1.1` Pass 2):
//! - `MutPtr` (`T *`, ZERO `restrict` in Phase 3.5):
//!   - `ParamMode::InOut` on `Scalar`, `Record`, `Sum`, `FixedArray`, `Arena*`, or `Pool`.
//!   - `ParamMode::Out` on `Scalar`, Copy `Record` (no `Sum`), or `FixedArray` ONLY
//!     (`out` on `Arena*`/`Pool`/`AffineRaii`/`LinearProtocol`/`Sum` is rejected at Tier 0!).
//! - `ConstPtr` (`const T *`): exact preservation of `is_large_in_record` (`ParamMode::In` on
//!   `Record` with `size > 16`, `FixedArray` with `size > 16`, `Arena*`, or `Pool`).
//! - `ByVal` (`T`): all other `in`/`move` values and 2-word `Slice`/`MutSlice`/`SlabView`
//!   descriptors (`MutSlice` mutates through `.ptr`; descriptor rebinding rejected at Tier 0!).
//!
//! @ref LLP 0017.000#11-decision-1--sound-inoutout-lowering-ownership-rules-trap-semantics--byte-range-export-disjointness — ParamPassing ABI

use laser_ir::*;
use laser_syntax::ParamMode;

#[derive(Copy, Clone, Debug, Eq, PartialEq, Hash)]
pub enum ParamPassing {
    ByVal,
    ConstPtr,
    MutPtr,
}

impl ParamPassing {
    #[inline]
    pub const fn is_ptr(self) -> bool {
        matches!(self, Self::ConstPtr | Self::MutPtr)
    }

    #[inline]
    pub const fn tag(self) -> &'static str {
        match self {
            Self::ByVal => "val",
            Self::ConstPtr => "cptr",
            Self::MutPtr => "mptr",
        }
    }
}

/// Authoritative parameter passing convention for `(ty, mode)` across all emitters & `.lsri`!
pub fn c_param_passing(ty: Ty, mode: ParamMode, records: &[RecordDef]) -> ParamPassing {
    match ty {
        Ty::Slice { .. } | Ty::SlabView(_) | Ty::RowEdit(_) => ParamPassing::ByVal,
        Ty::Arena(_) | Ty::ArenaScalar(_) | Ty::ArenaHandle(_) | Ty::Pool(_) => match mode {
            ParamMode::In => ParamPassing::ConstPtr,
            ParamMode::InOut => ParamPassing::MutPtr,
            ParamMode::Move => ParamPassing::ByVal,
            ParamMode::Out => ParamPassing::ByVal, // Tier-0 error LSR1011; never lowered as MutPtr
        },
        Ty::Record(rid) => match mode {
            ParamMode::In => {
                let sz = RecordDef::resolved(records, rid)
                    .expect("record layout must be resolved before ABI selection")
                    .size;
                if sz > 16 {
                    ParamPassing::ConstPtr
                } else {
                    ParamPassing::ByVal
                }
            }
            ParamMode::InOut => ParamPassing::MutPtr,
            ParamMode::Out => {
                if records
                    .get(rid.0 as usize)
                    .is_some_and(|r| r.ownership == OwnershipKind::Copy)
                {
                    ParamPassing::MutPtr
                } else {
                    ParamPassing::ByVal // Tier-0 error LSR1011
                }
            }
            ParamMode::Move => ParamPassing::ByVal,
        },
        Ty::FixedArray { elem, len } => match mode {
            ParamMode::In => {
                let (sz, _) = elem.size_align();
                if sz.saturating_mul(len) > 16 {
                    ParamPassing::ConstPtr
                } else {
                    ParamPassing::ByVal
                }
            }
            ParamMode::InOut | ParamMode::Out => ParamPassing::MutPtr,
            ParamMode::Move => ParamPassing::ByVal,
        },
        Ty::Sum(_) => match mode {
            ParamMode::InOut => ParamPassing::MutPtr,
            _ => ParamPassing::ByVal, // `out Sum` is Tier-0 error LSR1011
        },
        Ty::Scalar(_) | Ty::Handle(_) | Ty::V128U8 | Ty::V256U8 => match mode {
            ParamMode::InOut | ParamMode::Out => ParamPassing::MutPtr,
            ParamMode::In | ParamMode::Move => ParamPassing::ByVal,
        },
        _ => ParamPassing::ByVal,
    }
}
