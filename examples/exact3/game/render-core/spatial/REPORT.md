# Spatial lane handoff

Branch `lane/game-render-core-g-spatial` at Exact3 fa6a2bcc and
K 3214567e, with rustc 1.100.1 on arm64 macOS. Retain shipping Rust.
The group directory is `examples/exact3/game/render-core/spatial/`.
See its coverage.csv, evidence.json, README.md, NOTES.md and research.md.

## Coverage

All ten assigned paths reached rung 3. Rungs 0, 1, 2 and 4 have
zero paths at handoff. Two source files are complete, two are
partial, six test files are replayed and none are untouched.

| Status | Paths | Physical lines | Inventory lines |
|---|---:|---:|---:|
| Complete | 2 | 384 | 386 |
| Partial | 2 | 688 | 690 |
| Replayed | 6 | 1,015 | 1,021 |
| Total | 10 | 2,087 | 2,097 |

PLAN and the lead validator count one final empty row per path.
The 785 lines of production K exclude tests, bindings and adapters.
No row changed status or rung. Spatial now uses the live registration
header to issue bound handles, selects the plan range and writes the
binding in K. K owns typed chunk headers, band compaction, visibility,
mesh updates, the stamped arrival table and ordered selection of
live subscribers across pages. The Rust adapter lends
the storage. See NOTES.md for the specific missing operations.

## Checks through integration 6af607bf61

* The baseline rerun reproduced the previous evidence byte for byte.
  The lead's shared contract check passed nine tests per target and
  checked the inventory of 239 recorded edits.
* Native64 and Wasm each verified 114 standalone functions.
  Lean approved 524 of 586 sites,
  leaving 62 checked at runtime per target. The full join verified
  404 functions and approved 2,428 of 3,233 sites, leaving
  805 per target.
* The original 2,508 vectors reproduced exactly. Each of the three
  native configurations and Wasm passed 40 replay tests, 38 typed
  table and routing tests, 48 plane tests and four boundary tests.
  These suites reuse vectors. All 38 directed faults were refused.
* Each of 12 comparisons ran on a million generated inputs per
  build, with overflow checks on and debug assertions off and vice
  versa. The paths share input tuples. They include the original
  Store, observer, binding and plan methods with callback recorders.
  Stored floats compare by bits. Computed NaNs compare by class.
  Signed zeros, subnormals, infinities and NaNs exercise each of the
  50 generated float fields. All runs here were on arm64 macOS.
* The check verified 12 pinned samples. Of 448 changes,
  423 failed the first checks and 15 more failed the additional
  regressions. The remaining 10 are equivalent and documented in
  mutation-survivors.tsv. No timeout counted as a refusal.
* Stock and joined adapters each passed 736 tests in 38 result
  groups. Render-core passed 500 with eight ignored and exact-game-2d
  passed 236 with two ignored. All 746 outcomes matched by test name
  and multiplicity after stripping doctest line numbers. The spatial
  subset has 21 cases including six GPU cases. The lead checks that
  the original test files are byte-identical.
* Every one of the 34 adapter entries and 7 direct helper probes
  caught both a skipped call and a substituted result after a
  successful call. The stock executions provide the comparison on the
  same witnesses. The producer probe checks replacement after trailing
  removals, foreign handles, retry, duplicate ids and a 65-item batch.
* The repository wrapper reported ETIMEDOUT and exceeded 60 seconds.
  All four checks passed separately. Seven budgets, 22 of 22 caps tests,
  issue format and ref-check passed. The last checked 337 LLP documents
  and 2,549 references with zero errors or unchecked entries.

## Limits and disposition

1. spatial.rs (542 physical lines) needs a retained observer shared
   by records, registrar and frame. The registration header supplies
   identity. The registrar still lacks the Initial.spatial loan and
   the frame still owns mutable batch spans and Pass::count_batches.
   See repro/observer.lsrk for LSR0101 and LSR0107.
2. spatial/store.rs (146 physical lines) needs a live store callback
   with canonical owner and scope, pose subscription delivery and
   reacquisition of an order bucket after rekey. Payload leases
   cannot perform these operations. See repro/subscription.lsrk
   for LSR0105.
3. The aggregate manifest failed on game/render-core/src/faults.rs
   at join.py:42. Inventory has 238 and values has 237. The local
   driver checks all ten assignments and inventory counts, then
   builds the unmodified lead join and overlay in GROUPS.tsv order.
   The lead also needs to refresh required.tsv and the survivor list.
4. Keep shipping Rust. The final ./check.sh bench measured +112.3% for
   placement versus shipping Rust and +83.7% versus flat Rust.
   Seek cost +886.9% and refit +73.1%. The arrival samples with
   1, 65 and 512 updates cost +7.8%, +15.2% and +35.6% versus
   original Rust and +2.9%, +5.1% and +43.3% versus optimized
   Rust with the equivalent layout. Control noise was high. The dense
   directory held 24,720 bytes versus 24,912. The mesh table adds
   four bytes per bound. See research.md for the arrival comparisons,
   paired intervals, controls and memory limits. No full frame or GPU
   timings or adoption claim. The brief excludes reviewers and remote
   commands. Astra 6.3, Fable and Neon remain open.

## Failed attempts and corrections

* A stricter diagnostic failed at step 334 with private plane bits
  0x7ff82468a0000000 in Rust and 0x7ff8000000000000 in K. Arithmetic
  NaN payloads differ. The lane's R4 rule compares them by class.
* After the registrar began consuming the published header, the
  original cases no longer covered rc_spatial_bound. The first
  witness run stopped with AssertionError on that name. Moving the
  check to the public Records producer probe covered it. The final
  check ran all stages together.
* The first generated clip failure occurred at step 5,700 with
  seed 4196069831. Rust rejected the box and K kept it. The maximum
  now selects the finite operand when the first magnitude is NaN.
* The original suite alone missed rc_band_key, rc_box_union,
  rc_spatial_entry and rc_spatial_keep result changes. Focused
  comparisons of the corresponding method outputs caught them.
* The former equal-capacity assertion failed after the typed directory
  saved 192 bytes. The benchmark now checks the difference from
  measured element sizes and capacities.
* A steering interruption stopped one run. Editing the benchmark
  command during another run yielded "py: command not found" at
  check.sh:26. The resumed integration exposed E0308 because the
  witness mode shadowed the u32 argument. Renaming it page_kind,
  repeating the affected sample and running the entire check again
  resolved these failures. See BLOCKERS.md for the typed loan issues.

* Stock suite registration failed with `Bun 1.4.2 is older than the pinned Bun 1.4.5`.
  Used the existing pinned binary and reran successfully.
* The first overlapping workspace build reported E0460
  `found possibly newer version of crate exact_game_core` and E0463
  `can't find crate`. The isolated adapter target and matching
  rustdoc search path passed. The overlay warns about unused helpers
  and the manifest dependency exact-gpu-manifest.
* An early observer run ended at exit 137 with only its log directory
  printed. The complete rerun passed. Constructor field order gave
  LSR0109 `expected constructor field index`. Using declaration order
  fixed it. The short mutable slice gave LSR0105 and LSR1003. A separate
  one-word array supplies the rejected input. See BLOCKERS.md.
* The public producer probe first failed to compile with
  `environment variable CARGO_PKG_NAME not defined at compile time`.
  Supplying the standalone crate name fixed the macro. Its first
  stock run reported `foreign bound accepted: ()` because the test
  reused identity 1 for both renderers. The corrected test uses 1
  and 2 and requires stock and adapted results to match.
* Comparing literal test labels first failed on the four changed
  doctest line numbers. Some source modules contain multiple doctests
  with the same name. Counting each occurrence after removing only the
  line number resolved the label difference. No test was edited.
