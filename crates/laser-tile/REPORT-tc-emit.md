# TC2 MSL emitter and host driver lane report

## What you built

[observed] Implemented the four TC2 items in LLP 0010 §5.7.6, building on
TC1's checked `Instance` boundary. The pipeline is now **tile IR instance →
`ThreadgroupProgram` → MSL**. The public representation in
[`src/lowered.rs`](src/lowered.rs) has typed indices and expressions, named
device/threadgroup buffers, indexed loads/stores, loops, conditional masks,
barriers, and explicit 8×8 SIMD-group matrix declarations, loads, multiply-
accumulates, and stores. No node carries arbitrary MSL text. The printer
prints this data directly; its fixed numeric support functions have no memory
effects. Matrix-operation counts are derived from the inspected instructions.

[observed] Lowering covers elementwise arithmetic and conversions, sum/max
reductions along either axis, fp32-accumulator matmul, q4b32 dequantization,
and simultaneous/nested/empty loop carries. Ordered scalar products/reductions
keep the reference order. Floating matmul selects matrix operations when all
three tile extents are multiples of eight and complete 32-lane SIMD groups
are requested. F16/f32 operands use half/float matrices; bf16 widens through
explicit f32 staging. Other shapes or `--scalar` use ordered scalar lowering.
Loads and stores preserve edge masks and custom padding. Affine origins are
normalized with TC1's validator before printing, so algebraic cancellation
cannot reintroduce overflowing intermediate expressions.

[observed] Library callers supply `LoweringOptions` explicitly, including
thread count and whether to use eligible matrix operations. Each SSA value
has a distinct threadgroup array; explicit uniform barriers separate
operations. The raw allocation cap is conservatively 32 KiB. No memory reuse,
pipelining, schedule search, or hidden heuristic optimizer was introduced.

[observed] Added an Objective-C driver, written and compiled by Rust with
`clang -fobjc-arc -O2 -framework Metal -framework Foundation`. It runtime-
compiles MSL 3.1 with safe math and precise functions, checks actual pipeline
and device limits, binds little-endian files, performs one dispatch, returns
`GPUStartTime`/`GPUEndTime` and their difference, and writes outputs after
successful completion. Its source-hashed binary is cached in
`target/laser-tile/`. Per-run scratch is unique and cleaned up; Rust updates
caller outputs only after complete successful decoding. Non-macOS execution
returns a diagnostic. No external Rust dependency was added.

[observed] Added `laser tile check`, `emit`, and `run`, with repeatable
`--param NAME=VALUE`, `--threads`, `--scalar`, `--device`, `--input NAME=FILE`,
and `--output NAME=FILE` as applicable. `emit` prints MSL; `run` uses nonzero
deterministic synthetic inputs unless files replace them. Device runs report
agreement, declared envelopes, checksums, and GPU timestamps. Parameterized
`check` requires concrete parameters for full TC1 shape/bounds validation;
it diagnoses missing values rather than guessing a schedule. Added its
`laser why E_PARAMETER` page. The full public contract and invocation examples
are in [`SEMANTICS.md`](SEMANTICS.md).

## What was verified and how

[observed] Device validation ran on 2026-10-28 UTC on Apple M5 Ultra, 80 GPU
cores, Metal 4; macOS 27.0.1 build 26A434; macOS SDK 27.0; Apple clang
21.0.0 (`clang-2100.3.34.2`); standalone Apple Metal compiler 32023.921
(`metalfe-32023.921.6`). Rust was 1.99.1 and Node 26.11.1. All commands used
local tools; Cargo ran offline. No network, sub-agents, commits, pushes,
stashes, or process killing were used.

[observed] `LASER_TILE_DEVICE=1 cargo test -p laser-tile device_ --offline --
--nocapture --test-threads=1` passed all eight device test functions. It checks
multiple schedules for vector add, row/column reductions, GEMM, and fused q4
matvec; non-divisible output/K edges; oversized ownership tiles; 1, 7, 32, 64,
and 128 threads; scalar fallbacks; multiple and inactive SIMD groups; both
reduction axes and max padding; simultaneous, nested, and empty carries;
negative masks; integer wrapping/casts; NaN and signed-zero handling; and the
separate-product/add FMA counterexample. Device tests return without Metal
work unless `LASER_TILE_DEVICE=1`.

[observed] The final pass made 55 single-dispatch runs. Their recorded GPU
spans totaled about 1.5 ms; individual spans were below 0.2 ms. These are
correctness observations while another lane used the same GPU, not timings
from a quiet benchmark machine.

[observed] Exhaustive device fixtures check every 65,536 f16 encoding and
every 65,536 bf16 encoding through widening and narrowing, bit for bit.
Standalone q4 dequantization checks 2,097,152 fp32 outputs: every fp16 scale
encoding with every nibble in each packed half, including signed zeros,
subnormals, infinities, and NaNs. These fixtures require exact encodings.

[inferred] For reordered/fused fp32 products, the declared difference bound
is `2*gamma(2*K)*(|initial| + sum |a*b|)`, with `gamma(n)=n*2^-24/(1-n*2^-24)`.
This bounds two evaluations relative to the exact dot product, assuming
finite, normal, non-overflowing arithmetic. Tests can replace the magnitude
sum by `K*max_abs_product`; K includes padded terms and carried tiles. The
automatic CLI envelope propagates magnitudes and absolute error through the
operation graph and carries, adding rounding, narrowing, and fp32 flushing
allowances. It rejects cases outside its supported assumptions rather than
claiming a bound. Absolute bounds accommodate cancellation; integer/packed
outputs remain exact under every envelope.

[observed] Mixed f16/bf16/f32 SIMD GEMMs passed their envelopes. The largest
observed ordinary matrix error was `1.430511474609375e-6`; all scalar
counterparts matched exactly. The smallest f16 subnormal multiplied by one
and accumulated eight times matched exactly in a SIMD matrix. The analogous
f32 fixture flushed to zero, differing by `8*2^-149`, within the explicit
flushing allowance. These are pinned device observations, not universal
floating-equivalence claims.

[observed] CLI smoke runs checked/ran an edge GEMM and reported agreement and
device time. Separate vector input files produced 19 output values identical
in the reference, device, and an independent Python expectation. The CLI's
emitted SIMD GEMM also compiled with
`xcrun metal -std=metal3.1 -fno-fast-math -c`. Build/test logs and smoke files
are under ignored `target/tc-emit-*.log` and `target/tc-emit-smoke/`.

[observed] `cargo build --workspace --offline` passed. The full
`cargo test --workspace --no-fail-fast --offline`, with device mode unset,
passed: 822 reported passes, zero failures, three existing ignored tests;
the eight gated device bodies do not run in that count. Strict
`cargo clippy -p laser-tile --all-targets --offline -- -D warnings` passed.
An earlier full-suite attempt caught the missing `E_PARAMETER` help page;
it was added and the complete suite passed afterward. Initial compilation
and local Clippy findings in the new code were corrected.

[observed] With all new files staged for the tracked-file scanners,
`npm run check` passed in 5.69 seconds: caps and all 22 caps regression tests,
issue formatting, and LLP reference/metadata validation passed, with zero
reference errors or unchecked references. `git diff --check --cached`
passed. Every source file is below 1,500 lines; the largest new Rust file is
`src/lower.rs` at 605 lines. No commit was made.

## What is open

[observed] TC3's race/barrier checker is not implemented here. Its input is
the public last-stage program; matrix instructions have documented collective
8×8 footprints and 32-lane participation requirements. Check that data and
print the same data. Functional preservation, the vendor compiler/driver,
matrix rounding, and the numerical envelope remain trusted; no Lean theorem
or whole-model accuracy guarantee is claimed.

[observed] Integer division is rejected by device lowering with
`E_UNSUPPORTED` until a checked runtime error channel exists. The reference
still supports it. Threadgroup staging can reject otherwise valid large
tiles at 32 KiB. Automatic matrix envelopes deliberately reject division
without a denominator lower bound, nonfinite inputs, potential overflow, and
integer conversion after inexact matrix arithmetic; explicit API envelopes or
scalar lowering remain available. No universal symbolic parameter checker,
GPU optimization, model-shape performance claim, or TC4 implementation is
included.

[observed] An optional combined strict Clippy invocation for tile and CLI
also reported six pre-existing warnings in `laser-syntax`. Those unrelated
sources were left unchanged; only the tile crate is claimed strict-Clippy
clean. The required workspace tests and repository gate are reported
separately above.

[inferred] The fixed program decisions need no change. This implementation
prioritizes inspectability and correctness. All device work consisted of
short single-dispatch correctness cases while tc-pins shared the GPU; the
timestamps are not performance baselines.
