# Text engine paint handoff

The six assigned rows have rung 3 evidence for the behavior claimed.
One source is complete, four have ownership blockers and the test
file is replayed. Keep shipping Rust. This work is on the local
lane/text-engine-g-paint branch.

| Highest rung | Files | Physical lines | Lead inventory |
|---|---:|---:|---:|
| 0, 1, 2 or 4 | 0 | 0 | 0 |
| 3 complete, ends.rs | 1 | 336 | 337 |
| 3 partial, pieces.rs, alignment.rs, paint.rs and fast.rs | 4 | 2,642 | 2,646 |
| 3 replayed, paint/tests.rs | 1 | 316 | 317 |
| Total | 6 | 3,294 | 3,300 |

The lead's inventory counts terminal empty lines. See coverage.csv for
the exact paths and residual Rust operations. The compiler is
3214567e49a7c269f30b969994aa3e2fde1541a2 and Exact3 is
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The harness checks Rust
1.100.1. All changes to Rust test copies were confined to scratch.

## Evidence

* `./check.sh` passed. Ten Rust probes recorded 1,062 vectors. Each
  of native O3, ASan/UBSan, Pilot and Wasm passed 29 replay tests
  and 3 separate ownership tests. Lean certification passed with
  zero counterexamples for both targets. Each had 462 approved and
  210 residual sites in the portable build, 523 and 209 with sessions.
* 45 targeted faults were refused. Of 60 sampled faults, 59 were
  refused and one was equivalent at visual level 256. No timeouts.
  All 54 portable dispatches returned successfully in stock cases.
  Suppressing any one in the adapted build caused a test failure.
  Substituting zero cost in the end walk also failed as expected.
* Stock and adapted builds each passed 81 active exact-text tests
  including 8 paint cases, 3 exact-text-balance tests and 3 optional
  release cases. Four full Unicode cases require a missing pinned
  corpus. The checked-in files are subsets. Their digest check against
  the full manifest reported `BidiCharacterTest.txt: FAILED` and
  `BidiBrackets.txt: FAILED open or read`. No external download.
* `./check.sh joined` passed on the full group order. It additionally
  exercised 12 exact-text-typeset tests, for 99 passing tests in each
  build including release cases. The native and Wasm joins each had
  1,967 approved and 1,187 residual sites. See joined.json. The shared
  coverage inventory separately stops on `AssertionError: .../rust/text/engine/src/bidi.rs`.
  NOTES.md lists all three differing counts. No sibling was edited.
* `./check.sh bench` matched the reference layouts. Nine long pairs
  gave median elapsed ratios of 1.68 for cached and 1.47 for mixed
  layout. Median peak RSS rose by 212,992 and 49,152 bytes. Neither
  workload established parity. See research.md and bench.json for the
  controls, section costs, memory and the shorter runs before and
  after reusing projection buffers.

## Blocked work

1. Pieces needs the layout queue to accept the actual member allocation
   on retirement. Rust still lends backing rows and transfers that list.
2. Alignment needs persistent group storage and the exact layout
   resolver for authored percentages and calc across the runtime join.
3. Paint needs prepared, shaper and output payloads across polls. The
   K session preserves loan and ticket state internally, but a Wasm
   export cannot keep its arena and the Rust binding cannot take that
   arena. Provider effects, final source clipping, typed line transfer
   and retirement remain in the adapter.
4. The cached path needs borrowed glyph and cell views with the same
   lifetime as the prepared core. Rust holds the loan and projects
   buffers. Even single-run measurement can allocate.

The next integration step is to link the existing owner operations,
layout resolver and retirement acknowledgements to the portable
runtime. See BLOCKERS.md for compiler output and NOTES.md for the
requested lead changes. Review seats remain open as required by the
lane's ban on reviewers. No adoption, push or shipping change.

## Repository checks

The initial `npm run check` passed all seven budget categories, 22 cap
tests and issue format, then reported `LLP references and metadata:
spawnSync python3 ETIMEDOUT` and `Gate exceeded its 60-second budget.
2 check(s) failed in 60.01s.`
The retry produced the same timeout. Running the same
`python3 ref-check` separately passed with 337 LLP documents,
2,475 references in 74,445 files, zero errors and zero unchecked
references. The combined gate remains red. No timeout was changed.
