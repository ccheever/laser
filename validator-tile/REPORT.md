# TC5 items 2 and 3: first tile proofs

## What was built

[observed] `validator-tile/` is a standalone Lake package pinned to
`leanprover/lean4:v4.34.1`. Its manifest has no package dependencies. Proofs
import `Std`; the build-time audit additionally imports the bundled `Lean`
metaprogramming library. No Mathlib or external library is used.

[observed] The governing context is [LLP 0010 §5.7](../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#57-matrix-work-and-the-tile-compiler),
especially §5.7.2, §5.7.4, and §5.7.6, and the Metal tile compiler scope
movement in [NOT-DOING](../rules/NOT-DOING.md). Foundation is empty; LLP 0010
is in current and remains Draft. This lane implements only TC5 items 2 and 3;
it changes no fixed program decision, Rust source, GPU code, or process gate.

[observed] [Q4.lean](Tile/Q4.lean) proves:

| Theorem in `Tile.Q4` | Checked statement |
| --- | --- |
| `scale_word_exact` | Shift/OR assembly reads the specified little-endian scale word. |
| `half_unpack_exact` | Shift/mask unpacking equals the arithmetic fp16 interpretation. |
| `nibble_exact` | For every 18-byte block and `i : Fin 32`, shift/mask extraction picks exactly the specified low or high nibble. |
| `scale_conversion_exact` | Every finite fp16 scale converts to fp32 without rounding. |
| `product_fits32` | The exact scale times centered integer has an fp32 encoding certificate. |
| `product_representable` | The rational specification value is representable in fp32. |
| `dequantization_exact` | The implementation's two conversions and RNE multiplication return the exact dyadic product, including its zero sign. |
| `implementation_eq_spec` | The returned rational equals `value16(d) * (q_i - 8)`. |

[observed] The finite scale has integer significand at most 2047 and exponent
between −24 and 5, with value expressed as significand times a power of two.
The centered nibble is an **integer** in [−8, 7], with magnitude at most 8.
The product's significand is at most 16376, below 2^24, and its exponent
remains between −24 and 5, inside fp32's [−149, 104] encoding window.
`Tile.Binary.round32_exact` proves that RNE leaves every such certificate
unchanged: the discard count is zero, no carry occurs, and overflow is absent.

[observed] [Output.lean](Tile/Output.lean) proves `address_injective` and
`exactly_one_owner` for arbitrary natural M and N and positive BM and BN.
The domain includes program-grid bounds, local-coordinate bounds, and output
bounds. The unique owner of `(r,c)` is
`(r / BM, c / BN, r % BM, c % BN)`. This includes partial edge tiles and
zero-sized outputs, for which coverage is vacuous.

[observed] The following is the complete set of authored specification and
implementation definitions used by these theorem statements. Their meaning is
the specification boundary; the kernel establishes consequences of these
definitions, not their correspondence to a shader or to hardware.

| Namespace | Definitions trusted as the mathematical specification |
| --- | --- |
| `Tile.Binary` | `Number` (Boolean sign, natural integer significand, signed exponent); `signed` (signed integer coefficient); `value` (exact `Rat` interpretation); `ofInt` (exact signed-integer conversion); `mul` (exact dyadic multiplication). |
| `Tile.Binary` | `Fits32` (significand < 2^24 and exponent in [−149,104]); `Representable32` (existence of such a representation with the specified rational value); `roundShift` (integer division with nearest/even tie handling); `round32` (finite binary32 RNE model, with overflow represented by `none`). |
| `Tile.Q4` | `Byte` (`Fin 256`); `Block` (`Fin 18 → Byte`); `scaleWord` (two-byte little-endian arithmetic specification); `exponent16`; `fraction16`; `Finite16`; `halfSpec`; `value16`; `nibbleSpec` (first 16 low nibbles, then 16 high nibbles); `centered`; `decode`. |
| `Tile.Output` | `gridSize` (ceiling division `(extent + tile - 1) / tile`); `Point` (pm,pn,i,j); `address`; `Valid`; `owner` (quotient/remainder inverse). |

[observed] The modeled implementation definitions are `Tile.Q4.scaleWordImpl`,
`halfImpl`, `nibbleImpl`, and `implementation`. The latter calls
`Tile.Binary.round32` for the scale conversion, integer conversion, and
product. Theorem proofs establish their agreement with the specification;
there is no assumed nibble-correctness or rounding-exactness hypothesis.
`Tile.Examples.block` is only a fixture and is not a headline theorem dependency.
The library boundary comprises Lean's kernel and core/Std definitions of
`Nat`, `Int`, `Rat`, integer powers, quotient/remainder, bit operations,
`Bool`, `Fin`, products, and `Option`.

[observed] Nonfinite scales are explicitly excluded by the theorem premise
`Finite16 (scaleWord b)`, which requires the fp16 exponent field to be below
31. All NaNs and both infinities have exponent field 31. Finite normal,
subnormal, positive-zero, and negative-zero encodings are covered. `value16`
is used as an fp16 interpretation only under that premise. Rational values
identify both zeros, while `Number.negative` and `dequantization_exact`
retain the multiplication's XOR zero sign.

[inferred] The model assumes IEEE binary16 interpretation and conversion
and multiplication using binary32 RNE semantics. Conversion and product
exactness are proved from those definitions. `round32` computes with mathematical integers: it
rebases large exponents exactly, discards precision/underflow bits with
`roundShift`, handles a significand carry, and detects overflow. It permits
unnormalized exact representations; normalizing or packing to a 32-bit word
does not form part of the theorem statement. These assumptions match the
brief's numeric model; their device/compiler realization remains an integration
boundary.

## What was verified and how

[observed] A clean `lake clean` followed by `lake build` succeeded in
**5.353 seconds wall time**, measured with Python's monotonic
`time.perf_counter` around the `lake build` subprocess. Cleanup time is
excluded; all five package Lean modules were rebuilt against the already
installed toolchain and bundled libraries. The default target is `Tile.Audit`.
Reproduce from the repository root with:

```sh
cd validator-tile
lake clean
lake build
```

[observed] [Audit.lean](Tile/Audit.lean) prints `#print axioms` for all 18
headline exports. The kernel reports only subsets of `propext`,
`Classical.choice`, and `Quot.sound`. Its additional build-time audit inspected
152 package declarations, including 83 theorem declarations (examples and
generated helpers included), rejected admissions and added axioms, checked
every owned declaration's axiom closure against those three standard axioms,
and rejected package execution overrides. Result: **zero admissions, zero
added axioms, only standard axioms**. No native-decision oracle is used;
concrete examples use `decide +kernel`.

[observed] [Examples.lean](Tile/Examples.lean) kernel-checks explicit expected
values for fp16 ±1, the smallest/largest subnormal, the smallest normal,
the largest finite magnitude of either sign, both zeros, and nonfinite
exclusion. It checks nearest/even ties in both directions, ordinary rounding,
fp32 underflow and overflow, all four ends of the nibble ranges, negative and
positive decoded products, extreme finite scales, subnormal products, signed
zero products, and partial/empty grid examples. These are supplemental checks;
the headline proofs universally quantify over blocks, indices, and dimensions.

[observed] `npm run check` passed: all budgets, all 22 caps regression tests,
issue formatting, and LLP reference/metadata validation. Because shared Git
metadata is read-only, this run used a temporary index and temporary object
directory under `/tmp`, initialized from HEAD and including every package
file. The temporary Git data was then removed. Node was v26.11.1 and Python
was 3.9.6. No Rust source was touched, so the lane's conditional
`cargo test --workspace` requirement does not apply.

## What is open

[observed] No proof obligations remain open for the two requested items under
the stated definitions and finite-scale premise. No claim is made about NaN
or infinity dequantization. The model includes a rounding computation but no
general refinement theorem relating that computation to an external IEEE
library, a packed fp32 instruction, Metal compiler output, or hardware.

[inferred] Integration must connect this model to the emitted nibble/scale
operations and the output program/local-coordinate mapping. These results do
not certify tile-operation semantics (TC5 item 1), integer address overflow in
machine code, barrier uniformity, arbitrary within-tile thread ownership,
split-K writers, accumulation order, or whole-kernel functional preservation.

[observed] The sandbox rejects staging into the shared worktree index
(`index.lock`: operation not permitted). Files remain in this worktree for
the orchestrator to stage and commit. No commit, push, stash, GPU operation,
or sub-agent was used.

# TC5 item 1

## What was built

[observed] Extended the existing zero-dependency Lean 4.34.1 package with
the complete operation set of [the TC1 reference](../crates/laser-tile/SEMANTICS.md),
under [LLP 0010 §5.7.6](../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#576-build-plan).
No fixed program decision changed. This implements the remaining TC5 item;
the earlier items 2 and 3 and their proofs remain intact.

[observed] [Scalar.lean](Tile/Scalar.lean) defines raw numeric words and packed
blocks, fp32 packing/unpacking, exact dyadic addition/multiplication rounded
with the existing `Tile.Binary.round32`, and division rounded from an exact
integer ratio. Infinities, arithmetic NaN canonicalization, signed zeros,
gradual underflow, overflow, and `max` are explicit. f16/bf16 conversions use
bits and RNE, preserving conversion NaN payloads and same-type identities.
Narrow floating arithmetic widens to fp32 and narrows after every operation.
Integer arithmetic wraps at its storage width; division truncates toward
zero, handles MIN/-1, and reports `E_DIV_ZERO`. Casts implement the documented
integer wrapping and floating saturation/truncation rules.

[observed] `Scalar.dequant` calls `Q4.implementation` for finite scales;
`dequant_finite` identifies its packed result and `dequant_uses_decode`
connects the reused computation to `Tile.Q4.decode`. Nonfinite scales use
explicit IEEE multiplication. Thus the existing finite dequantization proof
is reused, including its sign of zero, rather than replacing it with a
second unpacker.

[observed] [Semantics.lean](Tile/Semantics.lean) defines the instantiated IR
syntax and executable, total `Except String` evaluators. Shapes, literals,
parameters, and loop endpoints are resolved at the instantiation boundary;
access origins retain signed integer index expressions. The syntax includes
all load/store masks and custom load padding, splats, all five elementwise
operations, conversions, both reductions along either axis, explicit-initial
matmul, packed dequantization, and nested ordered loops with zero or multiple
simultaneous carries. Reductions and matmul fold ascending coordinates;
matmul rounds multiplication and addition separately. Loop-local names stay
local, and an empty loop returns its initial carries.

[observed] Programs read only input buffers and produce store events.
`evalOutput` extracts one output's unique store, checks its canonical
`pid*tile` origin and tile shape/storage length, and rejects an out-of-bounds
unmasked store. `outputAt` evaluates the owner program and selects its local
cell; `evalKernel` assembles every output in row-major order. It can recompute
a pure program for several cells, which keeps the denotation small.
`Main.lean` runs this same evaluator on exported text files.

[observed] [WholeKernel.lean](Tile/WholeKernel.lean) lifts ownership to the
actual `evalCode`/`evalOutput` results:

| Export in `Tile.IR` | Proved statement |
| --- | --- |
| `Successful.ofPrograms` | Successful checked output-store evaluation for each grid program supplies a semantic run; tile/cell well-formedness follows from the evaluator. |
| `whole_kernel_exactly_once` | Every in-bounds cell has a unique program/local-coordinate writer and a unique evaluated value, equal to `outputAt`; the proof invokes `Output.exactly_one_owner`. |
| `masked_store_matches` | A program's masked buffer update writes the bits its IR evaluation produced at the owned address. |
| `program_stores_commute` | Two program updates commute, including partial edge tiles. |
| `program_order_independent` | Any permutation of the program execution order gives the identical output buffer. |
| `complete_schedule_output` | Every complete grid schedule realizes `outputAt`, for any initial output contents. |

[observed] The premises are positive ownership tile dimensions, the
validator's ceiling-divided grid, canonical checked stores, and successful
program evaluation. Successful evaluation is necessary: the Rust validator
permits runtime integer division by zero. The premises do **not** assume
unique ownership, coverage, or commutation. All numerical bit patterns,
including nonfinite floats and q4 scales, have defined evaluator behavior;
the reused rational q4 equality theorem retains its finite-scale premise.

[observed] [semantics_export.rs](../crates/laser-tile/examples/semantics_export.rs)
is a zero-dependency Rust example. It validates the real `.tile` example
kernels, exports their instantiated syntax and input bits to `.input` files,
then executes `laser_tile::interpret` and writes `.expected` output bits.
The interchange starts with `tile-sem-v1`, grid extents, and a buffer count;
each buffer carries its name, element type, extents, read/write ownership,
element count, and storage words. Code uses whitespace-separated prefix
syntax. Words are unsigned decimal encodings; packed blocks are eighteen
wire bytes each, including the little-endian scale. Expected outputs contain
`name type count` followed by storage words. `Interchange.lean` parses these
files and preserves output declaration order. The Rust exporter supplies
syntax and inputs, not the Lean output computation.

## What was verified and how

[observed] A clean, **sequential** build of all ten package modules passed in
**8.259 seconds** wall time, measured around the build subprocesses, excluding
`lake clean`. Each module was built separately with `LEAN_NUM_THREADS=1`;
no parallel `lake` jobs were launched. The expanded `Tile.Audit` prints all
29 headline axiom closures and checks every owned declaration. It inspected
**784 declarations, including 240 theorems**, and reported **zero admissions,
zero added axioms, only standard axioms, and no execution overrides**. The
only permitted axioms remain `propext`, `Classical.choice`, and `Quot.sound`;
the new ownership/scheduling headlines use only `propext` and `Quot.sound`.
No native-decision oracle is used.

[observed] `SemanticsExamples.lean` checks rounding ties, signed zeros,
nonfinite arithmetic, underflow/overflow, bit conversions, integer wrapping,
truncating division, and division failure with kernel reduction. It also
constructs a concrete successful partial-edge kernel, applies the unique
writer and permutation theorems to it, and runs `#eval evalKernel fill`.

[observed] All **25 differential fixtures, 14,072 output elements**, matched
the Rust interpreter bit for bit, with no tolerance:

| Required example | Problem/schedule parameters | Output elements |
| --- | --- | --- |
| vector add | N=7, BN=4 | 7 |
| row sum | M=3, N=7, BM=2, BK=4 | 3 |
| GEMM | M=N=3, K=5, BM=BN=2, BK=3 | 9 |
| q4 matrix-vector | M=3, Q=3 blocks, BM=2, BB=2 | 3 |

[observed] The other 21 fixtures cover all five elementwise operations in
all five numeric types (13,200 elements), all 25 numeric conversion pairs
(600), both reduction operations/axes in all numeric types (70), nested,
empty, nonzero-start and simultaneous multiple/zero-carry loops (6),
negative masked origins (5), nonfinite q4 scales (160), a separate
multiply/add counterexample (1), and i32/u8 matmul (8). Arithmetic includes
the cross product of twenty edge words and 128 deterministic additional
pairs: NaNs, infinities, signed zeros, subnormals, rounding ties and overflow.
Both masked and unmasked stores/loads are exercised. Individual Lean file
runs took approximately 0.36–0.73 seconds, including startup.

[observed] Reproduce from the repository root; the module loop deliberately
keeps builds sequential even with an empty local cache:

```sh
cargo run -p laser-tile --example semantics_export -- /tmp/tile-semantics
cd validator-tile
for module in Tile.Binary Tile.Q4 Tile.Output Tile.Scalar Tile.Semantics \
  Tile.WholeKernel Tile.Interchange Tile.SemanticsExamples Tile.Examples Tile.Audit
do
  LEAN_NUM_THREADS=1 lake build "$module" || exit 1
done
for input in /tmp/tile-semantics/*.input
do
  LEAN_NUM_THREADS=1 lake env lean --run Main.lean "$input" \
    "${input%.input}.expected" "${input%.input}.lean-output" || exit 1
done
```

[observed] `cargo test -p laser-tile` passed all 25 tests.
`cargo test --workspace` passed **805 tests**, with **three existing ignored
tests and zero failures**, in 132.678 seconds wall time; it ran asynchronously
outside the repository gate. `cargo clippy -p laser-tile --all-targets -- -D
warnings`, `cargo fmt -p laser-tile -- --check`, and `git diff --check` passed.
The ordinary `npm run check` passed in 6.43 seconds, including all 22 caps
regression tests and zero issue/LLP validation errors. The Rust example is
663 lines; every added source is below the 1,500-line cap. Initial compilation
found missing helper/instance names and proof elaboration issues, which were
corrected before the successful builds; no failed verification is concealed.

[observed] The final `npm run check`, with a disposable Git index and object
directory including all seven new files, passed in **5.02 seconds** (5.227
seconds including command startup). It scanned the new Rust example, passed
all 22 caps tests, and reported zero issue/LLP errors. The temporary Git data
was removed afterward; the shared index and object database were untouched.
The initial rustfmt check requested formatting changes; `cargo fmt` applied
them before the successful final formatting check.

## What is open

[observed] No requested TC5 item 1 operation or ownership/scheduling proof
remains unimplemented under the stated boundary. The differential agreement
is measured evidence for the listed cases, not a universal Rust/Lean
refinement theorem. The Rust parser, validator, instantiation/export step,
and host storage binding are trusted boundaries. This work does not prove
the Rust validator sound or establish generic IEEE correctness of the bit
packing/conversion/division definitions against an external IEEE library.

[inferred] The executable numeric definitions, including `Binary.round32`
and the new packing/special-value rules, constitute the mathematical
specification. Device/compiler realization, Metal arithmetic envelopes,
thread/barrier checks, and functional preservation by a lowering remain
separate integration work. This lane ran no GPU work, changed no toolchain
or dependency pin, added no gate, and used no sub-agents. No commit, push,
stash, or shared Git-index mutation was performed.
