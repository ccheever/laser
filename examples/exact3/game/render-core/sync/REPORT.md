# Sync group handoff

The joined adapter reaches rung 3. All four source files are partial.
The Rust facade, callback and loan boundaries below prevent a complete
source claim. Shipping Rust remains the reference.

| Highest rung | Source files | Test files | PLAN lines |
|---|---:|---:|---:|
| 0, 1, 2 or 4 | 0 | 0 | 0 |
| 3 | 4 partial | 8 replayed | 3,877 |

The source ledger has 2,067 lines and the tests 1,810. PLAN counts
one terminal row per file. The brief counts 3,865 physical lines.
All 39 assigned Rust cases ran through K. The test ledger excludes
unchanged tests assigned to other groups.

## Shared interfaces

No source row advanced to complete. K now owns the registration
selectors, listener latch, look routes, mover history, placement
decisions, restart order and observer requests. The adapter uses
the published slot, registration, callback, uniform, deadline,
payload, epoch, seat and pass contracts. The group imports the
records directly. The separate native builds stage those declarations
from their published sources. The precise outstanding requests are
under For the lead in NOTES.md.

## Checks

The lane environment and the installed compiler both identified
3214567e. The machine compiler notes already listed dc92ac9b. These
figures apply to the tested lane pin.

* The native64 and wasm32 Lean builds passed. The portable unit has
  32 approved and 14 residual sites per target. The arena operations
  have 172 approved and 112 residual. The full production join has
  2,311 approved and 776 residual. The four separate state test
  assemblies have 187 approved and 50 residual sites in total on
  each target. The counts include their test bodies and imports.
* All 14 portable, 10 arena and 11 state tests passed on optimized native,
  sanitizer native, Pilot and Wasm. The two oracles supplied 964
  and 146 observations. The generated native probe rejected 25
  independent bypasses. Each additional state owner ran a million
  generated iterations against a Rust model. See evidence.json for
  counts by operation.
* All 34 directed faults were refused. The 17 file sweeps refused
  669 mutations with eight documented equivalents and no timeouts.
* The unmodified default Cargo suites passed 500 tests in render-core
  and 236 in exact-game-2d. Cargo ignored eight and two respectively.
  All 86 skipped calls and 62 substituted answers
  failed previously passing tests. Substitution covers the observed
  native methods and selected shared and portable entries.
  The direct probe alone covers the diagnostic remaining method.
* The shared contracts passed nine tests on each target and checked
  239 recorded edits. No shared sources or results were edited.
* The repository check passed all seven budget categories, 22 budget
  tests, issue validation and 2,549 references with zero unchecked.
* The 21 paired page samples had matching outputs. Median K time
  was 31.56% higher than immediate consumption in Rust and 0.27%
  lower than Rust using the same packed buffer. The latter comparison
  is inconclusive. Both packed paths add 1,024 stack bytes with no
  heap allocation in the loop. No whole-renderer parity claim.

## What remains blocked

* renderer.rs needs open producer objects, key closures and live GPU
  capabilities. A K record storing a function is rejected with
  `expected one typed field per line`.
* renderer/pose_map.rs has K-owned logical planes, counted subscriptions,
  owner claims, sorted queues and notification decisions. Rust still
  drives the Store change iterator, observer and seam edits, reconstructs
  typed keys and posts charges. The live typed loan and callback
  interfaces are missing.
* renderer/sync.rs still needs Sim and view callbacks, seat payloads,
  unwind guards and cross-owner cleanup. K owns reservations, visibility,
  generation checks, rollback decisions and clock transitions.
* renderer/world.rs still needs live component pages, camera loans,
  typed look traversal and producer calls. Retaining a slice in a
  loan record fails with `LSR1001`. The core adapter does not issue
  live typed page loans. K owns the ordered known keys,
  break sorting, restart order and marked scans.
* The persistent owner ABI is native only. Combining the Wasm target
  and owner build fails with `--target requires check, verify, build or
  native test on a source file`. The underlying operations run on Wasm.
* The lead's manifest failed with
  `AssertionError: game/render-core/src/faults.rs` on 237 versus 238
  lines in the values group. This group validated its own twelve
  paths and used the complete ordered production join. The root audit
  also needs the owner assembly and one portable survivor added by
  the lead. See NOTES.md. The group result does not certify that audit.

The first restart conversion failed steady_alloc with
`break sorts allocated 16 times`. Reusing the output buffer fixed
that path and exposed a second failure in the injected fault case,
`called Result::unwrap_err() on an Ok value: 0`. Restoring the
debug scratch-discard rule for nontrivial sorts fixed that path.
All 16 steady_alloc tests passed together. At 1,000 and 8,000 entities
the normal path allocated zero times and the seeded path allocated
16 times. The Rust allocator cannot see K arena growth.

The generated owner ABI rejects slices beyond i32::MAX and its
arena offsets are u32. Aggregate copied key bytes can therefore
exhaust K storage even when the Rust batch fits. The current overlay
also warns about unused Runs helpers and LookRow.order.

Earlier experiments hit a runaway deleted-push mutation, two native
sweep timeouts, a rejected slice receiver and a Rust clock binding
mismatch. The bounded reruns and corrections are in research.md.
The next integration step is a live provider for the typed loans and
observer calls. Minimal compiler reproducers are in the lane BLOCKERS.md.
