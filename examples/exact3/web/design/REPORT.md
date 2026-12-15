# Web design lane

The final run used compiler 335a4d45 and Exact3 fa6a2bcc.
The native link now retains imported-path rows and shape data in K
in addition to the script and verdict stores. No row changed rung.
Keep shipping Rust. All three assigned files have evidence. The port is
partial and cannot advance to rung 3.

| Rung | Files | Rust lines | Outcome |
|---|---:|---:|---|
| 0 | 2 | 581 | Both test files replayed on native code |
| 1 | 1 | 1,110 | Partial tokens.rs implementation |
| 2, 3 and 4 | 0 | 0 | Unclaimed |
| Total | 3 | 1,691 | No complete source file |

## What moved in web/src/tokens.rs

* WebDesignImports replaces the retained import BTreeMap and host search
  in the native link. K orders Unix paths, selects checked edits, moves
  bytes and updates spans. The host retains one allocation for borrowed
  strings. Bulk collection and checked edits preserve different spellings
  on equivalent paths.
* WebDesignStyles owns mode CSS, document sheets, paired names,
  environment bytes and shadow alternatives in K arenas. It compares
  snapshots, forks paired schemes and emits document CSS. The two
  native owners import one shared numeric row from design_rows.lsrk.
* web_design_error renders 31 reference message forms. Host formatting
  remains for dependency diagnostics and file errors.

## Checks

* The pre-change rerun is committed as 298e89b47. The broad K input and
  adapter were unchanged. The local and supplemental links were rerun.
  The latest joined build passed on native64 and wasm32 with 6,579 approved
  and 3,804 residual sites on each. It includes 26 design exports,
  39 publication exports and 189 passing embed calls.
* One million checked updates and two million import reads matched Rust.
  One million generated shape comparisons and one million paired edits
  matched, as did 155 error strings. The import and style probes reject
  ten skipped calls even with the right Rust answers. The error probe
  rejects one more. The source decision bypass still fails token_shape.
* The extended paint and Forma link and the native owner variant each
  passed 11 enabled token unit tests with one ignored. All 169 public
  observations matched stock Rust exactly.
* Each of native O3, ASan/UBSan, Pilot and wasm32 passed 252 cases.
  Lean approved 414 sites and kept 306 runtime checks. The 290 original
  private vectors, one million dial cases and one million script sequences
  still match. Replay rejected all 120 sampled mutations, including
  30 new samples and 90 retained results with their original pin.

## What failed

* Both original assigned suites together passed four tests and failed
  one in stock Rust and in each link. At token_edits.rs line 463 the
  resident text case expects one copy of host-edit-ranges.js and finds
  zero. A separate capture exercised the button and shadow inputs after
  the failing case. Each also emitted zero copies.
* The routes dependent passed 85 tests, failed the same six and ignored
  21 in both configurations. Failure output matched after normalization.
* The broad linked web run passed 1,038, failed 46 and ignored 250 across
  88 test targets including documentation. Stock Rust reproduced
  all 46 failures in the 24 affected targets. Normalized diagnostics
  matched for 45. Both seeded_text_geometry runs timed out in the same
  browser hook, with different Cargo progress and elapsed times.
  Only the failed cases were rerun as stock controls.
  Some fixtures require network listeners or a Git index. Other failures
  include byte records, publication behavior and diagnostics.
* The combined gate exits 1 with “Integrated Rust suites failed. See
  evidence.json and oracle/failures.” The underlying stages were run
  separately and assembled using ./check.sh report.

## Repository checks

All four constituent checks passed separately. Seven budget categories
were within their caps, 22 budget tests passed, issue format passed and
ref-check validated 2,233 references in 54,196 files and 328 LLP
documents with zero errors and zero unchecked. The combined npm run
check exceeded its 60-second limit before and after the merge. The latest
combined run timed out in ref-check. The output is in oracle/failures/repository.txt.

## Remaining ownership

A native K owner cannot return a borrowed slice. The direct Rust
surface is 18 lines across five accessors in the 1,110-line source file.
See repro/source_borrow.lsrk and the lane BLOCKERS.md. The adapter pins
path and text bytes. The generated owner binding limits individual byte
loans to i32::MAX. The path comparator targets Unix.

Publication now exports web_build_for to initialize an attempt. Contract
compilation and rendering, complete prepare_checked outputs, census and
paint ownership are still missing. Rust retains Arc revisions, file and
timing calls, asset and paint handles, sibling serialization and the
serde_json::Value result. The broad suites use a smaller bridge. Full
three-arm public equivalence and whole-page timing remain open.

The 32-path import workload took 5.27 times Rust at the paired median.
K took 18.35% less time in the final installed-style sample, but the
earlier comparison was inconclusive. That workload excludes census
conversion. See research.md for paired intervals and peak resident memory.

The paired median for the allocating retained adapter was 51.66% lower
than the shipping formatter. K took 77.51% longer in the borrowed
comparison. The optimized streaming adapter took 28.85 times the Rust
time in the route workload. The K owner took 18.69 times the Rust time.
There is no whole-page timing or evidence of parity. The lane fence
excluded outside reviews. The Astra 6.3, Fable and Neon seats stayed open.

See examples/exact3/web/design for coverage.csv, evidence.json, README.md,
NOTES.md, research.md, baseline.json, routes.json, imports.json, styles.json and oracle/failures.
The lane root also contains BLOCKERS.md.
