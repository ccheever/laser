# Game core pages

On lane/game-core-g-pages, based on a4758abd, using compiler dc92ac9b
and Exact3 fa6a2bcc. The 13 assigned files account for 3,101 Rust
lines. These totals use whole files and measure evidence. The 555 lines
of the partial map are included in rung 3.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 0 | 0 | 0 | |
| 1 | 0 | 0 | |
| 2 | 2 | 529 | paged.rs and paged_difference.rs in tests |
| 3 | 11 | 2,572 | Two complete sources, one partial source, eight replayed test files |
| 4 | 0 | 0 | Reserved for independent review |

The K implementation owns the 32-way directory in src/paged_index.rs,
including allocation, retention, ordered search, copy work, merge and
release. K owns the scan, fallback and guarded edit decisions of
src/paged/stream.rs. The scratch build replaces both modules. For
src/paged.rs it uses K registration validation, poison state, edit
actions, comparison policy and candidate ordering. K also has a
standalone numeric map with keyed rows, canonical encoding, changes
and pruning. The original Rust tree and its tests are unchanged.

## Checks

* The pages build with the shared prelude passed native64 and wasm32
  Lean verification. Each had 538 approved and 615 residual sites.
  The store projection had 57 approved and 28 residual. The 37-source
  core join built on both targets with 1,112 approved and 1,126 residual.
* The stock Rust oracle passed 54 public tests. Two internal registration
  tests run in game core. All 56 paged cases passed in the linked suite.
  The source fingerprints include the saved map fixture.
* Native optimized, ASan/UBSan and Pilot agreed on 25 group tests and
  nine store projections. The checks rejected 26 group mutations and
  two projection mutations. The traces include 672 directory edits,
  eight map histories and 685 ordered comparator calls.
* The wasm32 replay matched 672 directory edits. The separate native
  numeric map matched 34,815 operations and a signed-key round trip.
* The integrated exact-game-core suite passed 887 with 19 ignored.
  Its dependent exact-game-physics-kinematic passed 116 with none
  ignored. Both used Cargo offline and locked. The stock ignored
  cases remain ignored.
* npm run check passed, including 22 file-limit tests and 1,186
  references across 270 LLP documents.
* Seven alternating pairs on 65,536 ascending keys gave first-run
  medians of 9.25 ms Rust and 41.47 ms K. Peak process memory medians
  were 3,860 and 4,732 KiB respectively. K was slower in all seven.
  The benchmark includes native ABI calls. It measures the index only.

Use ./check.sh for the receipt, ./check.sh build for K alone, and
./check.sh bench for raw samples. See evidence.json, coverage.csv,
research.md, bench.csv and README.md in examples/exact3/game/core/pages.

## Failures found during development

* Rust reported `E0463` when the harness guessed the dependency path.
  It now reads Cargo artifact messages.
* Four index traces reported old slots 566, 576, 565 and 599. The
  harness had compared a replacement with an insert-if-absent. It
  now calls the original private index directly for these operations.
* A broad validation mutation gave `[LSR0102] unknown identifier`
  for `declared`. Scoping it to registration produced runtime failures
  in three invalid declarations. Compiler errors earn no credit.
* A 32-page loan refused the 70-row round trip. It now has room for
  three simultaneous roots and the small loan has a rollback check.
  The 20-row control printed `seed_guard.lsrk: 1/1 passed` because
  relocation invalidated a hint. The 70-row case explicitly retains
  adjacent hints and printed `FAIL test_gc_pages_map_6: pilot=Ok(70)`
  under that mutation.
* `every_test_file_is_registered` failed with “Bun 1.3.14 is older
  than the pinned Bun 1.4.5”. The adapter now selects the installed
  project pin. The suite passed on rerun.
* `FAIL test_gc_pages_order` returned 31 before K matched the tail
  shortcut's operand order and the full bisection schedule. The
  original panic sweep alone missed that difference. Both mutations
  now fail the independent trace.

## Blockers and next work

1. Open Ord, Data and FnMut implementations and Rust panic propagation
   need specialization or typed effects. The compiler rejects callable
   parameter types, generic record syntax and try blocks in the lane
   probes. Rust supplies typed keys, predicates, game codecs, shapes,
   panic delivery and parts of map orchestration. The opaque key buffer
   may copy in full on a fork's first edit, outside the page counter.
   A generated dispatch for concrete game types and an explicit abort
   path would let more of the generic map move to K.
2. The joined game/store paged provider was unavailable at this merge.
   rows.lsrk specializes dense storage for 32-row leaves, u32 or unit
   payloads and numeric or entity keys. It can scan both maps when row
   roots differ. Rust still provides the generic 512-row store, work
   accounting and general diagnostic formatting. Store-only cases in
   two test files run through separate bounded K projections. Their
   integrated versions use that Rust store. Replace the local store
   and projections once the typed provider is available, then rerun
   its work laws and the integrated suites.

The lane's BLOCKERS.md records minimal compiler probes and the explicit
target import restriction. Ordered concatenation resolves the latter
for both builds. No shared declaration changes are requested.
