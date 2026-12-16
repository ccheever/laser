# Render core assets lane

All six assigned rows reached rung 3 in the combined renderer.
Only registrar_samplers.rs is complete. Geometry and layers remain
partial at the host boundaries below. Keep shipping Rust.

| Highest rung | Files | Brief lines | Shared inventory lines |
|---|---:|---:|---:|
| 0 | 0 | 0 | 0 |
| 1 | 0 | 0 | 0 |
| 2 | 0 | 0 | 0 |
| 3 | 6 | 1,933 | 1,939 |
| 4 | 0 | 0 | 0 |

The brief counts newlines. The shared inventory includes a terminal
empty row per file. Source covers 898 brief lines, tests 1,035.
The ledger lists one complete source, two partial sources and three
replayed test files. No other group or crate coverage is claimed.

## Geometry after Update 7

K owns the flat seat table, draw ranges, geometry directory, id pool,
delta loop, counters and compaction. The adapter no longer holds a
nested map and vectors of view sets. A million generated world
operations matched the original Rust methods, repeated with debug
counters enabled. The first optimized comparison had zero Rust
counters at step 0. Enabling the debug arm corrected the comparison.
The initial tight-capacity version gave `Lean cutpoint check failed`.
Splitting its preflight restored the checked build. A mutated delta
loop stalled. That sample was discarded and the progress guard
and retry probes were checked by a fresh 40/40 sweep.

## Published geometry contracts

The extended join uses the lead's registered headers, geometry,
geometry id and reach table. K checks the renderer and owner, expands
the committed catalog, searches four inline entries and uses the AVL
for additional keys. Invalidation clears both. One million generated
cache and catalog comparisons passed, including 7,859 index rewrites in the final run.
The inline cache took 162.2% more time than stock for four keys and
53.6% more for 4,096. The matching Rust hybrid also won both trials.
See reach-current.csv and research.md for paired intervals and bytes.
A live seat generation, typed slot backing and a scope sink are missing.

## Published layer contracts

The scratch join calls rc_registration_find on the live headers and
uses the committed slot count. K selects the unique matching array.
It calls rc_layer_install for mip dispatch and rc_writer_append for
atomic reservations. One million generated catalogs and lookups
matched the expected slot and array, including absent names. The
renderer still owns the callback, device resources and command sink.
No source row moved to complete in either shared-contract pass.

## What ran

Use examples/exact3/game/render-core/assets in the Laser checkout.
Source the lane environment. Run ./check.sh for the proof and
./check.sh bench for the paired measurements. See evidence.json for
pins, command exits, counts and the test names. Keep the scratch logs
separate from the committed receipts.

* Native64 and wasm32 each verified 158 of 400 group sites in Lean.
  The other 242 retain runtime checks. In the production join each
  target had 2,437 approvals and 969 residuals out of 3,406 sites.
* All 1,429 vectors ran through 32 tests. Nine more exercise
  the shared contracts and cache, catalog and dispatch. All 41 passed on
  native O3, ASan with UBSan, Pilot and Wasm.
* The generated corpus checked one million cases each of index
  range lookup, packing and index planning, including 454,637 empty or
  refused cases. The harness also checked one million world operations,
  one million layer transfers and one million name comparisons.
  All 53 directed faults failed as intended. Of 395
  sampled edits across ten K files, 387 were refused and eight have
  equivalence arguments in mutation-survivors.tsv.
* Stock and combined runs each passed 500 render-core and 236 game-2d
  tests with zero failures. Eight and two tests respectively were
  ignored. All 24 assigned cases ran unchanged, including 13 asset
  geometry, four mesh transfer and seven mip cases. The paired work
  check passed both descending-insert tests in each implementation.
* The suite trace reports 140 device opens with no device skips.
  Bypassing each of the 34 exported asset calls independently
  caused a failure. The suite witnessed 31, the sorted-vector
  control one and the Pool program two. These probes force an
  error return. A separate challenge changed successful results
  one at a time and found a failing witness for all 34. Returning
  each unmodified Rust test outcome instead masked that failure
  and was rejected. A separate typed probe substituted the stock Rust
  result at each of the 34 calls and caught all 34 substitutions.
  See scratch/published-full.log and scratch/target/asset-join.yppwluys
  for the combined run.

## What still needs an owner

* Geometry uses K for packing, bounds, arrivals, cache mutation,
  recorded draws, per-view deltas and set transitions. Rust still
  lends backing and owns seat traversal, the session and live scope
  sets. The storage index alone cannot lend these. A retained slice
  in a K record fails LSR1001. Supply typed storage and scope loans.
* K selects hooks, queue order, copy regions, upload work, progress
  and retirement. Rust dispatches the producer and publishes typed GPU commands. A public function
  parameter fails LSR0105. The registration table does not lend
  pixels. Supply callback and device owners before closing layers.
  Mirror and writer loans also require u32-sized prefixes.
* The default lead manifests omit shared reach, passes and
  writer operations. The assets join stages all three alongside the
  consumers. The isolated group also checks the fallback path.
  NOTES.md requests the imports for the lead build. The AVL limits
  work on long descending runs. K checks live lengths against the
  full initialized arrays because mutable prefixes gave LSR0107.
* Keep shipping Rust. Over 21 rotating triples K packing used
  45.7% less time than stock but 1,817.9% more than specialized
  Rust. Integrated mip upload took 120.1% longer than stock,
  with a paired 95% bootstrap interval of +102.2% to +134.0%.
  Both upload arms reused four 36-byte queue slots and 168 retained
  producer bytes with a 16-byte payload. The K path adds temporary
  registration and match buffers. Peak RSS and allocator overhead
  were not measured. Profile the complete renderer separately and
  repeat the paired comparisons. Raw samples are in packing-current.csv,
  reach-current.csv and upload-current.csv.

See BLOCKERS.md for reproductions and research.md for the trials,
two draft RFCs and limits of the comparisons. The lane prohibits
reviewers. Astra 6.3, Fable and Neon seats remain open. No promotion
to rung 4 or change to the shipping renderer.

## Failures and remedies

These are diagnostic excerpts from lane scratch logs. Negative
controls are counted separately above.

* geom-pub.log reported E0283, `type annotations needed` on the slot
  count. Use u32::try_from before unzipping. geom-pub-unit.log
  reported `cle/group.py: No such file or directory` after the bench
  arm of the running script changed. Rerun from a fixed scratch copy
  in geom-proof.log. The original range probes missed empty tails
  and short loans. Adding them and an arena budget test refused all
  40 cache and 35 catalog mutations.
* stock.log reported `error: Bun 1.4.2 is older than the pinned Bun 1.4.5`.
  Select the installed pinned binary first on PATH. stock-retry.log
  records the passing stock tests.
* The lead join gave `AssertionError: game/render-core/src/faults.rs`.
  Verify both line conventions against the pin and normalize only
  copied manifests in scratch. The lead ledger still needs agreement.
* cache-check.log reported ``./check.sh: line 12: syntax error near unexpected token `;'``.
  The script changed during execution. The intact script ran again.
* cache-integration.log reported `error[E0599]: no method named`
  for set_fault, comparisons and moves on Vec. Use K's AVL for real
  lookups and the K ordered table for the deliberate sorted fault.
* retry-integration.log and queue-integration.log reported E0308,
  `expected u32, found u8` and `expected RcAssetsUsers, found &RcAssetsUsers`.
  Rename the scalar hidden by instrumentation and match the emitted
  by-value ABI.
* final-check.log reported `AssertionError: ('cache_move', 'rows[dst]=rows[dst-1]')`.
  Anchor the seed to the cache loop alone. verified.log reported
  `AssertionError: recording`. Give excluded batches independent keys
  and regenerate vectors. The stale sweep gave `AssertionError: views`
  until refreshed. All receipts now match.
* third-integration.log reported `Entry witnesses 28 of 31`. Add
  the sorted-fault unit test and a public Pool program for the two
  budget calls missed by the original suite trace.
* The repository gate remains red. npm.log and npm-final.log show
  `LLP references and metadata: spawnSync python3 ETIMEDOUT` and
  `Gate exceeded its 60-second budget.` The last run took 60.03 s.
  The middle attempt in npm-retry.log exhausted the budget during
  caps tests and timed out in issues and references as well. In the
  prior run all seven budget categories, 22/22 caps tests and issue
  format passed. Running python3 ref-check separately gave
  `337 LLP docs, 2475 refs in 74445 files, 0 errors, 0 unchecked`
  in scratch/ref-final.log. The aggregate timeout remains unresolved.

The most recent npm-seams.log shows the same reference timeout and
`2 check(s) failed in 60.02s.` All seven budget categories, all 22
caps tests and issue format passed. The standalone ref-seams.log
reports `337 LLP docs, 2549 refs in 83074 files, 0 errors, 0 unchecked`.

The first dispatch fixture used take on a fixed-array record slice.
The compiler returned LSR0107. Separate two-entry arrays fixed it.
Adding unrelated providers to the reach fixture then triggered
`AssertionError: ranges` in the receipt verifier. Restricting the
fixture to its actual provider restored the original verified hash.
