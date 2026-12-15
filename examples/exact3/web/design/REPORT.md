# Web design lane

Keep shipping Rust. All three assigned files have evidence. The port is
partial and cannot advance to rung 3.

| Rung | Files | Rust lines | Outcome |
|---|---:|---:|---|
| 0 | 2 | 581 | Both test files replayed on native code |
| 1 | 1 | 1,110 | Partial tokens.rs implementation |
| 2, 3 and 4 | 0 | 0 | Unclaimed |
| Total | 3 | 1,691 | No complete source file |

## What passed

* The design module has 208 approved Lean sites and 133 residual checks.
  Each of native O3, ASan/UBSan, Pilot and wasm32 passed 206 tests.
  The oracle includes 290 private vectors. The seeded native comparisons
  passed 1,000,000 dial cases and 1,000,000 script sequences. Replay
  refused 80 of 80 sampled K mutations across eight files.
* The lead's embed, edits, publication and design join passed on native64
  and wasm32 with 2,821 approved and 1,731 residual checks each. All 25
  design exports were present. The 189 embed calls passed on wasm32.
* The extended paint, Forma and design link passed 11 enabled token unit
  tests with one ignored. All 169 recorded observations matched across
  stock Rust and two linked runs. Removing the K source decision caused
  the expected failure at token_shape.rs line 25.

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
  all 46 failures in the 24 affected targets. The normalized diagnostics
  matched for every failure. This was a rerun of the failed cases only.
  Some fixtures require network listeners or a Git index. Other failures
  include byte records, publication behavior and diagnostics.
* The combined gate exits 1 with “Integrated Rust suites failed. See
  evidence.json and oracle/failures.” The underlying stages were run
  separately and assembled using ./check.sh report.

## Repository checks

All four constituent checks passed separately. Seven budget categories
were within their caps, 22 budget tests passed, issue format passed and
ref-check checked 2,120 references in 49,145 files and 310 LLP documents
with zero errors and zero unchecked. Both npm run check attempts timed
out during LLP validation. The combined gate remains red. Its output
is in oracle/failures/repository.txt.

## Remaining ownership

Publication does not expose the K prepare_checked and build_for jobs.
Contract session compilation, graph loading, census data and complete
payload owners are missing from this link. Rust still pins the Arc
generations, performs file operations and dependency calls, holds the
large payloads, converts JSON and formats errors. The K record transitions
need an owner that allocates fresh revisions across copies. Complete that
handoff before attempting a full public three-arm replay. The sampled
mutations and one bypass control do not establish whole-file coverage.

The paired median for the allocating retained adapter was 48.45% lower
than the shipping formatter. K took 65.76% longer in the borrowed
comparison. The optimized streaming adapter took 23.04 times the Rust
time in the route workload. There is no whole-page timing or evidence
of parity. No outside reviews ran under the lane fence.

See examples/exact3/web/design for coverage.csv, evidence.json, README.md,
NOTES.md, research.md, baseline.json, routes.json and oracle/failures.
The lane root also contains BLOCKERS.md.
