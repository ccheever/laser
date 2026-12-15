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

The [combined check](evidence.json) ran from a clean archive of the
merged grid tree at 7ed7c602a plus the lead changes. The compiler
integration at b6a8643bd leaves grid and snapshot 006 unchanged.
The compiler switched during an earlier attempt. I discarded the
mixed run and used a private copy of Laser 335a4d45 and the Lean
checker for the rerun. The [hashes](oracle/baselines/merge-7ed7c602a/summary.json)
matched before and after the checks. The Rust pin is fa6a2bcc with
rustc 1.100.1.

The sole conflict was `geometry/evidence.json`. I took the integration
version and verified all geometry and sizing paths against the merge
parent. The combined check now runs the group commands in scratch.
It preserved all 461 group files, including their modification times.
The lead records its own [geometry result](oracle/geometry-run.json),
[mixed lane comparison](oracle/mixed.json) and macOS placement evidence.
The geometry and tracks publications use 9d7587d8 and 2f0700f0.
Other group publications use 91ed8193. The group lanes own their
refreshes. The combined results cover every group on 335a4d45.

The [base check](oracle/base_snapshot.py) verifies the three files from
snapshot 006. It rejected an old copy, an edited copy and a simulated
update in disposable trees. The [preceding run](oracle/baselines/merge-513a16a27/README.md)
used 91ed8193 and an earlier sizing implementation.

An earlier placement run failed to find oracle/arena_replay.py
in scratch. A later audit found stale placement stress results after
an owner change. The staged check now includes the arena module and
Node driver, and the stress capture covers 4,096 trees on the same
compiler as the current run.

The first repository check timed out at 60 seconds with
`spawnSync python3 ETIMEDOUT`. The standalone reference validator
passed with 310 LLP documents and 2,120 references in 49,088 files,
zero errors and zero unchecked references. After the compiler merge
at 83f508660, the unchanged repository check passed in 54.45 seconds.
It passed all 22 validation tests, checked issue format and found
no errors or unchecked references across 328 LLP documents and
2,169 references in 49,115 files.

Each of the optimized native, sanitizer and Pilot runs passed 4,179
tests. All 556 fixed mutations were rejected. Wasm counts describe
different inputs and sometimes overlap the same cases.

| Group | Tests per build | Fixed mutations rejected | Wasm coverage |
|---|---:|---:|---|
| names | 45 | 14 | 45 table tests and 127 identifiers |
| geometry | 2,360 | 68 | 10,384 helper results and 46,454 calls |
| tracks | 237 | 76 | 235 tests each with arenas and bounded storage |
| place | 578 | 45 | 578 tests including 472 arena cases, plus 227 probes |
| sizing | 89 | 76 | 64 axes each with arenas and bounded storage |
| position | 64 | 21 | 1,198 rows |
| lanes | 100 | 14 | 100 arena tests and 2,111 rows |
| support | 111 | 48 | 111 arena tests and 2,452 rows |
| lane_updates | 159 | 50 | 2,437 rows |
| patch | 66 | 45 | 476 rows and 12 guards |
| simple | 40 | 32 | 290 rows and 7 guards |
| frame | 330 | 67 | 6,266 rows |

The separate provider checks passed 239 track replays and 124 native
owner cases, plus 104 sizing replays and 96 native owner cases. The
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
  3,863 Lean approvals and 2,112 sites retaining runtime checks. The
  crate build and standalone geometry, placement and frame builds passed with
  the Rust source path set to a missing directory.
* The [ordinary grid comparison](oracle/matrix.json) matched all
  1,353 publications and 183 refusals, including the exact spent and
  remaining credit on 214,893 polls. The overlay checked all 291
  native K exports for duplicate definitions.
* [Geometry](oracle/geometry-run.json) reproduced 3,058 targeted Rust
  rows and 46,454 full calls. The second capture checked 27 operations
  and detected all 27 omitted calls even when supplied correct answers.
* Sizing matched 87 public edge probes in each of debug and release
  builds. The check caught all ten Rust fallbacks and the skipped
  finalizer. The unmodified owner refused a retry on a failed draft.
  Reintroducing the lost failure flag in scratch tripped that assertion.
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
  23,800 comparisons. The [mixed lane check](oracle/mixed.json)
  matched 512 trees at two budgets.
* The sampled faults covered 72 implementation files. The test commands
  rejected 1,297 of 1,332 after follow-up. Of the 240 sizing edits,
  230 failed immediately and [eight more](oracle/provider-mutation-sample.tsv)
  failed the added checks. [Lead explanations](mutation-survivors.tsv) and
  [tracks explanations](tracks/mutation-survivors.tsv) account for
  the 35 equivalent changes. The sample leaves other possible faults untested.

## Costs and remaining limits

The [merged comparison](oracle/baselines/merge-7ed7c602a/README.md)
includes 150 integrated pairs and 11 sizing pairs. The 16-child solve
took 693.53% longer than shipping Rust at the median. Ranks 4 and 12
were +260.21% and +2,866.87%. Median peak process RSS was 3,784,704
bytes for Rust and 4,128,768 for the overlay. All ten integrated
medians favored Rust. The wide range on this shared host limits
comparisons between compiler revisions. The [study](research.md)
records the controls and earlier experiments.

The earlier [geometry allocation experiment](oracle/baselines/capacity/README.md)
kept the same inputs and K code. The median ordinary solve took
45.06% less time than the default overlay in six alternating rounds.
The trial's separate Rust comparison was still 133.15% slower at the
median. It remains a scratch variant with narrower test coverage.

Shared record edits, boolean fields, nested records and a generated
owner importing declarations passed the earlier reproductions on
335a4d45. Generated owners still need executable code in the entry
file. The lane picker copies a bounded depth prefix because an
Arena[i64] cannot lend it as a slice. The root adapts the tracks
Wasm harness in scratch. Sizing now exercises both storage modes
directly. No source row remains blocked. The typed API stays in the
host. The lane's BLOCKERS.md records the group requests and reproducers.
