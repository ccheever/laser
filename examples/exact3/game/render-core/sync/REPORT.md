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

## Checks

* The native64 and wasm32 Lean builds passed. The portable unit has
  32 approved and 14 residual sites per target. The arena operations
  have 172 approved and 112 residual. The full production join has
  2,245 approved and 765 residual.
* All 14 portable and 10 arena tests passed on optimized native,
  sanitizer native, Pilot and Wasm. The two oracles supplied 964
  and 146 observations. The generated native probe rejected 25
  independent bypasses.
* All 34 directed faults were refused. The 13 file sweeps refused
  509 mutations with eight documented equivalents and no timeouts.
* The unmodified default Cargo suites passed 500 tests in render-core
  and 236 in exact-game-2d. Cargo ignored eight and two respectively.
  All 52 observed ABI bypasses failed a previously passing test.
  The direct probe alone covers the diagnostic remaining method.
* The shared contracts passed nine tests on each target and checked
  239 recorded edits. No shared sources or results were edited.
* The repository check passed all seven budget categories, 22 budget
  tests, issue validation and 2,475 references with zero unchecked.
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
  live typed page loans. K owns the ordered known keys and marked scans.
* The persistent owner ABI is native only. Combining the Wasm target
  and owner build fails with `--target requires check, verify, build or
  native test on a source file`. The underlying operations run on Wasm.
* The lead's manifest failed with
  `AssertionError: game/render-core/src/faults.rs` on 237 versus 238
  lines in the values group. This group validated its own twelve
  paths and used the complete ordered production join. The root audit
  also needs the owner assembly and one portable survivor added by
  the lead. See NOTES.md. The group result does not certify that audit.

Earlier experiments hit a runaway deleted-push mutation, two native
sweep timeouts, a rejected slice receiver and a Rust clock binding
mismatch. The bounded reruns and corrections are in research.md.
The next integration step is a live provider for the typed loans and
observer calls. Minimal compiler reproducers are in the lane BLOCKERS.md.
