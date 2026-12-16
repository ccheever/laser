# GPU measurements

## Coverage

The lane covers the eleven shared GPU path modules at the pinned Exact3
revision. The Laser changes are confined to examples/exact3/gpu/measurements
on lane/gpu-measurements. No shipping Rust files changed.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 3 | 8 | 2580 |
| 2 | 3 | 268 |
| 1 or 0 | 0 | 0 |
| Total | 11 | 2848 |

Nine sources (1349 lines) are complete in K. Admission (765 lines) is
partial for the diagnostic reason below. The 734-line test file is
replayed. The two manifest registrations and quads.rs have real example
clients but no dedicated dependent test target, so they stay at rung 2.
The six unmodified test runs include both direct and overlapping cases.

## Checks

- Both K archives build with RUST_TREE unset. Lean approved 910 sites
  with 504 residual in the judge and 622 with 350 residual in fixtures.
- 447 tests per optimized, sanitizer and Pilot arm. Node ran 179 Wasm
  tests. The initial pixel test exceeded the default 64 KiB Wasm stack.
  A 4 MiB link setting fixed it without shrinking the test.
- 134 harvested records, 27 fixture cases and 20 device traces. Separate
  native comparisons matched one million small records and one million
  mutated frame inputs, including 594730 rejected frames.
- 29 fixed K mutations refused. The equality change alone failed eight
  tests. A negative adapter control failed two original tests. The two
  sampled sweeps tried 36 mutations in total. Five initial gaps have
  focused regression cases. Two equivalent faults are documented in
  mutation-survivors.tsv.
- Per implementation, the module tests passed 15, Vulkan admission 46,
  Metal admission 17, Metal bars 2 with 4 ignored upstream, Metal
  no_translator 1 and Painter memory_and_seeds 12. That is 93 passes
  per implementation. Both matched_metal and matched_wgpu ran live.
- Nine paired 200000-call batches had median elapsed times 375000 ns
  Rust and 552542 ns K, with median peak RSS 2080 KiB each. The K median
  was 47% slower. Raw samples are in oracle/bench.csv.

## Blockers and handoff

The stock and K Painter bake example both exit 101 with
"assertion `left == right` failed: painter fixture registration must match the bake".
The pinned registration specifies Texture for a TextureUnfilterable
binding. No Painter bake result is published. Preserve the pinned bytes
until the upstream fixture and its reference change together.

K returns a failure status and range. The admission adapter preserves
the tested launch panic but does not reproduce every Rust library
diagnostic. Device failures compare outcomes and call order. Exact panic
payloads are outside that comparison. BLOCKERS.md records probes for panic, u128, host callbacks and
toolchain friction. The arithmetic and callback gaps have K implementations
using limbs and explicit device actions.

The final ./check.sh run passed end to end and wrote evidence.json.
The check records the failing Painter example separately and verifies
that the two runs encounter the same discrepancy. All 11 file names
and 2848 Rust lines were checked against the reference tree.

The repository-wide npm run check exceeded its 60-second limit three
times. The last output was "Gate exceeded its 60-second budget." and
"4 check(s) failed in 60.09s." Each individual command passed, including
all 22 caps tests and all 2307 reference checks. See BLOCKERS.md and
research.md for the errors, probes and handling. The next integration
step is an independent audit. No rung 4 claim is made.
