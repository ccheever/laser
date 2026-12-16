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
The 586 lines of production K exclude tests, bindings and adapters.
The new operations cover the changed and settle queues, observer
transitions, binary search, clipped spans, band refit actions, rekey
and bucket reacquisition, revision and work accounting, id checks,
batch membership, keep and camera decisions. The port keeps the
lead's pose math, endpoints and shared records. No new vendor copy
or private dependency is required.

## Results

* Both targets verified 105 group functions. Lean approved 491 of
  536 sites with 45 residuals per target. The production join verified
  394 functions and approved 2,330 of 3,107 sites, leaving 777 per
  target. Residual checks remain enabled.
* Ran the group and integration stages of check.sh separately.
  RC_JOIN_CHECK=1 ./check.sh and ./check.sh smoke passed. The pin
  reproduced 2,508 vectors. Optimized native, ASan/UBSan and Pilot
  passed 40 replay tests each. Wasm passed 40. Four additional tests
  passed on every arm. All 38 directed changes were refused.
* Ran kmutate on all eight units. Of 318 changes, 305 were caught by
  the replay and six by additional tests. Seven equivalent changes
  at six distinct line and replacement combinations are documented.
  Zero timeouts. The fresh check matched all eight cached sweep hashes
  and retested the actionable survivors.
* Stock Rust and the full joined adapter each passed 736 tests in
  38 result groups. Render-core passed 500 with eight ignored.
  Exact-game-2d passed 236 with two ignored. All 746 outcomes matched
  by name and multiplicity after removing source line numbers from
  doctest labels. The adapters moved four doctest locations. Ignored
  tests remain ignored. The 21 spatial cases include six Metal tests
  on Apple M5 Ultra with six adapter messages and zero skip messages.
  The frame fixture runs under the work test. The lead overlay
  confirmed the original test files byte for byte.
* The integration driver refused all 31 native entry bypasses, 30
  through original cases and rc_arrived via the direct probe. The
  public producer probe reproduced the earlier adapter failure at
  spatial/store.rs:67, `index out of bounds: the len is 2 but the index is 2`.
  Limiting the id scan to the store length fixed it. The final adapter
  matched stock on both keys, both rejection reasons and retry.
* Both ./check.sh bench and the RC_SPATIAL_TRIAL=1 repeat passed the
  digest and exact span checks. The standard repeat cost 116.1% more
  than shipping Rust for placement, 92.2% more than checked flat Rust,
  180.1% more for narrow seek and 142.0% more for refit and filtering.
  Both observer paths retained 24,912 bytes. The extra column cost
  2,144 bytes and missed the timing rule. See research.md and the raw
  CSVs for paired intervals, noise controls and experiment limits.
  These measurements exclude the complete frame and GPU.
* The repository wrapper reported `ETIMEDOUT` and
  `Gate exceeded its 60-second budget.` Per COMPILER.md the four
  individual commands then passed. Budgets checked seven categories,
  caps tests passed 22/22, issue format passed and ref-check checked
  337 LLP documents and 2,475 references, zero errors or unchecked.

## Blockers and disposition

1. In spatial.rs Rust still allocates and destroys the observer vectors,
   retains live owner maps and installs renderer callbacks. Tests and
   records access those fields directly. A native owner cannot cross
   the ordinary joined ABI. The reproducer in BLOCKERS.md fails with
   LSR0101 and LSR0107. The lead needs to publish a retained store
   usable by both targets.
2. In spatial/store.rs the canonical owner, scope, pose subscription
   list, bound writes and live order bucket access depend on that
   store and its providers. Per LEAD-NOTES these stay in Rust until
   the providers publish them. NOTES.md specifies the loan required.
3. The shared manifest stopped with
   `AssertionError: game/render-core/src/faults.rs` at join.py:42.
   Inventory has 238 lines and the values group has 237. This is
   outside the lane. The driver validates the ten spatial assignments
   and inventory counts, then runs the unmodified lead production join
   in GROUPS.tsv order and the lead overlay. Reconcile the other
   ledgers and aggregate survivor list before the whole-crate audit.
4. Performance does not qualify for adoption. No independent review
   ran because the brief excludes reviewers and remote commands.
   Astra 6.3, Fable and Neon remain open. The fixed extent RFC stays
   a draft. The coordinator owns full-frame comparison and rung 4.

## Failed attempts and corrections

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
