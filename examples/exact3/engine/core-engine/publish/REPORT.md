# Publication audit on 3214567e

Keep shipping Rust. The regression check passed. The full engine
suite still cannot compile its unmodified contract test. See the
[finding-by-finding response](AUDIT-RESPONSE.md) and
[coverage table](coverage.csv). The six Rust paths occur once
each across the port and their line counts match the pinned files.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 6 | 2899 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |

Four test files covering 1576 lines are replayed. Both production
files covering 1323 lines are partial. No further reviewer was
convened under the lane restrictions.

## What changed

* In publisher.rs (703 lines), K now preserves malformed typed
  revisions and delays their failure until reading or folding.
  The owner retains data, tracks order and receipt state, detaches
  batches and computes the merge. Rust constructs and unpacks
  Revision, compares typed Sides and reads and applies Snapshot.
* In publish.rs (620 lines), K sorts mixed covered-header sets with
  base_sort64, scans monotone keys directly and returns the work operands on overflow
  so the caller charges them with the correct Rust arithmetic and
  mutation order. The covered-header and pair decisions, candidate
  state, refusal history and command accounting use K. The adapter
  still computes staging inputs including menu and stacking facts.
  Rust retains the session, typed numbering and installation, native
  scene production, entry conversion, covered header set, application
  callback and typed command payloads.
* The row-pair provider now matches the scene checkout. The harness
  tests the reported scan work as well as pair order. The base text
  dependency matches snapshots 005, 006 and 007 byte for byte.

## Evidence

[The run record](evidence.json) identifies both pins, the compiler
source, host and commands. The same K join verified on native64 and
wasm32 with 787 approved sites and 558 residual checks each. The
134-input publication graph and 254-input full engine graph both
passed laser check with zero diagnostics on integration aa4e82d684.

* The 236 cases passed on native -O3, ASan/UBSan, Pilot and Wasm.
  The batch rejected 57 directed mutations. Four queue edits and
  four controller edits failed on targeted replay. The two
  remaining substitutions preserve results and state as documented in [the equivalence list](mutation-survivors.tsv). See the
  [mutation history](oracle/mutation/README.md).
* The [span comparison](spans.json) matched Rust on a million
  inputs per operation. The copy refused 690441. All typed
  revisions were retained and readable. The two-part fold refused
  683093. [Geometry and headers](edges.json) matched on two million
  cases each. The [four arithmetic modes](overflow.json) matched on
  600 cases each, including partial state after overflow.
* The default engine binaries passed 254 tests. These comprise 94
  library cases including five additional guards, three regular
  row-pair cases, 142 other integration cases, 14 Lean comparisons
  and the explicitly enabled row-pair benchmark. Five other tests
  remained ignored. The doc target had zero cases. The real dependent
  exact-core-products passed 21 tests.
* The [native and typography run](native.json) separately passed
  13 cases including the additional refusal membership check. The
  [joint projection build](projection.json) passed 17. The stock
  and adapted capture each passed seven cases with matching header
  and geometry observations. The [command probe](commands.json)
  matched five histories and eight deferred error outcomes.
* The integration controls cover 94 sites and 75 operations.
  Each of 75 selected early returns failed its Rust test. The
  three audited call-site substitutions had matching Rust answers
  and were rejected by the source gate. The [three linked K
  mutations](integrated-mutants.json) and [two successful return
  substitutions](answers.json) failed their intended Rust assertions.

## Open integration work

Stock contract, adapted contract and the aggregate engine build
each exited 101 on the same fixture. Any new failure fails the
regression check. The contract remains a rung 3 blocker.

    error[E0063]: missing field `clipboard` in initializer of `Links`
     --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1

The scene removal probe returns 26. The stored collector probe
reports “expected one typed field per line” at line 2. The next
integration step needs live typed scene and projection access,
bounded descriptor reuse, an application callback with the required
lifetime and chunked transport for aggregates exceeding u32.
[Notes for the lead](NOTES.md) lists the provider operations.
[Blockers](BLOCKERS.md) records the reproductions and diagnostics.

## Performance

The [receipt benchmark](baseline.txt) took a median 1.0787 times
optimized Rust with a paired 95% bootstrap interval of 1.0702 to
1.0884. Receipt state used 48 bytes versus 40. The [publication
bridge](publication.txt) took 0.6083 times optimized Rust, interval
0.6070 to 0.6121, for one whole and four deltas on a 128-child tree.
The [meter](memory.txt) counted 148 requests and 162100 cumulative
bytes in the bridge, including eight requests for 16384 bytes in K.
Rust used 290 requests and 177024 bytes. Peak memory was unmeasured.

The [header comparison](header-cost.json) on 2048 slots took 0.7110
times Rust on sorted keys, 0.7141 on reverse and 1.8643 on mixed.
The [earlier insertion path](header-insertion.json) took 2.1416,
43.2695 and 11.8224 respectively. The new path still consumed 140136
cumulative bytes versus 78632 for Rust on this fixture.

Receipts regressed. The 95% intervals on reverse and mixed headers
crossed parity, with wide intervals on their Rust controls too.
The bridge still performs Rust work and the measurement excludes
full engine installation. No engine-wide parity or adoption claim.
[Research](research.md) records the paired controls and earlier runs.

## Reproduction checks

An archive of the committed engine directory passed all 236 K cases
with RUST_TREE, EXACT3_BASE, LANE_ROOT and CE_ENGINE_ROOT unset.
A scan of 762 tracked coverage tables found each assigned path once.
The last publisher mutation sample spanned a provider merge. The
[mutation record](oracle/mutation/README.md) separates those inputs
from the single-join samples and the ten targeted replays.

The repository wrapper `npm run check` timed out. Its final output
was “Gate exceeded its 60-second budget. 5 check(s) failed in 60.19s.”
Running the same four commands independently passed seven budget
categories, 22 cap tests, issue format and the reference check
(337 LLP documents, 2371 references, zero errors or unchecked links).
The combined time limit remains unmet.
