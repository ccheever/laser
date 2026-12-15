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
K callers use named functions for operators and conversions. Rust const
evaluation and trait syntax are outside the K API.

## Values and derived traits

The [adapter](oracle/adapter/lib.rs) implements equality, ordering,
key projection, hashing and defaults with runtime K calls. The generator
keeps Rust's nominal declarations, Clone and Copy. Rust formats Debug
text using K projections for scalars, geometry and Available. Rust derives
Debug directly on fieldless enums and FlexItem. Available crosses the ABI
as a tag and a raw count because its K record contains an enum.

[The comparison suite](oracle/traits.rs) links the original crate and
the adapter together. It checks both Debug formats, pairwise comparisons,
default values and each field of the hash input. A reference Hasher
captures the Rust derives' signed field writes and zero-pads to four words.
It folds those words from zero with XOR followed by wrapping multiplication
by 1099511628211. The adapter sends one K digest to the caller's Hasher.
An arbitrary Rust Hasher can therefore produce a different digest from
the original derive. The comparison checks the documented fold and field
order, with no promise of interchangeable hash streams.

| Operation in K | Representation or helper |
|---|---|
| Copy and Clone | By-value scalars and records |
| Equality | `==` on scalar values, rounding, diagnostics and rule flags. Use `lu_equal` on two keys of the same geometry or availability type |
| Ordering | Signed comparison of raw counts. `lu_order` returns -1, 0 or 1 for an i64 pair. Sign-extend units with `as_i64` |
| Default | `lu_default_unit`, `lu_default_wide` or `lu_default_size`, `lu_default_point`, `lu_default_rect`, `lu_default_sides`, `lu_default_available` |
| Hash | Pass a same-type key and caller seed to `lu_hash`. The result is specific to K and does not reproduce any Rust Hasher's bytes |
| Debug | Inspect a scalar, tag or LuFlex fields directly. `lu_scalar_key`, `lu_size_key`, `lu_point_key`, `lu_rect_key`, `lu_sides_key` expose signed fields in declaration order, zero-padded to four words. `lu_available_key` gives tag 0, 1 or 2 and the raw count for Definite only. These are structured values. Rust retains its own text formatting |

## Build and ownership

Join `types.lsrk`, `lib.lsrk`, then `distribution.lsrk` in that order.
K implements rounding locally, including the four modes used from libm.
Native distribution owns the size and freeze arenas and releases them at
return. Status 4 delivers results after clamping a factor. Invalid buffer
lengths (5), invalid rounding (6) and insufficient storage (8) are refusals.
For the freestanding Wasm build, `oracle/wasm.py` specializes three arena
declarations to checked K stack arrays in scratch. The limit is 4,096 rows.
`wasm_runtime.lsrk` implements the wide product. The C shim adapts LLVM's
`__multi3` return convention.

The audit joins unchanged `vendor/base/{text,radix}.lsrk` from base 003,
then `types.lsrk`, the audit text, source, typed, table and output modules
in that order, then `unit_throughout.lsrk`. The host supplies
files and Rust compiler dumps. K scans the pinned Rust sources and typed
trees, groups sites, compares inventories and emits the verdict. The full
workspace scan runs natively. It tests the original Rust policy and makes
no claim about detecting floats in K source.

The reference is the unmodified Rust package. In a separate scratch copy,
Cargo selects `oracle/adapter/lib.rs` as the library and leaves the original
source files available to the scanner. Rust handles argument translation,
column buffers and the returned Vec. The handwritten runtime methods
call generated K bindings. The adapter reads constants from K literals
and obtains the conversion table from the compiled K library. Eight
functions lose const evaluation across this boundary. These are
`LayoutUnit::{from_raw, raw, add, sub}` and the `from_raw` and `raw`
methods on LayoutSum and LayoutPos. The tested dependents use them at
runtime. Code using them in a const context cannot use the adapter.

## Reproduction

Run from this directory or pass the script's path to Bash. Set `LASER`
and `LASER_LEAN_CHECK` to the pinned executables and `CARGO_TARGET_DIR`
and `LASER_CACHE_DIR` to writable locations. Clang, Python 3, Node and
wasm-ld must be on PATH. Set `CC` to override the native compiler. The
script selects a clang with wasm32 support on PATH unless `LASER_WASM_CC`
is set. The example commands assume these variables are already configured.

```bash
bash check.sh k
bash check.sh
```

The first command builds both native K libraries, runs local tests,
allocation faults, the committed review vectors and the Wasm checks.
All implementation data, including the conversion table, is in K.
This command needs neither a Rust tree nor Cargo.

The full command also needs `RUST_TREE` pointing to the Exact3 checkout,
its pinned Rust toolchain and Cargo, and the `K_PIN` and `EXACT3_PIN`
revision strings (or the corresponding pin files under `KPORT`). The
compiler pin file takes precedence over a stale `K_PIN`. Cargo
builds and tests run with `--offline --locked`. To avoid unrelated Git
dependencies the scripts copy the participating packages into fresh
reduced workspaces, check resolved versions against the pinned lockfile
and keep each workspace's Cargo outputs separate.

The script prints its fresh output directory under `CARGO_TARGET_DIR`.
It regenerates the test streams and writes hashes, both pins, tool versions,
commands, counts and residual checks to [evidence.json](evidence.json).
The recorder links the stock Rust package and runs the unchanged arithmetic
tests against a logging proxy. It regenerates and checks the committed
`oracle/edges.lsrk` and compact `oracle/audit_edges.lsrk` fixtures.
Audit instrumentation runs on a scratch copy.
The raw audit hash includes host-specific compiler spans. The separate
ignored Rust audit fails on this pin. The full check records its exit and
requires K to reproduce the entire report. Run `bash check.sh hourly`
to see the failing stock test separately. The optional `bash check.sh bench`
prints five paired samples for one 32-item flex workload.

Excluded scaffolding comprises 2,335 lines of top-level oracle code,
including 226 lines of generated edge fixtures, 348 lines under
`oracle/adapter/` (286 Rust, 36 Python, 26 shell) and the 81-line
`check.sh`. Generated bindings, scratch vectors, logs and CSV data are
excluded. See [audit response](AUDIT-RESPONSE.md) for the regression
cases and reporting limits.
