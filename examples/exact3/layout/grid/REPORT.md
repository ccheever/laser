# Grid integration report

Keep shipping Rust. The experimental overlay now bypasses all 16
original grid source files. The [assignment ledger](GROUPS.tsv) has
twelve finished groups and no open rows. The [combined inventory](oracle/groups.py)
counts each assigned row once and checks the newline count in Exact3
fa6a2bcc. The assignment counted the final line terminator as one extra
line in each of the 22 files.

| Highest rung | Source files | Test files |
|---|---|---|
| 4 | 0 | 0 |
| 3 | 16 complete, 12,671 lines | 6 replayed, 3,033 lines |
| 2, 1 or 0 | 0 | 0 |

The [native overlay](oracle/handoffs.json) runs unmodified tests through
K decisions and a Rust job carrier. Rust presents the solver trait,
keeps the typed pending payloads and performs API storage, tree, child
and fragment calls. K chooses the operation and owns the work cursors,
queue order, storage plan, publication and release decisions. The
adapter is substantial. [Scaffolding counts](README.md) exclude it from
ported K. No crate-wide independent review or adoption is claimed.

## Verification

The [combined check](evidence.json) passed from a clean archive of
5643e3ad4 after merging 513a16a27. The pins are compiler 91ed8193,
rustc 1.100.1 and Exact3 fa6a2bcc. The new
[base check](oracle/base_snapshot.py) verifies the three files from
snapshot 006. The earlier copy used 002. Both snapshots produced the
same selected name helpers, owner and joined library source. The
check rejected an old copy, an edited copy and a simulated update
in disposable test trees.

The preceding [Update 4 run](oracle/baselines/merge-74a884c05/README.md)
used compiler 9d7587d8. A subsequent compiler change interrupted one
comparison. I discarded that run. The first clean Update 5 comparison
is recorded [before the placement change](oracle/baselines/compiler-91ed8193/README.md).
I restarted the full suite when the placement guard changed. The
compiler and Lean checker hashes matched at the start and end of
the new run. The audit rejected mixed toolchain revisions.

An earlier attempt at f33ada5af stopped with FileNotFoundError for
`oracle/arena_replay.py` in the placement scratch copy. The corrected
runner stages both the arena module and its Node driver.

The old archive also failed the placement stress hash check at
`assert stress['rung1']==run['rung1']`. Its stored snapshot preceded
the owner fix. The evidence includes the separate 4,096-tree
rerun. The audit now prints the replay total instead of the last
dependent suite's result. It passes on the working tree and a clean
archive containing the updated evidence.

The repository check passed in 35.56 seconds on retry. The first
run reported `spawnSync python3 ETIMEDOUT` at the 60-second limit.
The standalone reference validator passed, then the unchanged command
passed budgets, all 22 validation tests, issue format and reference
validation. Both validators checked 310 LLP documents and 2,089
references in 47,024 files with zero errors or unchecked references.
The preceding snapshot also needed a retry after two such timeouts.

Each of the optimized native, sanitizer and Pilot runs passed 4,169
tests. All 530 fixed mutations were rejected. Wasm counts describe
different inputs and sometimes overlap the same cases.

| Group | Tests per build | Fixed mutations rejected | Wasm coverage |
|---|---:|---:|---|
| names | 45 | 14 | 45 table tests and 127 identifiers |
| geometry | 2,358 | 61 | 10,372 helper results and 46,399 calls |
| tracks | 237 | 76 | 235 tests each with arenas and bounded storage |
| place | 578 | 45 | 578 tests including 472 arena cases, plus 227 probes |
| sizing | 81 | 57 | 64 axes each with arenas and bounded storage |
| position | 64 | 21 | 1,198 rows |
| lanes | 100 | 14 | 100 arena tests and 2,111 rows |
| support | 111 | 48 | 111 arena tests and 2,452 rows |
| lane_updates | 159 | 50 | 2,437 rows |
| patch | 66 | 45 | 476 rows and 12 guards |
| simple | 40 | 32 | 290 rows and 7 guards |
| frame | 330 | 67 | 6,266 rows |

The separate provider checks passed 239 track replays and 124 native
owner cases, plus 96 sizing replays and 96 native owner cases. The
name owner also passed 64 cycles and 21 adapter probes. The
[placement check](oracle/placement-macos/stress.json) matched 478,914 steps
on 4,096 trees including 459 refusals.

### Native integration and fault sampling

* All 65 grid tests passed, including normally ignored cases. Block
  passed 192 enabled tests with 21 ignored. The adapter reproduced
  2,396 support calls, 56 pool cases and 35 release traces.
* Two normally ignored block cases ran separately on each implementation.
  Cancellation passed. Incremental reuse failed on uncached seed 1 in
  both builds with [identical tree output](tracks/oracle/uncached-seed-1.txt).
  The [handoff results](oracle/handoffs.json) include the test name
  and output hash.
* All 30 shared records and 198 fields passed in both directions on
  optimized native, sanitizer, Pilot and Wasm. The joined library had
  3,860 Lean approvals and 2,112 sites retaining runtime checks. The
  crate build and standalone geometry, placement and frame builds passed with
  the Rust source path set to a missing directory.
* The [ordinary grid comparison](oracle/matrix.json) matched all
  1,353 publications and 183 refusals, including the exact spent and
  remaining credit on 214,893 polls. The overlay checked all 291
  native K exports for duplicate definitions.
* [Geometry](geometry/evidence.json) reproduced 3,046 targeted Rust
  rows and 46,399 full calls. The second capture checked 27 operations
  and detected all 27 omitted calls even when supplied correct answers.
* [Placement on macOS](oracle/placement-macos/evidence.json) and
  [Linux](place/evidence.json) agreed on all 578 tests. The adapter
  checked 59 cases and detected 24 skipped calls plus skipped retirement
  and release. Cancellation originally left the wrong queue length on
  190 sparse and 180 dense prefixes. After the fix all
  [2,924 prefixes](oracle/placement-macos/retirement.json) matched,
  including those original schedules. Dropping any of the five cleanup
  batches failed the comparison. Four new boundary mutations were
  rejected. One tests a private K presence flag outside the Rust API.
* [Frame](frame/evidence.json) replayed 6,266 distinct cases, including
  the observed phase changes and 64 seeded FIFO and baseline traces.
  All 330 tests passed on each of three builds and all 67 fixed mutations
  were rejected. [Native name stress](oracle/stress.json) matched
  23,800 comparisons. The [mixed lane check](lanes/oracle/mixed.json)
  matched 512 trees at two budgets.
* The sampled faults covered 72 implementation files. The test commands
  rejected 1,081 of 1,116. [Lead explanations](mutation-survivors.tsv) and
  [tracks explanations](tracks/mutation-survivors.tsv) account for
  the 35 equivalent changes. The sample leaves other possible faults untested.

## Costs and remaining limits

The [new comparison](oracle/baselines/merge-513a16a27/README.md)
includes 442 pairs on 30 workloads. Across 15 pairs the 16-child solve
took 250.54% longer than optimized Rust at the median, with ranks 4
and 12 of +227.92% and +263.28%. Median peak process RSS was 3,817,472
bytes for Rust and 4,259,840 for the overlay. Resumed lanes took
229.69% longer and full-credit lanes took 156.31% longer. All ten joined
medians favored Rust. The [study](research.md) keeps the earlier
comparisons, process controls and limitations of these shared-host
measurements. The [earlier last-credit trial](oracle/baselines/last-credit/README.md)
reduced calls but did not establish a speedup.

The earlier [geometry allocation experiment](oracle/baselines/capacity/README.md)
kept the same inputs and K code. The median ordinary solve took
45.06% less time than the default overlay in six alternating rounds.
The trial's separate Rust comparison was still 133.15% slower at the
median. It remains a scratch variant with narrower test coverage.

Shared records pass through read-only, contract-free native helpers.
Edited, nested and boolean fields and generated owner ABIs still require
the joined build. Internal arenas work on Wasm. The root runner stages
the direct and bounded checks for tracks and sizing in scratch while
their standalone checks expect an earlier compiler limitation. See
[lead notes](LEAD-NOTES.md) for the two changes. No source row remains
blocked. Ordinary native owners now accept signed slices. The
lane picker still copies a bounded depth prefix because the signed
arena cannot lend it as a slice. The typed API remains in the host.
The lane's BLOCKERS.md includes the small reproducers, diagnostics and workarounds.
