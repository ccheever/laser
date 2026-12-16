# Vulkan access group report

The lane covers nine assigned Rust files and 1,877 physical lines. The
highest evidence is rung 2. Three source rows are still partial. The
experimental adapter is insufficient to qualify a shipping replacement.

| Rung | Files | Rust lines | Breakdown |
|---|---:|---:|---|
| 0 | 2 | 724 | trace and indirect readback support |
| 1 | 0 | 0 | |
| 2 | 7 | 1,153 | 3 complete (229), 3 partial (748), 1 replayed (176) |
| 3 | 0 | 0 | blocked |
| 4 | 0 | 0 | coordinator only |

## Checks

From the access directory run `./check.sh` with the lane environment.
The default command records the failed integration attempts as well as
the differential gate. `./check.sh integrated` is the strict gate.
The branch includes coverage.csv, evidence.json and the mutation record.

- The release library builds with Lean. It approved 442 of 758 sites
  with 316 residual. The original, unchanged shared schema is used.
- Of 22 passing native comparison cases, 21 reached K and one was a
  Rust control. The harness rejected each of 23 single-export bypasses.
  All 960 captured rows replayed in the 110-test suite. Four additional
  shared-module tests passed. Each suite ran under native O3, native
  ASan/UBSan, Pilot and wasm32.
- The six-file campaign refused 236 of 240 seeded mutations. All four
  survivors are equivalent as detailed in mutation-survivors.tsv.
- The lead's `python3 oracle/combined.py joined` passed native and wasm32
  after the integration merge. The linked access check passed ten cases
  and reproduced all 494 original rows. These are a subset of the 960.
- The stock and adapted Vulkan suites each passed 166, failed one and
  ignored 11. All six original access tests passed through the adapter.
  The adapted surface-tests library passed 118 and ignored 153.
  The Linux dependent exact-gpu-census passed 34 and ignored 13.
  Running its GPU frames explicitly failed. The indirect corpus test
  could not build.
- The convert_ticks benchmark recorded ten alternating pairs of 500,000
  calls with equal checksums. Peak process memory was 2,244 kB for
  both active arms and 2,176 kB idle. Raw samples are in research.md.
  The full table copy and linear lookup remain unmeasured regressions
  in the recording path.

## Remaining work

A real Vulkan driver, requested validation layer and pinned SPIR-V
validator are missing. Run the strict gate on a host with those
components and the required indirect draw features. The two support
files need the actual driver, surface and corpus campaigns. Do not
promote the ignored cases.

The outer queue still publishes the Rust-owned snapshot, accepts Rust
read descriptions, allocates native result storage and retains flight
owners. Replacing those edges needs the queue, commands and objects
groups and the lead's joined import support. See NOTES.md for the exact
request, BLOCKERS.md for failure output and research.md for earlier
failed trials and corrections. No compiler, shared type, other group or
reference source was edited by this lane.
