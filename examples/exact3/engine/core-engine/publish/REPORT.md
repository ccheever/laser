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
* In publish.rs (620 lines), CePublishView retains the shared
  CeCoveredSlots and the live keys. K replaces the set, returns both
  ordered differences and handles lookup, removal and reset. Rust
  lends temporary buffers and converts typed SlotIds. The session,
  staging inputs including menus and stacking, typed numbering and
  installation, native scene production, entry conversion, application
  callback and command payloads still require Rust. No row was raised.
* The row-pair provider now matches the scene checkout. The harness
  tests the reported scan work as well as pair order. The base text
  dependency matches snapshots 005, 006 and 007 byte for byte.

## Evidence

[The run record](evidence.json) identifies both pins, the compiler
source, host and commands. The same K join verified on native64 and
wasm32 with 816 approved sites and 592 residual checks each. The
136-input publication graph and 258-input full engine graph both
passed laser check with zero diagnostics. The merge of 31a620780c
left the engine providers from 9103dc16d5 unchanged.

* The 238 cases passed on native -O3, ASan/UBSan, Pilot and Wasm.
  The batch rejected 57 directed mutations. The publish.lsrk sweep
  rejected 38 of 40 on its first pass. Both survivors failed on
  targeted replay after adding packet and loan checks. See the
  [mutation history](oracle/mutation/README.md).
* The [span comparison](spans.json) matched Rust on a million
  inputs per operation. The copy refused 690441. All typed
  revisions were retained and readable. The two-part fold refused
  683093. [Geometry and headers](edges.json) matched on two million
  cases each, including 319577 successful key removals and 17700
  resets. The [four arithmetic modes](overflow.json) matched on
  600 cases each, including partial state after overflow.
* The default engine binaries passed 255 tests. These comprise 95
  library cases including six additional guards, three regular
  row-pair cases, 142 other integration cases, 14 Lean comparisons
  and the explicitly enabled row-pair benchmark. Five other tests
  remained ignored. The doc target had zero cases. The real dependent
  exact-core-products passed 21 tests.
* The [native and typography run](native.json) separately passed
  13 cases including the additional refusal membership check. Two
  unchanged kept tests called view_header_update. The
  [joint projection build](projection.json) passed 17. The stock
  and adapted capture each passed seven cases with matching header
  and geometry observations. The [command probe](commands.json)
  matched five histories and eight deferred error outcomes.
* The integration controls cover 98 sites and 79 operations.
  Each of 79 selected early returns failed its Rust test. The
  three audited call-site substitutions had matching Rust answers
  and were rejected by the source gate. The [three linked K
  mutations](integrated-mutants.json) and [three successful return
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
The header lookup still copies the occupied prefix into temporary
storage. The compiler reports LSR0107 for a mutable slice of a
persistent u64 arena. The generated owner ABI bounds individual
grants at i32::MAX. The [notes for the lead](NOTES.md) list the
provider operations.
[Blockers](BLOCKERS.md) records the reproductions and diagnostics.

## Performance

The [receipt benchmark](baseline.txt) took a median 1.0948 times
optimized Rust with a paired 95% bootstrap interval of 0.2997 to
1.2128. Receipt state used 48 bytes versus 40. The [publication
bridge](publication.txt) took 0.6097 times Rust, interval 0.6038
to 1.0512, for one whole and four deltas on a 128-child tree.
The [meter](memory.txt) counted 148 requests and 162100 cumulative
bytes in the bridge, including eight requests for 16384 bytes in K.
Rust used 290 requests and 177024 bytes. Peak memory was unmeasured.

The [persistent header comparison](header-cost.json) on 2048 slots
took 0.5582 times Rust on sorted keys, 0.5669 on reverse and 1.7687
on mixed keys. Replacement used 110560 cumulative bytes versus
78632 in Rust. Mixed keys regressed at every size. The receipt
and publication cycle intervals crossed parity. Keep Rust in place.
[Research](research.md) records the controls and integration limits.

## Reproduction checks

An archive of the committed engine directory passed all 238 K cases
with RUST_TREE, EXACT3_BASE, LANE_ROOT and CE_ENGINE_ROOT unset.
A scan of 775 tracked coverage tables found each assigned path once.
The shared-header pass changed only publish.lsrk among the K
implementations. The [mutation record](oracle/mutation/README.md)
distinguishes the first sweep from the two targeted replays.
The extra tests landed during the integration run. The follow-up
unit run verified the strengthened suite on both targets and matched
the full run's production digest, Lean totals and case count.

The repository wrapper `npm run check` timed out. Its final output
was “Gate exceeded its 60-second budget. 4 check(s) failed in 60.08s.”
Running the same four commands independently passed seven budget
categories, 22 cap tests, issue format and the reference check
(337 LLP documents, 2475 references, zero errors or unchecked links).
The combined time limit remains unmet.
