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
