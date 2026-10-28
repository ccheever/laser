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
(1–1024) and `simdgroup_matrices` flag. The caller supplies these options; the fused GEMV path defaults to one row
per SIMD group and unroll one, overridable through `gemv::lower_with_schedule`. Tile extents still come from the instance's named parameters. Each
program maps to one threadgroup; grid axis 0 maps to Metal x and axis 1 to y.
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
requested, and `simdgroup_matrices` is enabled. Otherwise it uses scalar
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

[observed] The driver uses runtime `newLibraryWithSource`, MSL 3.1,
`MTLMathModeSafe`, and `MTLMathFloatingPointFunctionsPrecise`; the printer also
disables contraction and reassociation. It queries pipeline thread limits,
static threadgroup memory, SIMD width, and device buffer limits before
dispatch. One command buffer performs one dispatch. `GPUStartTime` and
`GPUEndTime` are returned separately, with their difference as device seconds;
compilation, file I/O, and host waiting are excluded. Output files are written
only after successful completion, and Rust updates caller buffers only after
all outputs are decoded. On non-macOS, driver building reports
`E_DEVICE_UNAVAILABLE`. Ordinary tests do not build the driver or access Metal.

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
`simdgroup_matrices=false` also retains the ordered scalar path. General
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
only after agreement. `--threads N` and `--scalar` select the lowering; the
CLI's caller-side defaults are 32 threads and eligible SIMD matrices enabled.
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
