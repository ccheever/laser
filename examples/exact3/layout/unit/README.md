# Exact3 layout units in Laser K

Experimental port of exact-layout-unit at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
See [coverage](coverage.csv) for implementation status. All coordinates are
signed raw counts of 1/64 CSS pixel. Every bit pattern is legal. The interface
below uses K values throughout. There is no Rust object behind a unit.

| Rust | K interface | Owner |
|---|---|---|
| SCALE, LayoutUnit::SCALE, FIT_ALLOWANCE, fits | LU_SCALE, LU_FIT_ALLOWANCE, lu_fits | K constants and comparison |
| LayoutUnit, ZERO, MIN, MAX, from_raw, raw | i32, LU_ZERO, LU_MIN, LU_MAX, lu_from_raw, lu_raw | K scalar |
| add, sub, Add::add, Sub::sub, Output | lu_add, lu_sub returning i32 | K saturates |
| from_f32, from_f64, saturating_from_f64, to_f64 | lu_quantize32, lu_quantize, lu_saturating, lu_pixels | K rounds and diagnoses |
| LayoutSum, ZERO, from_raw, raw, add_unit, sub_unit, saturate_to_unit | i64, LU_SUM_ZERO, lu_sum_from_raw, lu_sum_raw, lu_sum with subtract flag, lu_narrow | K saturates at each width |
| LayoutPos, from_raw, raw | i64, lu_pos_from_raw, lu_pos_raw | K scalar |
| LayoutSize {width,height}, LayoutPoint {x,y}, LayoutRect {x,y,width,height}, LayoutSides {top,right,bottom,left} | LuSize, LuPoint, LuRect, LuSides with matching i32 fields | K value records |
| Available::{Definite(unit), MinContent, MaxContent} | LuAvailable with LuAvailability tag and raw field, default MaxContent | K tagged value |
| Rounding::{Trunc, Floor, Ceil, NearestAway} | LU_TRUNC, LU_FLOOR, LU_CEIL, LU_NEAREST (0 through 3) | K validates modes |
| UnitDiagnostic::{NanInput, ZeroDenominator, Saturated, FactorClamped, NeedsIntrinsicSize} | LU_NAN_INPUT, LU_EMPTY_DENOMINATOR, LU_SATURATED, LU_FACTOR_CLAMPED, LU_NEEDS_INTRINSIC | K status, zero means None |
| mul_div, resolve_percent, percent_px, eval_calc_f64 | lu_mul_div, lu_resolve, lu_percent, lu_eval_calc | K owns intermediates and LuResult {raw,diagnostic} |
| snap_edge, snap_span | lu_snap_edge, lu_snap returning LuSpan {origin,extent,valid} | K composes before narrowing, invalid scale returns valid=0 in place of assertion |
| ConversionSite {site,rounding,source}, CONVERSION_TABLE | LuConversionSite, lu_conversion and LU_CONVERSION_COUNT | K static UTF-8 text with byte ranges and rounding |
| DistributionRule::{PerItemTrunc,CumulativeFloor} | false, true for cumulative | K bool |
| FlexItem {base,min,max,grow,shrink} | LuFlex {base,lower,upper,grow,shrink}, lu_item | K packs rows |
| distribute_phase, resolve_flexible_lengths | lu_distribute, lu_flex | K allocates and fills ordered sizes, manages freeze state, reports refusal and releases scratch |

Checked conversions succeed only for diagnostic zero. mul_div also publishes
the clamped raw value on overflow. K callers own their input values and any
published output. The ABI caller supplies disjoint input and delivery buffers.
Length or allocation failure publishes nothing. Discard the call on a trap.
Derived scalar traits use ordinary by-value copies, signed comparisons and raw
keys. K callers use named functions for operators and conversions. Rust const
evaluation and trait syntax are outside the K API.

The unmodified Rust package is the reference. Rust files under oracle/ are
test drivers only. The audit's inputs include Rust sources and compiler dumps.
The host provides filesystem and compiler I/O. K owns the scan and verdict.
Run `bash oracle/check.sh` from this directory after sourcing the lane environment.
