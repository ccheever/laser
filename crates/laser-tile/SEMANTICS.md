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

[inferred] This subset keeps the future TC2 emitter and TC5 semantics small.
It deliberately leaves schedule search, barriers, thread mapping, device
rounding envelopes, general attention, and validation of a lowerer's functional
preservation to the other lanes. A schedule can change floating grouping
(e.g. tiled row sums); compare the device to the reference for **that**
instantiation, and assess cross-schedule differences under the declared device
tolerance envelope from LLP 0010 §5.3.
