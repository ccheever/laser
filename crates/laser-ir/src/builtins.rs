//! Typed pure builtin intrinsic registry (`LLP 0027.000` Step 12.0c + Step 12.1).
//!
//! Centralizes exact arity, parameter types, return type, and conservative integer output bounds
//! `(lo, hi)` for pure trap-free builtins (`ctz32`, `ctz64`, `v128_*`, `f64_*`) so `laser-ir`
//! elaboration, `laser-verify` (both Tier-1 Octagons AND Lean `CheckIr` `CStmt.havoc`),
//! `laser-pilot` (including 4th-arm `--eval-trace`), and `laser-emit-c` stay 100% locked together
//! with zero new `IrStmt` variants and zero changes to `lean/`.
//!
//! @ref LLP 0027.000#summary — typed pure builtin intrinsic registry

use crate::types::{ScalarTy, Ty};

/// Static signature & conservative scalar havoc bounds for a pure trap-free builtin.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct PureBuiltinSpec {
    pub name: &'static str,
    pub params: &'static [Ty],
    pub ret: Ty,
    /// Optional tight integer range `(lo, hi)` guaranteed by BOTH Pilot and C11 for scalar outputs.
    pub int_bounds: Option<(i128, i128)>,
}

const U8: Ty = Ty::Scalar(ScalarTy::U8);
const U32: Ty = Ty::Scalar(ScalarTy::U32);
const I32: Ty = Ty::Scalar(ScalarTy::I32);
const U64: Ty = Ty::Scalar(ScalarTy::U64);
const F32: Ty = Ty::Scalar(ScalarTy::F32);
const F64: Ty = Ty::Scalar(ScalarTy::F64);
const BOOL: Ty = Ty::Scalar(ScalarTy::Bool);
const V128: Ty = Ty::V128U8;
const V256: Ty = Ty::V256U8;

pub const PURE_BUILTINS: &[PureBuiltinSpec] = &[
    // Scalar bit-scan intrinsics (`LLP 0027.000` Step 12.0c): total (`ctz32(0) == 32`, `ctz64(0) == 64`).
    PureBuiltinSpec {
        name: "ctz32",
        params: &[U32],
        ret: U32,
        int_bounds: Some((0, 32)),
    },
    PureBuiltinSpec {
        name: "ctz64",
        params: &[U64],
        ret: U32,
        int_bounds: Some((0, 64)),
    },
    // @ref LLP 0027.000#summary — same inclusive bound for leading zeros, including zero input.
    PureBuiltinSpec {
        name: "clz32",
        params: &[U32],
        ret: U32,
        int_bounds: Some((0, 32)),
    },
    PureBuiltinSpec {
        name: "clz64",
        params: &[U64],
        ret: U32,
        int_bounds: Some((0, 64)),
    },
    // @ref LLP 0043.043.004#arithmetic-argument — inclusive, even at all ones.
    PureBuiltinSpec {
        name: "popcnt32",
        params: &[U32],
        ret: U32,
        int_bounds: Some((0, 32)),
    },
    PureBuiltinSpec {
        name: "popcnt64",
        params: &[U64],
        ret: U32,
        int_bounds: Some((0, 64)),
    },
    // @ref LLP 0049.012.000#revision — ordinary words, no assumed range.
    PureBuiltinSpec {
        name: "u8x8_popcnt",
        params: &[U64],
        ret: U64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "u8x8_add_wrap",
        params: &[U64, U64],
        ret: U64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "u8x8_sum",
        params: &[U64],
        ret: U64,
        int_bounds: None,
    },
    // @ref LLP 0049.013.000#revision — independent packed lanes, low bits first.
    PureBuiltinSpec {
        name: "u8x8_pair_sum",
        params: &[U64],
        ret: U64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "u16x4_pair_sum",
        params: &[U64],
        ret: U64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "u16x4_add_wrap",
        params: &[U64, U64],
        ret: U64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "u32x2_add_wrap",
        params: &[U64, U64],
        ret: U64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "u16x4_sum",
        params: &[U64],
        ret: U64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "u32x2_sum",
        params: &[U64],
        ret: U64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "f64_floor",
        params: &[F64],
        ret: F64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "f64_trunc",
        params: &[F64],
        ret: F64,
        int_bounds: None,
    },
    // Portable 128-bit SIMD pure value ops (`LLP 0027.000` Step 12.1 — zero Lean IR nodes!).
    PureBuiltinSpec {
        name: "v128_splat_u8",
        params: &[U8],
        ret: V128,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v128_splat_u16_le",
        params: &[U32],
        ret: V128,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v128_and",
        params: &[V128, V128],
        ret: V128,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v128_cmpeq_u8",
        params: &[V128, V128],
        ret: V128,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v128_cmpeq_u16_le",
        params: &[V128, V128],
        ret: V128,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v128_le_u8",
        params: &[V128, V128],
        ret: V128,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v128_zext_lo_u8_u16",
        params: &[V128],
        ret: V128,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v128_zext_hi_u8_u16",
        params: &[V128],
        ret: V128,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v128_all_highbit",
        params: &[V128],
        ret: BOOL,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v128_first_msb_u8",
        params: &[V128],
        ret: U32,
        int_bounds: Some((0, 16)),
    },
    PureBuiltinSpec {
        name: "v128_movemask_msb",
        params: &[V128],
        ret: U32,
        int_bounds: Some((0, 65535)),
    },
    // Portable 256-bit SIMD pure value ops (`LLP 0030.000` Step 15.1 — zero Lean IR nodes!).
    PureBuiltinSpec {
        name: "v256_splat_u8",
        params: &[U8],
        ret: V256,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v256_splat_u16_le",
        params: &[U32],
        ret: V256,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v256_or",
        params: &[V256, V256],
        ret: V256,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v256_and",
        params: &[V256, V256],
        ret: V256,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v256_cmpeq_u8",
        params: &[V256, V256],
        ret: V256,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v256_cmpeq_u16_le",
        params: &[V256, V256],
        ret: V256,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v256_le_u8",
        params: &[V256, V256],
        ret: V256,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v256_all_ascii",
        params: &[V256],
        ret: BOOL,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v256_all_highbit",
        params: &[V256],
        ret: BOOL,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v256_zext_u8_u16",
        params: &[V128],
        ret: V256,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "v256_first_msb_u8",
        params: &[V256],
        ret: U32,
        int_bounds: Some((0, 32)),
    },
    PureBuiltinSpec {
        name: "v256_movemask_msb",
        params: &[V256],
        ret: U32,
        int_bounds: None,
    },
    // @ref LLP 0040.000#binary32 — bit observations canonicalize NaNs.
    PureBuiltinSpec {
        name: "f32_to_bits",
        params: &[F32],
        ret: U32,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "f32_from_bits",
        params: &[U32],
        ret: F32,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "f32_sqrt",
        params: &[F32],
        ret: F32,
        int_bounds: None,
    },
    // Existing IEEE-754 / JS numeric builtins (kept typed alongside the new intrinsics!).
    PureBuiltinSpec {
        name: "f64_to_bits",
        params: &[F64],
        ret: U64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "f64_from_bits",
        params: &[U64],
        ret: F64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "f64_to_js_i32",
        params: &[F64],
        ret: I32,
        int_bounds: None,
    },
    // @ref LLP 0038.004#narrowing — round once at an explicit storage boundary.
    PureBuiltinSpec {
        name: "f64_to_f32",
        params: &[F64],
        ret: Ty::Scalar(ScalarTy::F32),
        int_bounds: None,
    },
    // @ref LLP 0038.002#widening — keep existing f32 storage and add in f64.
    PureBuiltinSpec {
        name: "f32_to_f64",
        params: &[Ty::Scalar(ScalarTy::F32)],
        ret: F64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "i32_to_f64",
        params: &[I32],
        ret: F64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "u32_to_f64",
        params: &[U32],
        ret: F64,
        int_bounds: None,
    },
    // @ref LLP 0040.000#numeric-conversions — no inferred interval or precision claims.
    PureBuiltinSpec {
        name: "i64_to_f64",
        params: &[Ty::Scalar(ScalarTy::I64)],
        ret: F64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "f64_to_i32_sat",
        params: &[F64],
        ret: I32,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "f64_to_i64_sat",
        params: &[F64],
        ret: Ty::Scalar(ScalarTy::I64),
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "f64_round",
        params: &[F64],
        ret: F64,
        int_bounds: None,
    },
    // @ref LLP 0038.010#square-root — binary64 only, no integer range fact.
    PureBuiltinSpec {
        name: "f64_sqrt",
        params: &[F64],
        ret: F64,
        int_bounds: None,
    },
    PureBuiltinSpec {
        name: "f64_fmod",
        params: &[F64, F64],
        ret: F64,
        int_bounds: None,
    },
];

/// Look up a pure typed builtin by name.
pub fn lookup_pure_builtin(name: &str) -> Option<&'static PureBuiltinSpec> {
    // @ref LLP 0041.005#checked-windows — internal, total, no surface name.
    if name == "$equal_bytes" {
        const BYTES: Ty = Ty::Slice { elem: ScalarTy::U8, writable: false };
        return Some(&PureBuiltinSpec {
            name: "$equal_bytes", params: &[BYTES, BYTES], ret: BOOL, int_bounds: None,
        });
    }
    lookup_source_builtin(name)
}

pub(crate) fn lookup_source_builtin(name: &str) -> Option<&'static PureBuiltinSpec> {
    PURE_BUILTINS.iter().find(|spec| spec.name == name)
}

/// Return tight conservative `(lo, hi)` integer bounds for a builtin's scalar return value, if any.
pub fn pure_builtin_int_bounds(name: &str) -> Option<(i128, i128)> {
    lookup_pure_builtin(name).and_then(|spec| spec.int_bounds)
}
