# Tile IR reference semantics (TC1)

[observed] This document specifies the implemented `laser-tile` reference in
`src/`, under [LLP 0010 §5.7.4](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#574-if-the-tile-compiler-is-built).
It is a contract for an **instantiation**, including its chosen schedule. It
claims neither device equivalence nor a Lean theorem. No external crates,
unsafe code, GPU, or host toolchain subprocess is used by the reference.

## Execution boundary and public API

`parse(&str) -> Result<Kernel>` and `print(&Kernel) -> String` implement the
text form. `instantiate(&Kernel, &Parameters) -> Result<Instance>` validates
and clones the kernel, producing an immutable checked boundary. `Instance`
exposes its kernel, parameters, grid, resolved buffer/value types, and
compile-time expression evaluation. `interpret(&Instance, &mut Buffers)` runs
it. All failures are `Diagnostic { code, message }`; parser diagnostics include
1-based line and byte-column. Validation diagnoses the buffer, axis, expected
layout/type, and offending bound or expression where applicable.

`Parameters` is a map from names to positive i64 constants. Supply exactly the
names declared in `params`. These include both problem sizes and schedule
sizes; nothing chooses them implicitly. Buffer, tile, and grid extents are
positive, statically evaluated expressions. Non-unit explicit tile dimensions
must refer to a named parameter (`E_SCHEDULE`); literal `1` permits vectors,
scalars, and reduced axes. Constants such as the q4 block width 32 can appear
in expressions like `BB * 32`. The example schedules are test inputs, not IR
defaults. Zero-sized buffers are currently excluded.

The host binding for each parameter buffer is one owned `Buffer` with the exact
element type and number of elements. No missing or extra bindings are accepted.
These checks complete before any output mutation. Buffers are distinct owned
vectors; aliasing a read buffer with a write buffer is not expressible. A
runtime arithmetic failure can leave earlier output tiles written; execution
is not transactional. Allocation failure follows Rust's normal allocation
behavior, rather than producing an IR diagnostic.

## Data and ownership

All buffers and values are row-major 2-D arrays. A vector uses `[1,N]` or
`[N,1]`; a scalar tile uses `[1,1]`. Elements are `f32`, `f16`, `bf16`, `i32`,
`u8`, or packed `q4b32` blocks. F16/BF16 host vectors contain raw u16 bits;
Q4B32 vectors contain `Q4Block` values. Buffer indexing is `r * columns + c`.
Packed buffer columns count **blocks**, not individual weights.

A write buffer declares an ownership tile `[T0,T1]`. Its required iteration
grid is `[ceildiv(D0,T0),ceildiv(D1,T1)]`, where D is its buffer shape. All write
buffers must require the same grid. At least one write buffer is required.
Exactly one program runs for every grid coordinate `(pid0,pid1)`. The reference
visits pid0 ascending, with pid1 ascending inside it; tile elements are visited
row ascending, then column ascending. Programs cannot load write buffers or
store read buffers.

A tile access gives an **origin**, with local `[r,c]` coordinates implicit.
The accessed element is `buffer[origin0+r,origin1+c]`. Every store's value must
have exactly its buffer's element type and ownership tile shape. Each origin
must normalize to precisely `pid0*T0` and `pid1*T1`, respectively. Constants,
other program axes, and loop indices cannot occur in the normalized store
origin. The rule also applies to singleton grid axes: spell their origin as
`pid0*1` (or `pid0`), rather than literal zero. `E_STORE_OWNERSHIP` rejects any
other map, including an offset of one. Distinct programs therefore write
nonoverlapping rectangles, even at edges.

There is exactly one top-level store per output buffer. Stores inside loops
and duplicate stores are rejected (`E_STORE`). This small subset ensures each
output element is written once; intermediate accumulation uses carried tiles.
There are no atomics, split-K writers, buffer views, arbitrary strides, or
inter-program communication.

## Compile-time and affine expressions

Expressions support signed i64 literals, declared constant names, `+`, `-`,
`*`, parentheses, and `ceildiv(a,b)`. Multiplication binds more tightly than
addition/subtraction, which associate left. Unary minus binds most tightly.
`ceildiv` requires compile-time `a >= 0`, `b > 0`, and computes quotient plus
one if the remainder is nonzero. Shapes, grid, and loop endpoints contain
only compile-time expressions. All integer expression evaluation is checked;
i64 overflow is `E_OVERFLOW`. Shapes also require their element count to fit
`isize::MAX`. These restrictions apply to index expressions, not tile i32
arithmetic, which wraps.

Access origins additionally admit `pid0`, `pid1`, and lexically active loop
indices. After replacing parameters, each coordinate must be affine: an i64
constant plus a sum of i64 coefficients times these indices. Multiplication
of two expressions with remaining index terms is rejected (`E_AFFINE`).
`ceildiv` cannot depend on program/loop indices. Algebraic cancellation of
affine terms is allowed.

For each axis the validator computes the affine minimum and maximum over the
rectangular program/loop ranges, then adds `tile_extent-1` to the maximum.
An unmasked access must have minimum >= 0 and maximum < buffer extent, for
**all** programs and loop iterations. This is a conservative interval proof;
it does not enumerate programs. Masked accesses still undergo type, affine,
and overflow validation. Empty-loop bodies still typecheck and undergo bounds
validation at a conservative singleton index equal to their start.

`masked` means an automatically derived, per-element predicate checking both
coordinates against their buffer extents. Invalid loads do not read storage;
they return typed positive zero, or the optional `else literal`. Packed loads
use an all-zero 18-byte block; custom packed padding is unsupported. Invalid
stores do nothing. An explicit `else` on an unmasked load is rejected.
Max reductions over edges should use `masked else -inf` for floating input.
There are no user-defined predicates or implicit wrapping/clamping of indices.

## Operations

Tile values use SSA names. All identifiers (parameters, buffers, loop indices,
carry arguments/results, and ordinary tiles) are globally unique within the
kernel; `pid0` and `pid1` are reserved. Body-local names are scoped to their
loop and do not escape through any mechanism other than `yield`.

| Operation | Types and result |
|---|---|
| `splat E[R,C] literal` | Repeat a typed numeric literal; q4b32 literals are excluded. |
| `load B [origin] tile [R,C] masked/unmasked [else literal]` | Tile of B's element type, with explicit shape. |
| `add/sub/mul/div/max a,b` | Identical numeric element types and shapes; same result type and shape. No broadcasting. |
| `convert a to E` | Numeric types only; preserve shape. |
| `reduce sum/max a axis A` | A is 0 or 1; replace that extent with 1, retain element type. |
| `matmul a,b,initial as E` | A `[M,K]`, B `[K,N]`, initial and result `E[M,N]`. Any float inputs require `E=f32`; i32/u8 inputs require `E=i32`. |
| `dequant_q4b32 a` | Packed `[R,B]` becomes f32 `[R,32*B]`. |
| `store B [origin] = a masked/unmasked` | Ownership, type, mask, and single-store rules above. |

A reduction visits its reduced coordinate k in increasing order. Sum starts
with typed positive zero and applies a rounded/wrapping addition for each
term. Max starts with the first term and folds `max` in increasing order.
A singleton floating max canonicalizes NaNs as other arithmetic does.

For every matmul output `[r,c]`, start with `initial[r,c]`. For k=0 through
K-1, convert each operand to E, compute a product in E, then add it to the
accumulator in E. Float multiplication and addition are **two separate f32
operations**, never `mul_add`. There is no reassociation, hidden reduction
tree, higher precision accumulator, or dot product instruction. Passing the
loop carry as `initial` preserves ascending K accumulation across successive
GEMM K tiles. Masked padding participates in arithmetic; it is not silently
removed from a reduction/product.

A `for i in start .. end carry (...)` executes i ascending, start inclusive,
end exclusive, with `0 <= start <= end`. Steps are one. Endpoints are
compile-time constants; loop indices can appear in access origins but not
shape expressions. Each `argument = initial -> result` introduces a body-local
tile argument of the initial tile's type. At every iteration, bind **all**
arguments to the previous state, execute the body, and collect **all** yields
simultaneously for the next state. Yield count and types must match carries.
On exit, bind results in the enclosing scope to the final state. For an empty
loop they equal the initial state. Nested loops and zero or multiple carries
are supported. No conditionals, breaks, recursion, or side effects other than
the top-level stores exist.

## Numerical contract

F32 uses Rust `f32` operations under the ordinary IEEE binary32 host mode:
round-to-nearest-even, gradual underflow, infinities, and signed zeros. Device
subnormal flushing or reassociation is **not** reproduced. All floating
arithmetic results that are NaN are canonicalized to positive `0x7fc00000`
before narrowing. `max` propagates a NaN, chooses +0 for mixed signed zeros,
and preserves -0 when both arguments are -0. Other finite comparisons choose
the numerically larger argument. f16/bf16 elementwise arithmetic and reductions
widen operands to f32 and narrow after **each** operation using RNE.

The standalone conversion functions implement bit operations in Rust:

- `f16_to_f32` is exact, including all subnormals; it preserves sign and places
  the ten NaN payload bits in the top ten f32 payload bits without quieting.
- `bf16_to_f32` places the u16 bits in the high half of the f32 encoding.
- `f32_to_f16` and `f32_to_bf16` use round-to-nearest, ties-to-even, with
  gradual underflow, signed zero, and overflow to infinity. NaNs preserve sign
  and the high destination-width payload bits; a truncated zero payload is
  replaced with one, so a NaN never becomes infinity. Signaling payloads are
  not forcibly quieted. Widening then narrowing preserves every u16 pattern.
- IR `convert` between floats uses these same functions, via f32 for a
  f16/bf16 source. It preserves payloads subject to destination width; it is
  not arithmetic NaN canonicalization. A same-type convert is bit identity.

I32 add/sub/mul and sum wrap modulo 2^32; u8 wraps modulo 256. Integer division
truncates toward zero, with `i32::MIN / -1 = i32::MIN`; dividing by zero returns
`E_DIV_ZERO`, including in tile elements later discarded by a masked store.
Integer max compares signed i32 or unsigned u8 values. Integer matmul converts
u8 to i32, then wraps products and accumulation at i32 width.

I32/u8 to float first uses Rust's f32 conversion (RNE), then narrows if needed.
Float to integer uses Rust's saturating, truncating `as` semantics: NaN -> 0,
infinities/out-of-range -> the nearest endpoint. I32 to u8 keeps the low eight
bits; u8 to i32 zero-extends. Numeric literals parse as f32 before narrowing
for float types, and directly as in-range decimal i32/u8 for integer types.
Signed `inf` and `nan` are accepted as floating literals.

## q4b32 / Q4_0

A serialized block is exactly 18 bytes: bytes 0..2 are the fp16 scale `d` in
little-endian order; bytes 2..18 are `qs[0..16]`. `Q4Block::from_bytes` and
`to_bytes` define serialization; the Rust struct ABI layout is not a wire
format. For local weight j in 0..32:

```text
q(j) = qs[j] & 15           if j < 16
       qs[j - 16] >> 4      otherwise
w(j) = f16_to_f32(d) * f32(i32(q(j)) - 8)
```

The multiplication is f32 with the arithmetic NaN rule above. For a finite
scale it is exact: the fp16 significand has at most 11 bits, the integer
magnitude is at most 8, and both the product precision and exponent range fit
f32, including subnormal fp16 scales. Nonfinite scales follow IEEE arithmetic
rather than being silently rejected. Dequantization maps block `[r,b]` and
weight j to output `[r,32*b+j]` (all low nibbles, then all high nibbles).
The packed matrix-vector example counts K in full 32-weight blocks; it does
not describe a partially populated final block.

## Text grammar and round-trip

There is exactly one kernel per text. Whitespace and `//` comments are ignored;
the printer emits canonical whitespace and fully parenthesized expressions,
without comments. Parsing the printed representation of a parsed kernel
recovers the identical AST; printing it again is stable. Names use ASCII
letters/underscores followed by letters/digits/underscores. Structural keywords
cannot be names. The essential grammar (`expr2` is `[expr,expr]`) is:

```text
kernel name {
  params [name, ...];
  read name: element expr2;
  write name: element expr2 tile expr2;
  ...
  grid expr2;
  name = operation;
  store buffer expr2 = name masked;             // or unmasked
  for index in expr .. expr carry (
      argument = initial -> result, ...
  ) {
    statement ...
    yield name, ...;
  }
}
```

Read/write declarations may be interleaved, before `grid`. Empty parameter,
carry, or yield lists are legal. Operations use the spellings in the table.
A splat, for example, is `z = splat f32[BM,BN] 0;`. See `examples/` for complete
vector add, tiled row sum, fp16/f32 GEMM, and fused q4b32 matrix-vector kernels.

[inferred] This subset keeps the emitter and TC5 semantics small. A schedule
can change floating grouping (e.g. tiled row sums); compare the device to the
reference for **that** instantiation, under LLP 0010 §5.3's declared envelope.

## TC2 lowering and inspection boundary

[observed] The device path is `Instance -> lower(instance, options) ->
ThreadgroupProgram -> check -> print`. `emit(&program)` and
`print_msl(&program)` return `Result<String>` and check the final program before
printing. The public types in
[`src/lowered.rs`](src/lowered.rs) are the last scheduling stage. The printer
does not revisit the tile IR or select a lowering. No expression or instruction
contains arbitrary MSL source. Its fixed scalar support library,
[`src/numeric.metal`](src/numeric.metal), contains only pure numeric functions;
all memory effects and collective operations are in the inspected program.

[observed] `LoweringOptions` requires an explicit `threads_per_threadgroup`
(1–1024) and `matmul: MatmulLowering::{Scalar, Simdgroup, Mpp}` choice. The caller supplies these options;
any choice but `Scalar` enables the fused GEMV path, which defaults to one row
per SIMD group and unroll one, overridable through `gemv::lower_with_schedule`.
Tile extents still come from the instance's named parameters. Each
program maps to one threadgroup; lowered grid axis 0 maps to Metal x and axis 1
to y.
`Builtin` represents program, thread, SIMD-group, and SIMD-lane indices.
`Instruction::For` specifies start, exclusive end, and positive step. Scalar
variables are private per thread. `Expression::Load` and `Instruction::Store`
name a flat buffer and its element-index expression. Conditional expressions
and `If` evaluate only the selected branch, so a failed edge mask never reads
or writes an invalid address. Origins are affine-normalized using TC1's
validator before they become index expressions; cancelled intermediate
products cannot reintroduce signed overflow.

[observed] In the generic lowering, every SSA tile, including carry arguments
and results, has a distinct threadgroup array. The fused GEMV path below
keeps its tiles in registers. Each scalar operation uses indices
`tid, tid+threads, ...`, implemented with a uniform round loop and a per-thread
guard, then a full `Barrier` (printed as
`threadgroup_barrier(mem_flags::mem_threadgroup)`). Reduction/matmul output
elements belong to one thread, which visits the reduction coordinate in
ascending order. Loop bounds from the tile IR are threadgroup-uniform. Carry
results initialize before a loop, arguments copy from results before its
body, and yields copy into distinct results after its body. Thus simultaneous
and empty carries retain their reference meaning. This straightforward
staging has a conservative 32 KiB total limit (`E_RESOURCE`); it does not
perform liveness reuse or pipelining. Integer division is currently rejected
with `E_UNSUPPORTED`, since a device runtime error channel is not implemented.

[observed] Floating matmul uses 8×8 SIMD-group matrix operations when M, N,
and K **tile** extents are all multiples of eight, full 32-lane groups are
requested, and `MatmulLowering::Simdgroup` is selected. Otherwise it uses scalar
ordered products. F16 operands load as half matrices, f32 operands as float
matrices, and bf16 operands first widen into explicit f32 threadgroup scratch
arrays. The accumulator is a float matrix initialized from the IR's initial
tile. A SIMD group owns fragments `simd_id, simd_id+threads/32, ...` in
row-major 8×8 fragment order. Its K loop advances by eight. `MatrixLoad` and
`MatrixStore` collectively read/write an 8×8 row-major footprint at their
offset and row stride; there is no transpose. They require all 32 lanes of
the group to participate with identical arguments. `MatrixMultiplyAccumulate`
is collective too. A full threadgroup barrier follows the fragment loop,
including for SIMD groups with no fragments. Edge masking happens in staged
loads and final stores; padded terms still participate in arithmetic.

[observed] `MatmulLowering::Mpp` selects `Instruction::CooperativeMatmul`
for fp16/bf16 operands and fp32 accumulation, with exactly 128 threads (four
complete SIMD groups), M/N/K tile extents divisible by eight, and at least
one of M/N divisible by 16 (the MPP SDK requirement). Other
schedules fall back to ordered scalar products. The generic path retains the
explicit K loop, threadgroup staging, initial tile, and barriers. A bounded
fast path recognizes the complete GEMM example: zero initial tile, one
load/load/matmul carry, the entire ascending K range, zero padding, canonical
row/column origins, and a final store. For M/N tiles at most 64, it contracts
that loop into one device-buffer collective without threadgroup staging.
BK remains a source schedule parameter but does not change that direct
collective. Intermediates cannot escape this recognized pattern.

[observed] `TensorRegion` records memory space, storage type, allocation
bounds, logical origin, and rectangular shape in **elements**. The collective
reads lhs[M,K], rhs[K,N], optional initial[M,N], and writes result[M,N]; each
footprint intersects the allocation bounds. Out-of-bounds input coordinates
are zero and output coordinates do not write. All participating groups enter
with uniform arguments. Lane ownership inside MPP is trusted collectively.
There is no implicit threadgroup-memory fence: explicit `Barrier` nodes order
surrounding staged producers and consumers. The printer emits these regions
directly as MSL tensors, with M/N in `matmul2d_descriptor`. The collective
supports full-K regions: both K origins are zero and their K extents equal
the full backing allocation's K extent. Dynamic descriptor K then has exactly
that footprint, including ragged K (a fixed descriptor K requires a multiple
of 16). Origins in M/N must start inside the allocation; far edges are masked.
These invariants, signed-i32 tensor coordinates, matching operand shapes and
types, and four-group uniform participation are checker obligations. The
printer additionally asserts the full-K invariant. Arbitrary K sub-slices are
outside this operation's contract. `relaxed_precision=false` and fp32
cooperative storage are fixed.

[observed] TC3 checks this final data, then prints the **same** data. The
frozen pattern, exact race/bounds checking, collective footprints, output
ownership connection to TC5, cost caps, diagnostics, and debug-only escape are
documented in [CHECKER.md](CHECKER.md). Functional preservation remains trusted.

## TC2 host driver and files

[observed] `run_device(&program, &mut buffers)` checks the final program and
bindings, writes a
temporary MSL file and little-endian buffer files, and invokes the driver in
[`src/driver.m`](src/driver.m). Rust writes and builds that source using
`clang -fobjc-arc -O2 -framework Metal -framework Foundation`. Complete driver
binaries and their sources are cached by source-content hash under
`target/laser-tile/` (or `$CARGO_TARGET_DIR/laser-tile/`). Concurrent builds
publish by atomic rename. Per-run scratch directories are unique and removed
on return. Nothing is downloaded or linked as an external Rust crate.

[observed] The driver uses runtime `newLibraryWithSource`, MSL 4.0,
`MTLMathModeSafe`, and `MTLMathFloatingPointFunctionsPrecise`; the printer also
disables contraction and reassociation. It queries pipeline thread limits,
static threadgroup memory, SIMD width, and device buffer limits before
dispatch. One command buffer performs one dispatch. `GPUStartTime` and
`GPUEndTime` are returned separately, with their difference as device seconds;
compilation, file I/O, and host waiting are excluded. Output files are written
only after successful completion, and Rust updates caller buffers only after
all outputs are decoded. On non-macOS, driver building reports
`E_DEVICE_UNAVAILABLE`. Ordinary tests do not build the driver or access Metal.

[observed] `benchmark_device` reuses a compiled pipeline and resident buffers,
warms up for at least five dispatches and 250 ms, then retains 20–10000
single-dispatch device timestamp intervals. It returns the samples, warmup
count, median, and before/after system load. The former `tune_gemm` and
`gemv_sweep` examples are replaced by the shared `tune::search` API and
`laser tile tune` (see the TC4 schedule-search section below). Device tests
require `LASER_TILE_DEVICE=1`; explicit CLI tuning/replay and library device
calls do not require an environment flag. See
[`TILE-TUNE.md`](../../bench/tile/TILE-TUNE.md) for the checked searches and
[`TILE-GEMM.md`](../../bench/tile/TILE-GEMM.md) for historical comparisons.

[observed] `buffer_bytes`/`buffer_from_bytes` define the file format: contiguous
little-endian f32 bits, f16/bf16 u16 bits, i32, u8, or 18-byte q4b32 blocks.
There is no header. Shapes come from the checked instance. Bad types, lengths,
missing names, and extra names fail before device work.

## TC2 numerical envelope

[observed] `compare_outputs` checks all write buffers, including types and
lengths. Its default `Envelope::BitExact` compares encodings, including NaN
payloads and signed zeros. Scalar elementwise operations, ordered reductions,
ordered scalar matmul, conversions, and dequantization use this envelope in
the device corpus. Scalar multiply/add remain separate (including the FMA
counterexample fixture). This is a checked envelope on the pinned machine,
not a universal claim about GPU floating arithmetic. Subnormal flushing or a
different vendor compiler can cause a reported `E_AGREEMENT` failure.

[inferred] Matrix instructions can fuse products or change their summation
order. For finite, non-overflowing, normal fp32 arithmetic, let
`u = 2^-24`, `gamma(n) = n*u/(1-n*u)`, and
`S = |initial| + sum_k |a_k*b_k|`. A conservative difference budget between
the reference's separate product/add and a fused/reordered fp32 implementation
is `2*gamma(2*K)*S`. Using `K*max_abs_product` for the sum gives
`fp32_product_envelope`. K includes all padded terms and all carried K tiles.
This absolute bound remains meaningful when cancellation makes the result
close to zero. It requires `2*K*u < 1` and a finite error budget.

[observed] `comparison_envelopes` returns exact envelopes for scalar programs.
For matrix programs it propagates whole-input magnitude bounds and absolute
differences through loads, splats, conversions, elementwise add/sub/mul/max,
reductions, matmul, and ordered carries. Each matmul that lowering sends to
matrix instructions (`LoweringOptions::matmul_uses_matrices`) adds the
two-evaluation gamma budget and an absolute fp32 flushing allowance; ordered
scalar matmuls, including every integer matmul, only propagate input error.
Subsequent operations propagate the error and their rounding budget. Integer
results keep their propagated magnitude, capped by the type's range, and must
be exact. It adds a narrowing allowance for f16/bf16. It rejects nonfinite inputs, potential
overflow, division without a denominator lower bound, and integer conversions
of inexact matrix results. This analysis is deliberately conservative and
can reject valid kernels; callers can instead select scalar lowering or use
`compare_outputs` with their own justified envelope.

[observed] On the pinned M5 Ultra/macOS 27.0.1 runtime, an 8-term SIMD matrix
sum of the smallest positive f32 subnormal times one flushed to zero; its
absolute difference from the reference was `8 * 2^-149`. The matrix envelope's
flushing allowance accepts this. The corresponding smallest f16 subnormal
fixture matched exactly after fp32 accumulation. Both are device regressions.

[inferred] These budgets rely on the matrix primitive implementing fp32
accumulation within its measured envelope. They are not a vendor-compiler
proof or a whole-model error guarantee. Future toolchain/schedule changes
must repeat device checks. The comparator accepts
`|device-reference| <= absolute + relative*|reference|` for floating outputs;
under a tolerance it treats matching infinities, signed zeros, and pairs of
NaNs as agreement. Integer and packed outputs always remain bit-exact.

## TC4 fused q4b32 matrix-vector lowering

[observed] [`src/gemv.rs`](src/gemv.rs) recognizes the zero-splat, ordered
load/dequant/matmul carry, and final store graph in `examples/q4_matvec.tile`.
Recognition checks def-use, shapes, zero padding, and affine origins; it does
not depend on kernel, value, or parameter names. The right operand and result
are fp32 with N=1. Unmatched graphs retain the generic lowering; setting
`matmul: MatmulLowering::Scalar` also retains the ordered scalar path. General
nonzero initializers, other activation storage types, and arbitrary epilogues
are outside this fusion pattern.

[observed] `gemv::lower_with_schedule(instance, options, GemvSchedule)` exposes
1–4 rows per SIMD group and unroll 1/2/4/8. Thread count is the existing
`LoweringOptions` field, in complete 32-lane groups. BM remains the source
ownership tile; row rounds cover BM even when it differs from
`threads/32 * rows_per_simdgroup`. For fastest one-round schedules, choose
those two quantities equal. BB still determines the ordered source reference
and its padded K; the fused device loop spans all weight blocks.

[observed] Lane l handles blocks `l/4 + 8*i`, with packed-byte offset
`4*(l%4)`. It loads an aligned half scale and byte-aligned `packed_uchar4`,
extracts signed low/high nibbles, and performs two explicit componentwise
fp32 FMAs into a `float4` accumulator. Activation loads are aligned `float4`
loads. For a shorter logical input K, masked scalar components form the last
vectors; the remaining weights multiply zero. Ragged M, BB, and K are checked.
All SIMD lanes reach the reduction; only lane zero stores each valid row.
No dequantized matrix or threadgroup scratch buffer is materialized.

[observed] The register reference uses low-half then high-half FMAs in
ascending assigned-block order, followed by `(a.x+a.y)+(a.z+a.w)` and five
simultaneous XOR butterfly rounds, partners 16/8/4/2/1. The pure helper
`gemv_ir::simd_sum_reference` and the device differential test model this
order. Metal `simd_sum` may use a different tree: measured results are not
bit-exact with this helper. The ordered tile interpreter remains the primary
reference. Neither reference is changed to mimic a device departure.

[inferred] Let Q be the number of weight blocks, Kp the source's padded K,
and S the largest row's `sum(abs(w*x))`. The automatic absolute budget is
`(gamma(2*Kp) + gamma(2*ceil(Q/8)+2+31))*S`, plus a conservative fp32
flushing allowance. The second gamma permits any binary tree over 32 lanes,
including the five-level reference tree. S is computed from actual finite
inputs in fp64, with an allowance for that positive summation's rounding.
Potential fp32 overflow and nonfinite inputs reject automatic budgeting.
The shared `gemv::plan` predicate selects both fusion and this envelope;
`gemv_envelope` also requires an actual emitted SIMD sum. Ordered and integer
paths receive no additional tolerance. Both host and device tests reject a
corrupted result under this budget.

[observed] For bindings that fit, `Expression::Index32` exposes native-width
offset arithmetic. TC3 checks its value is in `0..=u32::MAX`; the printer
widens it back to signed 64-bit before surrounding index arithmetic, avoiding
unsigned wrap in composed expressions. Larger bindings retain 64-bit offsets.
Alignment and narrowing mutations are negative checker tests. See
[`../../bench/tile/TILE-GEMV.md`](../../bench/tile/TILE-GEMV.md) for the measured
schedule search and its contemporaneous native/MLX comparisons.

## TC2 command line

[observed] `laser tile check|emit|run <file.tile> --param NAME=VALUE ...`
instantiates with exactly the file's declared parameters. `check` performs
full TC1 validation; it requires concrete values for a parameterized file,
rather than guessing a schedule or claiming universal symbolic bounds.
`emit` prints checked MSL. `run` lowers and pattern-checks the final device
program, then runs the reference with deterministic nonzero
synthetic inputs by default. `--input NAME=FILE` replaces individual read
bindings; `--output NAME=FILE` writes chosen output bindings. Unspecified
read bindings remain synthetic. The JSON result includes output checksums.

[observed] `run --device` additionally lowers and runs Metal, checks agreement,
and reports its envelope and GPU timestamps. It writes device output files
only after agreement. `--threads N` and `--matmul mpp|simdgroup|scalar`
select the lowering; `--scalar` aliases `--matmul scalar`. The CLI defaults
to 32 threads and `simdgroup`; MPP needs `--threads 128`.
`--debug-skip-checks` explicitly bypasses TC3 for debugging only; source and
run results are labeled `DEBUG ONLY: UNCHECKED`.
`--human` selects prose, while piped output defaults to JSON as in the rest
of the CLI. Device **tests**, including exhaustive numeric fixtures, execute
only with `LASER_TILE_DEVICE=1`; explicit CLI `--device` needs no environment
variable. A short correctness pass is:

```sh
LASER_TILE_DEVICE=1 cargo test -p laser-tile device_ -- --nocapture --test-threads=1
laser tile run crates/laser-tile/examples/gemm.tile \
  --param M=13 --param N=17 --param K=19 \
  --param BM=8 --param BN=16 --param BK=8 --threads 32 --device --human
```

## TC4 named decode attention

[observed] `Op::AttendDecode(DecodeAttention)` is a separate primitive under
[LLP 0010 §5.7.4](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#574-if-the-tile-compiler-is-built).
Its text form is `a = attend_decode q, kc, vc, L, SPLITS;`. It consumes buffer
bindings directly, rather than pretending its online state is a matmul tile.
Batch is one, with 32 query heads, 8 KV heads, dimension 64, and KV head
`query_head / 4`. Q is fp32 `[32,64]`; K and V are fp16 `[8*L,64]`, laid out
`((kv_head*L + token)*64 + dim)`; output is fp32 `[32,64]`. L is in 1..=4096,
SPLITS in 1..=64, both compile-time expressions. The sole operation must be
followed by its store, with grid `[32,1]` and ownership tile `[1,64]`. Other
shapes, cache dtypes, aliases, and fused operations are rejected. The general
single-dispatch `lower` reports `E_MULTI_DISPATCH`; use `attention::lower`.
See [`examples/attend_decode.tile`](examples/attend_decode.tile).

[observed] `interpret.rs::attention_head` defines the reference, independent
of split count and thread count. For each head, in ascending order:

1. For token t ascending, set `s = +0`; for d=0..63 ascending, compute
   `s = f32_fma(q[h,d], exact_f16_to_f32(k[h/4,t,d]), s)`. Set `score[t]=s/8`.
2. Find the maximum over all L scores in ascending token order. Replace each
   score by `f32_exp(score[t]-maximum)` and add those exponentials to an fp32
   denominator, ascending t, starting at +0.
3. For d ascending, start at +0 and visit t ascending, computing
   `sum = f32_fma(exponential[t]/denominator, f32(v[h/4,t,d]), sum)`.

[observed] This explicit FMA contract differs from the general tile matmul's
separate multiply/add contract. It matches `bench/tile/decode_reference.h`;
the C++ and Rust references matched all 6,144 output encodings for the three
1024-token corpora. Nonfinite scores or values fail `E_ATTENTION_NUMERIC`.
There is no cache append or RoPE in this primitive. Runtime bindings retain
the existing exact-length/type checks before reference execution.

### Split schedule and host sequence

[observed] `attention::lower(instance, options)` returns an `AttentionPlan` of
two mutable, inspectable `ThreadgroupProgram`s. The split thread count is one
of 32/64/128/256; G=threads/32. `matmul` has no effect on attention.
For split s, `chunk=ceil(L/SPLITS)` and SIMD group g visits tokens
`s*chunk+g+r*G`, ascending r, below `min((s+1)*chunk,L)`. Each lane owns d=lane
and d=lane+32. QK uses the tested `simd_sum(fma(q0,k0,q1*k1))*0.125` mapping.
The ordered carry `(m,l,v0,v1)` begins `(-inf,0,0,0)` and consumes each score x:

```text
nm = max(m,x); alpha = exp(m-nm); beta = exp(x-nm)
l = l*alpha + beta
v0 = fma(beta, value0, v0*alpha)
v1 = fma(beta, value1, v1*alpha)
m = nm
```

[observed] The final IR uses typed `AttentionInstruction::{Init,Step,Publish,
Merge}`. Step includes a statically sized, strided run of tokens, visited in
ascending order. This exposes the whole read footprint without making TC3
reenumerate index expressions inside every arithmetic iteration. Complete
runs and the remainder use SIMD-uniform guards. The emitter prints that final
instruction's offsets, counts, stride, state, and participants directly.
There is no arbitrary MSL source field or later schedule choice.

[observed] A SIMD group publishes one 66-float local record: values 0..63,
maximum at 64, denominator at 65. One full threadgroup barrier precedes the
ascending-G merge into a unique global record `(h*SPLITS+s)*66`. The merge
first finds the maximum, then rescales denominators and numerators using
ascending-record FMA. Empty groups/splits publish `(-inf,0,zero-vector)`;
rescaling a zero-denominator record explicitly yields zero, avoiding
`exp(-inf - -inf)`. Stage two merges exactly SPLITS records for one head in
ascending s and divides the numerator by the denominator once.

[observed] Stage one has grid `[32,SPLITS]` and stage two `[32,1]`, with 64
threads for stage two. Threadgroup scratch is `G*66*4` bytes (2,112 at 256
threads). The exact device bindings are:

| Allocation | Bytes | Split slot | Combine slot |
|---|---:|---:|---:|
| Q | 8,192 | 0, read | — |
| K | `8*L*64*2` | 1, read | — |
| V | `8*L*64*2` | 2, read | — |
| Split records | `32*SPLITS*66*4` | 3, write | 0, read |
| Output | 8,192 | — | 1, write |

[observed] `attention::check_plan` checks both final programs with TC3, plus
the exact record allocation, the unconditional complete-record producer, the
combine's head-specific record range, and distinct external bindings.
`attention::emit_plan` rechecks and emits both stages. `attention::run_device`
allocates poisoned resident records internally, binds every buffer at byte
offset zero, and runs two dispatches in **one command buffer and one serial
compute encoder**, separated by `memoryBarrierWithScope:MTLBarrierScopeBuffers`.
The threadgroup barrier only synchronizes the first stage's local scratch;
there is no cross-threadgroup barrier. The attention driver requests MSL 4.0,
safe math, and precise floating functions. The existing one-dispatch driver
keeps its previous MSL 3.1 setting. Caller output changes only after successful
GPU completion and exact-length readback.

### Attention envelope and its derivation

[inferred] This is an explicit attention envelope, not the automatic matrix
budget. `comparison_envelopes` rejects attention, including when a stage has
zero matrix instructions. `attention::envelope` uses the same supported thread
counts as attention lowering and produces one absolute bound per query head.
It assumes finite input, fp32 round-to-nearest arithmetic without overflow,
SIMD sum consisting of additions of its 32 inputs, and each precise `exp`
having relative error at most `epsilon_exp=8*2^-24` for normal results. The exp
bound is a **trusted assumption**, not a measured worst case or a proved Apple
guarantee. The corpus tests the composite result on the recorded toolchain.

[inferred] Let `u=2^-24`, `gamma(n)=n*u/(1-n*u)`, `S=SPLITS`,
`T=ceil(ceil(L/S)/G)`, `A=max_t sum_d abs(q[h,d]*k[h/4,t,d])`, and
`V=max_(t,d) abs(v[h/4,t,d])`. A 64-FMA reference dot and the lane-product/FMA
plus any 32-input addition tree differ by at most
`delta=(gamma(64)+gamma(33))*A/8`. The 33 counts one rounded product, one FMA,
and at most 31 additions along a path; it does not assume a balanced hardware
tree. Put `B=(1+gamma(64))*A/8` to bound score magnitudes.

[inferred] Exact online rescaling telescopes to stable softmax. Along any
weight's path, maxima only increase, so the total distance in rescaling
exponents is bounded by the score range, rather than T times that range.
The `8*u*B` term below bounds subtraction errors on the reference and device
paths, including the two merges. A path uses at most T+4 exponential
approximations; `2*(T+4)*epsilon_exp` conservatively converts their relative
errors into a bound on log weight ratios. `gamma(4*T+4*G+4*S+8)` covers
online products/adds and both merges; `gamma(L+3)` covers the full-context
reference denominator and normalization. The factors of two cover conversion
from arithmetic relative error to log ratios and normalization. If unnormalized
weights have bounded ratios, dividing by their positive sums keeps normalized
ratios within the corresponding exponentiated budget. Consequently a bound
on their L1 difference gives an absolute weighted-value error through V.

```text
eta = 2*delta + 8*u*B + 2*(T+4)*epsilon_exp
      + 2*gamma(4*T+4*G+4*S+8) + 2*gamma(L+3)
absolute[h] = V * (expm1(eta) + 2*gamma(L+T+G+S+8))
              + 64*(L+T+G+S+8)*2^-126*(1+V)
```

[inferred] The additional accumulation term covers signed weighted-value sums
without relying on a small final value after cancellation. The absolute
`2^-126` term allows fp32 flushing of tiny products, exponentials and partials;
it is deliberately conservative for the finite tested domain. F16 storage
widens exactly. This argument is not a formal refinement or transcendental
error proof. The implementation rejects `eta > 1/16`, nonfinite inputs, and
magnitude bounds near fp32 overflow instead of issuing an uninformative
budget. It does not cover arbitrary extreme inputs or other schedules.

[observed] `attention::compare` checks all 2,048 outputs against their head's
absolute bound and rejects **all** nonfinite values, including matching NaNs
or infinities. No relative tolerance or integer relaxation is added. CPU and
opt-in device regressions add 0.125 to one output and require `E_AGREEMENT`.
The envelope constants were chosen independently of the measured device
errors; the SIMD term was conservatively derived without assuming a balanced
tree. Measurements are in [`TILE-ATTN.md`](../../bench/tile/TILE-ATTN.md).

[observed] `laser tile check|emit|run` accepts the attention example with
`--param L=1024 --param SPLITS=8 --param D=64 --threads 256` (omit threads for
`check`). `emit` prints one translation unit containing both checked entries;
the source comments record each dispatch contract. `run --device` executes the
host plan and uses the attention envelope. There is no attention debug-check
bypass. Device tests remain gated by `LASER_TILE_DEVICE=1`. TC5's existing
output-stationary Lean export explicitly rejects attention; no Lean attention
semantics or proof is claimed by this lane.

## TC6 decode graph and reference composition

[observed] [`layer::reference_ops`](src/layer_reference.rs) expresses the batch-one
2048/8192, 32/8-head, dim-64 decode graph as eleven named reference operations.
`layer::interpret_layer` dispatches them through the tile interpreter's named
operation hook. The graph API is Rust data, as demonstrated by
[`examples/layer_export.rs`](examples/layer_export.rs); there is no new text
parser or language syntax. Its explicit fusion schedule lowers to six final
threadgroup programs. It rejects other operation sequences instead of guessing
fusion boundaries. The host plan's allocation/dispatch/dependency representation
is separate from this decode-specific graph recognizer; a later prefill builder
can supply another variant without changing the Metal host representation.

[observed] These named graph ops extend the reference interpreter with the
ordered-FMA meaning required by `bench/tile/decode_reference.h`. In particular,
`Gemv` is **not** generic tile `Matmul` silently acquiring contraction: it uses
ascending-column fp32 FMA after the existing exact `Q4Block::dequantize`.
`Norm` uses ascending-channel fp32 FMA for squares, division by H, addition of
`1e-5`, `1/sqrt`, then `(x*inverse)*gain`, with each fp32 rounding explicit.
`RopeAppend` uses the supplied fp32 trig table, split-half pairs, separate
multiply/add, and fp16 rounding before attention. The append position is the
pre-append `len=1023`; capacity and attended length are 1024. `Attend` calls the
existing tile `attend_decode` interpreter. Residual addition and
`SiLU(gate)*up` have the order in the C++ reference. The two caches are separate,
head-major fp16 `[8,1024,64]` allocations; their first 1023 positions are inputs.

[observed] The compiler graph's reference matches every exported C++ reference
coordinate exactly in the shared seed-`0xcafef00d` fixture (norm1, Q, attention,
first residual, norm2, FFN, output). Device checks are gated by
`LASER_TILE_DEVICE=1`. The opt-in test also uses a deterministic in-memory
fixture, so it does not depend on locally installed baseline artifacts.

### Automatic local envelopes

[inferred] All bounds below are numerical arguments, not proofs of Metal's
floating implementation. They assume finite, nonoverflowing fp32 arithmetic,
correct rounding of ordinary arithmetic, a relative error at most `8u` for
precise exp/rsqrt (`u=2^-24`), and the existing attention assumptions above.
`gamma(n)=nu/(1-nu)`. Invalid/nonfinite budgets reject, and integer/raw-bit
comparisons acquire no tolerance. These bounds are chosen independently of
observed output error.

[observed] [`layer_envelope.rs`](src/layer_envelope.rs) derives the budget from
the collectives in the checked final program. A norm reassociation budget is
present only when `NormSquares` is present, and a dot reassociation budget only
when `Dot` is present. A regression removes the cooperative norm path and
requires an all-zero automatic norm budget. The existing generic scalar,
integer, matrix, and standalone GEMV envelope policies are unchanged.

[inferred] For a dot with K inputs, the shared SIMD map has at most
`2*ceil((K/32)/8)+2+31` rounded operations on a path: two vector FMAs per block,
two horizontal additions, and any binary 32-lane reduction tree. The same
conservative `gamma(2K)` source term used by standalone GEMV also bounds the
named reference's K FMAs. With `S=sum(abs(w*x))`, the automatic local bound is
`(gamma(2K)+gamma(device_depth))*S`, plus a derived fp32 flushing allowance.
Hidden norm errors `e[i]` propagate as `sum(abs(w[i])*e[i])`, including that
quantity in the device-rounding term. Positive f64 bound summation is inflated
for its own rounding. A possible fp32 overflow rejects.

[inferred] The staged norm uses H/threads FMAs per lane, a SIMD sum, a barrier,
and another SIMD sum of the partials. With `S=sum(x²)`, its sum disagreement is
bounded by `(gamma(H)+gamma(H/threads+31+31))*S`. Dividing that by H gives `d`.
For `D=S/H+epsilon`, the inverse-scale perturbation is conservatively bounded
by `sqrt(D/(D-d))-1`, plus `16u` for inverse square root and scalar arithmetic.
Multiplication by `abs(x*gain)/sqrt(D-d)` and the remaining multiply-rounding
terms gives a coordinate budget. This applies to exactly the cooperative path;
no tolerance is added merely because an operation is called a norm.

[inferred] RoPE propagates the two input bounds with `abs(cos)`/`abs(sin)` and
adds the three-operation fp32 budget. fp16 append budgets use monotonic rounding
of outward-rounded interval endpoints, covering exponent/subnormal boundaries;
they are not a blanket fp16 relative tolerance. Every untouched cache bit must
match exactly, including the sign of zero. Attention uses its separately declared
head-wise envelope on the actual checked Q/K/V inputs. SiLU uses the conservative
universal derivative bound `abs(SiLU') <= 2`, its declared exp budget and product
error propagation; this implementation rejects gate/up magnitudes above 80.
Residuals propagate the dot budget and the final rounded addition.

### Composition and its limit

[observed] Round 2 replaces the former `abs(Y-R) <= abs(L-R)+E` check. That
inequality followed from the last local check by the triangle inequality and
added no rejection power. Its reported `0.01154` budget was **not** an independent
end-to-end bound. The local replay checks remain valid stage certificates and
remain in `compare_layer` to localize failures.

[observed] [`layer_bound.rs`](src/layer_bound.rs) now derives a coordinate vector
`B_final` entirely from the inputs, reference intermediates, and checked schedule,
before reading any device buffer. `compare_layer` requires both the original local
checks and `abs(Y[i]-R[i]) <= B_final[i]`. `final_composed_budget` retains its public
field name but now reports `max(B_final)`. No device discrepancy appears in this
bound. There are still 1,067,008 compared values, including both complete caches.
The unchanged cache prefix is bit exact, including signed zeros.

[inferred] The forward state contains coordinate errors `e[i]`, an additional
Euclidean error bound `E`, and local arithmetic errors relative to the reference
point. The coordinate and Euclidean bounds constrain the same error vector;
no independence or random rounding is assumed. The following rules use only
reference magnitudes enlarged by this state. They retain the finite arithmetic,
exp/rsqrt, and attention assumptions above; they are numerical arguments, not a
formal refinement proof.

- **Norm conditioning.** For reference input `x`, epsilon is the exact fp32
  value `1e-5`. The lower mean square is the larger of
  `sum(max(abs(x[i])-e[i],0)^2)/H` and
  `max(norm2(x)-E,0)^2/H`; the upper is the smaller of the analogous upper
  bounds. All lower/upper evaluations include outward f64 margins. Adding
  epsilon gives `D_min` and `D_max`. Coordinate propagation uses the whole
  interval `[1/sqrt(D_max),1/sqrt(D_min)]`; Euclidean propagation uses
  `max(abs(gain))*E/sqrt(D_min)`. The device sum's error is bounded using the
  **upper** sum and the actual cooperative depth `H/threads+62`; its denominator
  lower bound subtracts that error and includes scalar rounding. A nonpositive
  lower bound or possible sum overflow refuses. Thus a near-zero input is
  explicitly conditioned by epsilon (inverse scale about 316), never by an
  assumed unit scale. Reference arithmetic defects are computed at the fixed
  reference point and added to the device arithmetic bound.
- **Dot and RoPE.** A dot propagates the smaller of `sum(abs(w[i])*e[i])`
  and `norm2(w)*E`. Its arithmetic budget uses `sum(abs(w[i])*(abs(x[i])+e[i]))`
  and the actual device depth, plus the known reference dot's difference from
  its f64 sum and a bound on that sum's rounding. Using this reference defect
  is tighter than the local certificate's `gamma(2K)` source allowance; it does
  not inspect device values. Norm/dot reassociation uses the same `NormSquares`
  and `Dot` predicates as the local checks. An absent cooperative path with
  zero incoming error has zero budget. RoPE propagates both input coordinates
  through the supplied trig values and includes arithmetic/reference defects.
- **fp16 append.** Outward-rounded interval endpoints pass through monotone
  fp16 rounding. Nonfinite endpoints refuse. Prefix cache errors are zero;
  only the append spans carry propagated uncertainty into attention.
- **Attention.** The declared head envelope is evaluated with upper bounds on
  Q/K products and V magnitudes; its `eta <= 1/16` and overflow restrictions
  still apply. Additionally, each token gets an input-derived score perturbation
  `d[t] = sum(abs(Q)*eK + eQ*(abs(K)+eK))/8`. Let `p[t]` be the real softmax at
  the reference Q/K, `c[j]=sum(p[t]*V[t,j])`, and
  `Z_min=sum(p[t]*exp(-d[t]))`. An upper bound on the change of the real
  weighted value is
  `sum(p[t]*(abs(V[t,j]-c[j])*expm1(d[t])+eV[t,j]*exp(d[t])))/Z_min`.
  This follows by centering the numerator at `c[j]` before bounding the changed
  positive denominator. It accounts for the appended token's probability,
  rather than giving one uncertain append the mass of the entire prefix.
  The result adds the declared numerical envelope, with f64 evaluation margins.
  The probability/centering margins grow with the f64 logit magnitude bound;
  they are not a fixed relative tolerance on softmax probabilities.
- **Residual and SiLU·up.** Residuals add incoming errors and the rounded-add
  budget. SiLU uses `abs(SiLU') <= 5/4`: with sigmoid `s`,
  `abs(x)*s*(1-s) <= 1/4`, since `cosh(x/2)^2 >= 1+x^2/4 >= abs(x)`.
  The whole possible gate/up interval must remain inside `[-80,80]`.
  Product cross terms, declared exp error, scalar rounding, and reference
  defects are included. Down uses the same dot and residual rules.

[inferred] Dropping signed matrix structure at every stage yields a valid but
unusable seed bound. Two additional deterministic bounds preserve it:
[`layer_bound_norm.rs`](src/layer_bound_norm.rs) bounds a matrix's Euclidean
operator norm by `norm_inf((W^T W)^8)^(1/16)` (or the smaller `W W^T` Gram),
including f64 Gram/product errors, and the standard Frobenius and
`sqrt(norm_1(W)*norm_inf(W))` bounds. Three squarings suffice; this is not a
random spectral estimate. macOS uses the system Accelerate f64 BLAS, with a
Rust multiplication fallback elsewhere. The f64 dot/add and transcendental
error assumptions join the trusted numerical base; no external Rust crate is
added. Reductions are inflated by `1+65536*EPSILON_f64`, and the Gram error is
propagated through each square. No GPU computation supplies these bounds.

[inferred] [`layer_bound_ffn.rs`](src/layer_bound_ffn.rs) additionally carries the
signed affine error through norm2, gate/up, SiLU and down. At the reference point,
write `J_N` for the norm Jacobian and
`J_F=[diag(up*SiLU'(gate)), diag(SiLU(gate))]`. The residual error's linear map
to the output is `I + W_down J_F W_gu J_N`. Each row is bounded against both
`e` and `E`; independent local arithmetic errors propagate through the
corresponding remaining maps. This is not linearization without a remainder:

- RMSNorm's remainder has Euclidean bound
  `3*max(abs(gain))*E^2/(sqrt(H)*D_min)`.
- Since `abs(SiLU'') <= 3/4`, the activation remainder at coordinate i is at
  most `(3/8)*abs(up[i])*dg[i]^2 + (5/4)*abs(dg[i]*du[i])`. Down propagates
  these terms by absolute weights, with a second bound from the largest
  eigenvalue of the corresponding two-by-two quadratic form and `E_gu^2`.
- Both reference arithmetic defects and errors in evaluating the f64 affine
  matrices are included. Taking the smaller of this bound and the ordinary
  forward bound is sound because each separately bounds the same final error.

[inferred] **Refusal policy:** require every coordinate of `B_final` to be finite,
nonnegative, nonoverflowing, and at most
`max(2^-10, max_i(abs(R[i])))`. Otherwise `compare_layer` returns `E_ENVELOPE`,
even for a perfect device result. This permits uncertainty up to the reference
output's peak scale, with a `2^-10` absolute floor for near-zero outputs. It is a
coarse usefulness threshold, not a promise of percent-level accuracy or model
quality. Local checks can reject errors much smaller than this global limit.

[observed] On the seed `0xcafef00d` fixture, `max(B_final)` is approximately
**1.00313**, with reference peak **1.20565**. This input-only bound is identical
for the reference replay, device run, and an accepted perturbed output. The
bound is substantially looser than the withdrawn `0.01154` replay figure.
The existing final `+0.125` and untouched-prefix corruptions still reject.
The cancellation/near-zero-norm review scenario passes every local check with
output **202.97284** against reference zero, but now refuses with `E_ENVELOPE`
(`max(B_final)` approximately **2708.51**, threshold **0.0009765625**).
A separate mean-square-one fixture corrupts FFN by `0.00025` and computes down
exactly from it: every local check passes, but the final error **0.000250101**
exceeds its input-only bound **0.0000178662**, yielding `E_AGREEMENT`.


## TC4 schedule search and replay

[observed] `laser tile tune FILE --param NAME=V ... --search NAME=v1,v2,...
--out schedule.json` exhaustively enumerates the declared Cartesian product.
Every IR parameter is searchable. Reserved lowering choices are `MATMUL`
(`scalar`, `simdgroup`, `mpp`), `THREADS`, `GEMV_ROWS` (1–4), and `GEMV_UNROLL`
(1/2/4/8). Attention's `SPLITS` is an ordinary IR parameter. A reserved integer
choice also binds an identically named IR parameter if the source declares it;
[`q4_matvec_search.tile`](examples/q4_matvec_search.tile) uses this to express
`BM = ceildiv(THREADS,32)*GEMV_ROWS` explicitly. No tile size is guessed.
Defaults are SIMD lowering and 32 threads; supplying either GEMV choice selects
its explicit fused lowering, with one row/unroll when the other is omitted.
Existing lowering eligibility/fallback rules still apply and emitted stage
metadata reports actual matrix operations and scratch bytes.

[observed] Each candidate is instantiated, lowered, and TC3-checked before any
device access. The tool records original diagnostics for rejected candidates.
Admitted candidates run once and compare every output against the reference;
`E_AGREEMENT` excludes a candidate before timing. Known canonical GEMM and
recognized q4 GEMV use ordered CPU oracles tested against the interpreter;
other source programs use the interpreter. Inputs are deterministic synthetic
buffers, with exact SHA-256 hashes retained. Automatic matrix/GEMV envelopes
and attention's per-head envelope are reused unchanged; ordered paths and
integers remain exact. Outputs are also checked after every timed epoch.

[observed] `--epochs` defaults to 3 and requires 3–100; `--runs` defaults to 25
and requires 20–10000. Each epoch visits all surviving candidates in a changed,
recorded order. Each candidate/epoch starts a fresh driver process, compiles
its checked MSL 4.0 sources with safe/precise math, keeps resident buffers,
and warms its own plan for at least five dispatches and 250 ms. Each sample is
one command buffer's `GPUStartTime`/`GPUEndTime` interval. Attention samples
include both dependent dispatches and their buffer barrier. Compilation,
allocation, CPU reference, validation and I/O are excluded from timestamps.
There is no staged-SIMD conditioning pass. Pooled median determines rank;
exact ties use declaration order.

[inferred] The predeclared default stability policy is `--instability 0.15`:
exclude when `max(epoch medians)/min(epoch medians)-1 > 0.15`. Equality is
allowed. This guard detects the recorded regime shifts; it is not a confidence
interval or a promise that subsequent device state will remain stable.
Non-finite epoch medians or spread are unstable. Sample intervals must be
finite and within the declared inclusive range 1 ns–60 s before ranking.
Unstable candidates retain all samples and cannot win. A search with no stable
eligible candidate returns exit 1, retains its journal, and writes no schedule.

[observed] Admission, replay, and each timing epoch acquire
`~/projects/laser-lanes/.gpu-timing.lock` with atomic `mkdir` and release it
with `rmdir`. TC3 emission and CPU reference preparation precede acquisition;
epoch dispatches reuse that checked source without nesting acquisitions.
Contenders retry every 15 seconds. The `pid` file records the holder PID and
lock start time (Unix nanoseconds). Only a dead recorded PID permits recovery;
a live/reused PID, missing PID file (shell holder), or incomplete owner record
is never taken over. SIGINT/SIGTERM set a cancellation flag; watchdog unwinding
kills the owned process group and reaps the child before releasing the lock.
Cleanup failure is fatal. Candidate work, including driver compilation, is
bounded to 120 seconds; snapshot commands each have a five-second watchdog.
All children use separate process groups and are killed/reaped on handle drop.
The absolute epoch budget is 540 seconds, below the ten-minute hold limit.
It is checked after every dispatch, before completing an epoch, and before
publication; exhaustion aborts the search without publishing a partial winner. A space exceeding 4096
candidates is rejected before search, without pruning. Existing output or
journal paths are never overwritten. Timing evidence is explicitly unofficial
(Studio B, shared); process snapshots do not prove GPU exclusivity.

[observed] `schedule.jsonl` (the output path with extension `.jsonl`) records
all declared candidates, checked stage geometry, source/input/reference hashes,
envelopes, diagnostic rejections, validation results, raw samples, warmups,
loads/process snapshots, epoch order/lock duration, ranks and selection. Source
provenance includes embedded tile text, its path/hash, the driver source hash,
and the executable hash. Post-timing disagreement retains its samples before
rejection. The final `laser-tile-schedule-v1` JSON stores `winner`, fully specified
`schedule.parameters`, `threads`, `matmul`, optional `gemv` rows/unroll,
`provenance`, `evidence`, ranking metadata and the journal SHA-256. Parameters
must be exact JSON integers with magnitude below 9e15. Publication is atomic.

[observed] `laser tile run --schedule schedule.json` uses the embedded source,
recomputes the journal SHA-256 and verifies its completed selection before
re-lowering. The document's winner, canonical schedule (including unused
parameters and all lowering choices), and evidence must match that winner's
checked row. It must have no rejection, be stable, and contain every declared
epoch and sample. Replay recomputes ranks from retained intervals and requires
the selection to win. It rechecks the source hash and TC3, then compares emitted
MSL, dispatches, input/reference hashes, numerical envelopes, driver source
hash, and canonical schedule embedded in the evidence. Older v1 documents
without this evidence require retuning. The journal path is absolute when
published; moving evidence requires updating that path in the schedule.
It runs the device once and revalidates every output. It reports correctness,
not a benchmark time. Schedule overrides and debug-check bypasses are refused.
The source's original filesystem path is provenance, not a replay dependency.
`tune::load_checked(path)` exposes the same verified `Schedule`/`Program` pair
for host-plan consumers; they must preserve bindings and dispatch dependencies
and perform device validation on their actual inputs. The schema and API are
for current tile plans, not a claim that standalone winners optimize a layer.

<a id="tc6-prefill-reference-and-local-envelopes"></a>

## TC6 prefill reference and local envelopes

[observed] `prefill::lower(Schedule)` builds the fixed M=512 graph using the
existing `layer::HostPlan`. Shapes are hidden 2048, FFN 8192, 32 query heads,
8 KV heads, dimension 64, and q4b32 weights. The resident cache is
`half[8,512,64]`, initially empty. RoPE/cache writes cover exactly positions
`0 <= t < 512` of every head. `layer::check_plan` checks canonical stage
coverage, exact allocations, byte/stride bindings, input availability, aliases,
and dependency paths for this variant, then runs TC3 on every final kernel.
The generic driver executes one command buffer with buffer barriers between
its ordered dispatches. The interface is Rust graph IR, as for the decode layer;
this does not add a new Laser or tile-text grammar.

[observed] The reference operations in `prefill_reference.rs` and
`bench/tile/prefill_reference.h` use the decode definitions, extended over
ascending token positions: RMSNorm with ascending fp32 FMA and epsilon 1e-5;
ascending-K fp32 FMA projections with exact fp32 q4b32 unpacking; the same
base-10000 RoPE split-half pairing; fp16 cache conversion; attention below;
fp32 residual adds; and `gate / (1 + exp(-gate)) * up`. Inputs, weights,
gains, and trigonometric tables are outside the timed interval. The C++ fixture
reuses the decode seed and generation order for every weight and gain.
The optimized CPU GEMM vectorizes *different output coordinates*, preserving
ascending K within each coordinate. It does not substitute a reassociated BLAS
oracle for the reference.

### `attend_prefill`

[observed] For query position t and query head h, the KV head is `floor(h/4)`.
The reference computes, in ascending dimension order, the 64-fma dot
`score[j] = dot(Q[t,h], K[h/4,j]) / 8`, for j=0..t. It takes the maximum over
this entire causal prefix, computes `exp(score[j]-maximum)`, and adds the
exponentials in ascending j. Each output coordinate is an ascending-j fp32 FMA
of `(exponential[j]/denominator) * V[h/4,j,d]`. This is full stable softmax;
the online algorithm is a lowering, not a different reference definition.

[observed] The selected schedule owns 8 queries × 64 dimensions per SIMD group.
It visits 32-key tiles in ascending order. SIMD-group 8×8 matrices compute QK
and PV; queries and probabilities are explicitly rounded to fp16 operands,
while matrix accumulators, row maxima, denominators, and carried numerators
are fp32. Scores for `j > t` become negative infinity before exponentiation.
Each tile updates `m'=max(m,max(tile_scores))`, `alpha=exp(m-m')`,
`l'=alpha*l+sum(exp(tile_scores-m'))`, and
`v'=alpha*v+sum(half(exp(tile_scores-m'))*V)`. Final division uses l.
Q, transposed K, probabilities, scores, carried values, and row state occupy
8,800 bytes of declared threadgroup storage. All internal publication/reuse
barriers are unconditional over its one complete SIMD group.

[observed] The alternative `attend_prefill_simple` uses one SIMD group per
query/head, two coordinates per lane, `simd_sum` dots, and ascending 32-key
blocks with one online update per token. It never rounds Q or probabilities
to fp16. Both variants declare conservative reads of the full selected KV
head and exact query/output rectangles; the template's causal restriction is
part of its trusted functional meaning, exercised by causal device tests.
TC3 checks memory and participation, not the softmax equation.

[inferred] The explicit envelopes below assume IEEE fp32 accumulation with
unit roundoff `u=2^-24`, fp16 operand conversion with subnormals retained and
`u16=2^-11`, and relative error at most `8u` for each precise fp32 exponential.
These are trusted arithmetic assumptions, not measured worst cases or vendor
proofs. Both paths reject nonfinite inputs, possible overflow, and a logarithmic
budget above 1/16. fp32 flush-to-zero is covered by an additive term.

[inferred] For each query/head and prefix length L=t+1, let
`P=max_j sum_d |q_d k_jd|`, `Ph=max_j sum_d |half(q_d) k_jd|`,
`Dq=max_j sum_d |(q_d-half(q_d)) k_jd|`, and `Vmax=max_jd |V_jd|`.
The binary64 reductions forming these quantities are outward-inflated.
Write `gamma(n)=nu/(1-nu)`. The dot discrepancy is
`delta=(gamma(64)+gamma(33))*P/8` for the scalar-dot path, or
`delta=(gamma(64)*P+gamma(128)*Ph+Dq)/8` for the matrix path.
The terms respectively cover ordered reference FMAs, the actual device
reduction, and (only for matrices) query conversion. Set
`S=P*(1+gamma(64))/8+delta`, `T=L` for scalar-dot or `ceil(L/32)` for matrices,
and `A=gamma(4T+16)` or `gamma(4T+32+16)` respectively. Then use

```
B = 2*delta + 8*u*S + 2*(T+4)*8*u + 2*A + 2*gamma(L+3)
Q = 0                         # scalar-dot schedule
Q = 2^-11 + L*2^-25            # matrix schedule only
E = Vmax * (expm1(B) + exp(B)*Q + 2*gamma(2L+2T+10))
    + 64*(2L+10)*FLT_MIN*(1+Vmax)
```

[inferred] The first term accounts for changed logits and normalization.
Online maxima are monotone, so summed rescaling distances telescope within the
score range; the subtraction-rounding term depends on S, not T*S. The T terms
cover repeated exponentials and state updates, while the reference denominator
has L ordered additions. A matrix probability conversion has error at most
`u16*p + 2^-25`; rescaling factors are at most one and the stable denominator
is at least one. Summing these errors gives Q. Its contribution is multiplied
by `exp(B)` to cover denominator/state perturbation. The remaining gamma term
covers signed numerator accumulation and final division. The scalar path gets
neither Q nor the query-conversion budget. `attention_budget` selects the
argument from the actual emitted `Flash` versus `Attend` instruction, not from
a blanket tolerance for attention or all floating-point programs.

### Projection and other local checks

[observed] Unfused projections run exact q4-to-fp32 unpacking and explicit fp16
conversion to a K×N resident matrix, followed by the existing MPP full-K
lowering through `tune::lower_schedule`. Fused projections perform those same
conversions in K-tile operand staging and carry an fp32 cooperative accumulator
between synchronous MPP calls. The templates declare all device and scratch
footprints. The selected unfused arm includes dequantization *on every layer
invocation*; it does not benchmark a pre-dequantized weight cache.

[inferred] For one projection coordinate let x,w be the reference operands,
xh,wh their fp16 conversions, and dx=x-xh, dw=w-wh. With K products and block
size BK, the declared bound is

```
E = ||dx||2*||w||2 + ||xh||2*||dw||2
    + gamma(K)*||x||2*||w||2
    + gamma(2K+2*(K/BK)+4)*||xh||2*||wh||2 + 1e-28
```

[inferred] Cauchy–Schwarz bounds operand perturbations and absolute product
sums. Norms are inflated for binary64 summation error. The last gamma is a
conservative fp32 matrix accumulation path bound, including tiled carries;
the reference uses ascending FMAs. The additive floor covers fp32 underflow.
Overflow of either absolute-product bound is rejected. This budget is present
only for `CooperativeMatmul` or fused `Q4Matmul`, the same actual instructions
that perform the matrix lowering. Removing the reassociating path gives zero
automatic projection budget. Existing generic integer and scalar envelopes
are unchanged. Half operands are compared exactly, including every unfused
weight conversion.

[inferred] RMSNorm uses the decode derivation with 32 lanes: reference depth
2048, device depth `2048/32+31`, rsqrt allowance `16u`, and the existing
underflow allowance scaled by the gain. This automatic term exists only when
the emitted `Norm` collective is present. RoPE, residuals and cache writes are
checked exactly on their checked inputs. SiLU uses `32u*abs(reference)+1e-30`
under the explicit `abs(gate), abs(up) <= 80` finite-exponential domain, covering
both exp implementations, division and multiplies; its fp16 output conversion
is separately exact. Tests remove reassociating paths and require their
budgets to disappear.

[observed] `prefill::compare_layer` and the independent native replay check
every stage in dependency order on already checked predecessor buffers.
Each local reference and bound is computed without consulting that stage's
output. The final residual therefore has an exact local check; changing a
real device output by 0.125 is rejected. The native and Rust full reference
implementations agree bit for bit on 22,544,384 coordinates in the fixed
fixture. **The local checks carry the guarantee.** No final composed budget is
reported as an independent end-to-end bound, and these synthetic checks do
not establish trained-model prompt/token agreement.
