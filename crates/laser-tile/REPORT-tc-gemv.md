# TC4 item 1: q4b32 GEMV

## What was built

[observed] Added a fused matrix-vector lowering for the graph in
`examples/q4_matvec.tile`: lanes stride K, unpack q4b32 exactly, use fp32
vector accumulators and explicit FMA, reduce with `simd_sum`, and store only
from lane zero. `gemv::lower_with_schedule` exposes rows/SIMD group and unroll;
thread count remains in `LoweringOptions`. BM retains source ownership.
Ragged rows, block counts and logical K are masked. There is no threadgroup
scratch or materialized dequantized matrix.

[observed] New modules contain the lowering, fixed numeric/vector expressions,
checker rules, envelope and tests. Shared source files contain small dispatch,
enum and module hooks. `Instruction::SimdSum` declares complete SIMD
participants. TC3 checks participation, unique stores, every vector-read cell,
alignment, and explicit range-checked 32-bit offsets; emission still checks
the exact final program. The sum's reference is a documented five-round XOR
butterfly. Vendor tree differences use a gamma budget selected by the same
predicate as the lowering. Scalar and integer paths gain no tolerance.

[observed] Added an offline checked-candidate emitter, a benchmark reusing the
native fixture/clock, timing-lock orchestration, raw results, and
[the timing report](../../bench/tile/TILE-GEMV.md). No dependencies, network
operations, sub-agents, commits, or pushes were used.

## What was verified and how

[observed] All timings below are **unofficial (Studio B, shared)**. Four final
counterbalanced epochs supply 100 samples per arm/shape. Compiler medians
are **12.875 / 11.458 / 23.417 / 27.229 µs**, versus contemporary native
**13.875 / 13.042 / 25.958 / 32.542 µs**, for q/o, k/v, gate/up and down.
All four meet the +10% native bar; the compiler is 7.2–16.3% faster. MLX
medians are **14.625 / 13.833 / 20.479 / 29.125 µs**; MLX leads gate/up by
14.3%. The final 108-candidate sweep varied all three lowering parameters.
Every reported timing held the shared lock, with load/process snapshots;
each hold was under 35 seconds. Mixed-regime earlier epochs are retained
separately, as explained in the timing report.

[observed] Device differential tests compare every output of all four selected
schedules and M/K=19/105 and 7/33 against the ordered tile interpreter and a
separate register/tree reference. Maximum ordered-reference error was
`1.3733e-4`. An exhaustive vector-unpack probe checks 2,097,152 values
bit-for-bit, covering all finite fp16 scales and nibbles. Tests reject
corrupted returned device outputs, divergent collectives, partial groups,
duplicate writers, misaligned reads, and narrowing overflow. A CLI
`laser tile run ... --device` ragged-row smoke run also agreed on all 19 outputs.

[observed] Verification:

- `LASER_TILE_DEVICE=1 cargo test -p laser-tile -- --nocapture --test-threads=1`:
  **64 passed**, including actual Metal execution; no failures.
- `cargo build --workspace`: passed.
- `cargo test --workspace`: **847 passed, 3 ignored, 0 failed** across 22
  reported suites, including doc tests. Device tests are separately gated above.
- `npm run check`: passed in 9.14 seconds on the final run, including 22/22 caps regression
  tests, issue validation, and LLP validation (0 errors, 0 unchecked).

[observed] An exploratory `cargo fmt --all -- --check` failed on existing
workspace formatting and the then-unformatted new code. New modules were
formatted with `rustfmt`; unrelated formatting was left alone. Initial Metal
compilation exposed an integer-promotion error in the first bytewise scale
load, corrected before successful device checks. The initial lowering missed
the speed bar; aligned loads and checked native-width offsets closed it.
Raw verification logs are under `bench/tile/results/tile-gemv/`.

## What is open

[observed] The optimized recognizer covers the zero-initialized q4-load /
dequant / fp32-activation matmul carry graph, including ragged input tails.
Other activation storage types, nonzero initializers and arbitrary epilogues
retain the existing generic path. Public schedule parameters are available
to the separate tune-driver lane; this lane does not add a general optimizer.

[inferred] No missing lowering feature prevents the requested native bar on
these four shapes. The remaining gate/up gap to MLX does not identify a
specific missing feature; this bounded sweep cannot establish that cause.
Shared-machine timing regimes and outliers limit predictions for a quiet
machine. Functional lowering preservation and Apple's floating implementation
remain trusted and differential-tested; no new Lean lowering-refinement proof,
whole-layer performance or token-agreement result is claimed. The existing
q4 unpacking proof covers the unchanged numerical layout, not the MSL compiler.
