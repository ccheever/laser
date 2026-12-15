# Contract types coordination

**In progress.** The leader took the records group in 5f3292e7 and
published all 67 assignments. At ff3c572c6 there are no other landed
group sources or layout requests. See GROUPS.tsv for readiness and
LEAD-NOTES.md for the integration log. The report below the first
checkpoint heading describes the original three-file slice.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 | 58 | 25,659 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 9 | 1,064 |
| 4 | 0 | 0 |

Nine providers passed 1,451 vectors in 180 tests per arm and Wasm.
All 113 directed mutations were refused. Both joined targets approved
956 Lean sites and retained 847 residual. The unmodified suites passed
78 types, 2 analyze and 205 lower tests with three ignored. The
placeholder workload took 324.32% longer. The integrated checker
took 36.92% longer and requested 211,012 bytes versus 166,300.
No adoption. See research.md for mutation audit results and retries.

### Eight-provider checkpoint

Eight providers passed 1,332 vectors across 151 native, sanitizer,
Pilot and Wasm tests. All 95 targeted mutations failed. Joined builds
approved 781 sites with 615 residual each. The 40-layout import proof
and all 285 active overlay tests passed on compiler 378c10b8 and
rustc 1.100.1. The strings workload regressed by 416.64%. The first
metadata check failed on missing public docs and the harvester on
E0451. Both are fixed. Additional kmutate audits are in progress.

### Seven-provider checkpoint

Seven providers passed 1,037 vectors in 113 three-arm and Wasm
tests. The suite rejected 79 mutations. Both joined targets have 613
sites approved by Lean and 479 residual. The overlay passed 78 types,
2 analyze and 205 lower tests with the same three ignores. The compiler
hash at the start of the seven-provider run already matches 378c10b8.
The new runner also checks the hash and pin at exit. The shadow batch
regressed by 300.98%. Shipping Rust remains in place.

### Six-provider checkpoint

The six providers passed 917 vectors across 92 native, sanitizer,
Pilot and Wasm cases, plus 69 rejected mutations. Lean approved 544
sites with 408 residual on each joined target. All 285 active overlay
tests passed. Literal replay first gave 32/34 on an incorrect currency
message. The benchmark then reported assertion left == right failed
on the Debug form of empty surface arguments. Both are corrected and
retested. The latest checker regression was +32.67%.

### Five-provider checkpoint

The new sink and surface argument providers passed 136 operations,
10 three-arm and Wasm cases, and 16 mutations. Together with URL and
frames this is 659 vectors, 58 cases per arm and 54 mutations. The
40-record import probe passed separately. The joined native and Wasm
graphs have 309 approved Lean sites and 253 residual each. All three
integrated suites still pass with 285 tests and three ignores. The
only change outside replaced bodies in the scratch checkout selects
the new empty surface storage constructor. No reference tree edits.

At first the new equality mutation survived all ten tests. The
reverse empty-map comparison caught it. LSR0108 required named
arguments to base_compare. LSR0202 caught a mutation that removed
the only use of base_whitespace. Keeping the call and excluding
U+205F made the mutation a semantic check. The new diagnostics
workload took 537.55% longer with the adapter and requested 57,242
bytes per batch against 7,798. Keep Rust.

## First checkpoint

**Lead group complete. Crate assembly blocked.** Branch
`lane/contract-types-lead` contains the frozen interface and one writer
per file in dbd669ef. That commit precedes the first K body. The latest
local coordinator merge is 4c2a6677. The lead owns URL policy and
origins, ordered frame storage and lookup, all four frame constructors
and record member selection. No shipping change.

The files named here are relative to examples/exact3/contract/types
in the Laser checkout. See PLAN.md for dependencies and publication,
README.md for API and host boundaries, coverage.csv for all 67
assignments and evidence.json for commands, hashes and results.

| Highest rung | Files | Rust lines from the brief |
|---|---:|---:|
| 0 | 64 | 26,326 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 3 | 397 |
| 4 | 0 | 0 |
| Total | 67 | 26,723 |

The three rung 3 files are src/url.rs (292), src/frame.rs (50)
and src/frames.rs (55). They also passed rungs 1 and 2. At rung 0
there are 59 source files (24,339 lines) and five test files (1,987).
The four harvested scope fixtures are insufficient to claim a replay
of scope_tests.rs. Running Rust suites through the lead adapter confers
no evidence rung on the remaining files.

## Verification

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, Laser
  dc92ac9bdf9c69cb80b57c2959c232341494323a, arm64 macOS.
* `./check.sh build` from scratch with a cold cache and without
  LANE_ROOT, KPORT or RUST_TREE produced two native archives, ABI
  bindings and the joined Wasm module. Lean approved 236 sites in production Wasm with
  154 residual. Native URL had 153 approved and 67 residual. Native
  frames had 114 approved and 117 residual. These graphs overlap.
* `./check.sh` regenerated 347 URL and 176 frame vectors from Rust.
  All 25 URL and 23 frame tests passed in optimized native, native
  ASan/UBSan and Pilot, plus Node Wasm. All 38 mutations failed tests.
  The URL checks include 172 short output refusals followed by retry.
* The stock and scratch overlay suites passed 78 contract-types, two
  contract-analyze and 205 contract-lower tests, 285 total. Three
  full-width lower tests are ignored by the pinned suite. No test
  bodies or assertions were changed. The adapter preserves the Rust
  enclosing scope and shape stores and marshals all three lead files.
* The inventory exactly matches the brief. The frozen schema SHA-256
  remains 8e94807c58c8192811cf95c046b166eae329db2149f2319bad72dc5d7ff6051a.
  The vendored syntax and plan schemas match the checkout byte for byte.
* The offline repository gate passed all seven budget categories,
  22 of 22 caps tests, issue formatting and LLP validation with 1,049
  references and zero errors or unchecked references. The offline
  npm log contains no network fetches.

## Performance

`./check.sh bench` compares the adapter against optimized shipping Rust
and a second Rust control with 21 paired rounds per workload. Raw
samples are in oracle/bench-integrated.txt. research.md records the
timing rules, repeat runs, host costs and limits.

| Workload | Median time change and 95% interval | Requested bytes, Rust to K adapter |
|---|---:|---:|
| mixed-url-admission | +305.77% [+299.52, +350.65] | 55 to 411 per eight |
| frame-find-64 | +64.08% [+58.55, +76.36] | 0 to 0 warm, 4,412 to 3,660 setup |
| checker-actions-32 | +21.41% [+20.85, +21.76] | 166,300 to 203,124 per check |

These are allocator requests, excluding stack and peak RSS. The checker
workload uses 32 slots and 16 actions, exercising frame operations.
Timing of dependent URL consumers and full K assembly remains open.
Keep Rust on all workloads.

## Remaining work and blockers

The 13 assigned group outputs are missing from the coordinator merge.
BLOCKERS.md lists the missing APIs, file and line totals by group and
compiler reproducers. The groups are algebra, records, events, routes,
collections, data, checks, calls, patterns, components, facts, holes
and driver. Full assembly also needs syntax tree, expansion and
hygiene operations and the remaining plan value APIs. The coordinator
can join independently owned groups in PLAN.md order, replace the
local field projection with the records index and rerun the combined
gate. The brief excludes other agents and reviewers, so Astra 6.3,
Fable and Neon seats remain open. Rung 4 belongs to the coordinator.

## Failures and exceptions

These earlier diagnostics were resolved for the lead group. The small
compiler reproductions remain in BLOCKERS.md.

* `12/24 passed` on a URL replay exposed literal escape bytes in two
  diagnostics. Corrected the K literals and retained the Rust answers.
* `[LSR0203] ... argument 1 is neither a scalar nor a slice` led to
  scalar and slice calls with local record projections.
* `Lean cutpoint check failed. Function not proved.` on a field bound
  passed with a named local. `K_ALLOC_IMPORT` reported `the imported
  interface lacks a checked no_alloc bound`. There is no transitive
  allocation certificate for the imported text provider.
* `0/1 passed` and `binary operand type mismatch` on an unresolved
  sibling call required explicit named imports. `invalid assignment
  target` on multiplication assignment required ordinary assignment.
* `ar rcsD failed (exit status: 1)` required LLVM ar. Rust setup
  diagnostics included `E0514` and `Not an int attribute`. Compiling
  from the pinned Rust tree and using the release profile with thin
  LTO resolved the toolchain mismatch.
* ``error[E0446]: crate-private type `pinned::Frame` in public interface``
  required matching the observer's visibility to Frame.
  ``error[E0463]: can't find crate for `contract_types` `` required the
  binding library directory on the transitive dependency path.
* `AssertionError: if need>as_u64(dst.len): return ct_url_result(tag: 7, n: 0)`
  caught an ambiguous mutation anchor. Split it into independent
  roster and diagnostic size mutations.
* The first repository check triggered npm's automatic update notifier.
  Its log shows `http fetch GET 200 https://registry.npmjs.org/npm`.
  This was outside the brief's network restriction. No install ran.
  Subsequent repository checks force offline mode and disable the notifier.
