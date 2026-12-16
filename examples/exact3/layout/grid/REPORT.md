# Grid integration report

Keep shipping Rust. The experimental build replaces all 16 grid
source files. The sizing lane has one open row for the arithmetic
and ownership audit. The other 15 source rows are marked complete.
The [combined inventory](oracle/groups.py) counts newlines in each
assigned file at Exact3 fa6a2bcc. The original assignment counted an
extra final line in each of the 22 files.

| Highest published rung | Source files | Test files |
|---|---|---|
| 4 | 0 | 0 |
| 3 | 15 complete, 11,656 lines | 6 replayed, 3,033 lines |
| 2 | 1 partial, 1,015 lines | 0 |
| 1 or 0 | 0 | 0 |

## Three shared interfaces

The [inventory](SEAMS.tsv) counts six unique consumer files with
5,325 lines. Each interface touches lib.rs, so their individual
counts overlap. The initial group publications contained no partial
rows. The later merge reopened sizing.rs. The [sizing handoff](LEAD-NOTES.md)
records the exact adapter change and proposed row. The lead has
left the group's row intact.

| K interface | Consumer files | Lines | Ownership check |
|---|---:|---:|---|
| [Placement coverage](oracle/seam-runs/coverage.json) | 3 | 3,014 | Sizing reads the live K endpoints. All 2,924 retirement prefixes matched. |
| [Stored child walk](oracle/seam-runs/walk.json) | 2 | 2,655 | K selects the layout API cursor. All 63 traversal steps matched. |
| [Shared baselines](oracle/seam-runs/baseline.json) | 3 | 2,502 | Four K arenas matched 16,416 Rust map replies, including reuse. |

Each interface passed the native and Wasm tests and a separate
joined build. Each combined run passed 65 grid and 192 enabled
block tests. The checks caught omitted operations and changed
answers. See [the exports](EXPORTS.md) and [the layout API
requests](NEEDS.md) for the lifetime of each loan.

The [native overlay](oracle/handoffs.json) runs unmodified tests through
K decisions and a Rust job carrier. Rust presents the solver trait,
keeps the typed pending payloads and performs API storage, tree, child
and fragment calls. K chooses the operation and owns the work cursors,
queue order, storage plan, publication and release decisions. The
adapter is substantial. [Scaffolding counts](README.md) exclude it from
ported K. No crate-wide independent review or adoption is claimed.

## Verification

The [combined check](evidence.json) ran from a clean archive of
465f5bfdb1 with Laser 335a4d45, Lean and rustc 1.100.1. The
[comparison manifest](oracle/baselines/grid-seams/merged.json)
records the same source tree and compiler hashes. The group
commands run on scratch copies. All 462 group files retained their
contents and modification times. The lead records a separate
[geometry result](oracle/geometry-run.json). Older standalone
evidence belongs to the individual groups.

The [base check](oracle/base_snapshot.py) verifies three files from
snapshot 007. All three have the same bytes as in 006. The first
inventory check failed on a reference to the old directory. I fixed
the ledger and reran it. The first full sizing mutation run stopped
with LSR0102 because its isolated indefinite-space test lacked
gd_sz_free_after. The [staged runner](oracle/groups.py) now includes
the original helper with that test. The compiler error earned no
mutation credit.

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

Each of the optimized native, sanitizer and Pilot runs passed 4,204
tests. All 584 fixed mutations were rejected. Wasm counts describe
different inputs and sometimes overlap the same cases.

| Group | Tests per build | Fixed mutations rejected | Wasm coverage |
|---|---:|---:|---|
| names | 45 | 14 | 45 table tests and 127 identifiers |
| geometry | 2,360 | 68 | 10,384 helper results and 46,454 calls |
| tracks | 237 | 76 | 235 tests each with arenas and bounded storage |
| place | 578 | 45 | 578 tests including 472 arena cases, plus 227 probes |
| sizing | 103 | 104 | 64 axes each with arenas and bounded storage |
| position | 64 | 21 | 1,198 rows |
| lanes | 100 | 14 | 100 arena tests and 2,111 rows |
| support | 111 | 48 | 111 arena tests and 2,452 rows |
| lane_updates | 159 | 50 | 2,437 rows |
| patch | 66 | 45 | 476 rows and 12 guards |
| simple | 40 | 32 | 290 rows and 7 guards |
| frame | 330 | 67 | 6,266 rows |
| shared | 11 | 0 | 11 shared interface tests |

The separate provider checks passed 239 track replays and 124 native
owner cases, plus 118 sizing replays and 96 native owner cases. The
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
  3,958 Lean approvals and 2,134 sites retaining runtime checks. Earlier
  crate and standalone geometry, placement and frame builds passed with
  the Rust source path set to a missing directory.
* The [ordinary grid comparison](oracle/matrix.json) matched all
  1,353 publications and 183 refusals, including the exact spent and
  remaining credit on 214,893 polls. The overlay checked all 311
  native K exports for duplicate definitions.
* [Geometry](oracle/geometry-run.json) reproduced 3,058 targeted Rust
  rows and 46,454 full calls. The second capture checked 27 operations
  and detected all 27 omitted calls even when supplied correct answers.
* Sizing matched 91 public edge probes in each of debug and release
  builds. Each profile compared one million finalizations and one
  million axes, including 226,524 axes with saturated factors. The
  checks rejected ten skipped methods, a discarded finalizer and
  altered results. The owner refused a retry on a failed draft.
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
* The sample covered 77 implementation files. The checks rejected
  1,404 of 1,444 edits after follow-up. Of 240 sizing edits, 221
  failed immediately and [14 more](oracle/provider-mutation-sample.tsv)
  failed the added checks. The [shared sample](oracle/shared-sample.tsv)
  rejected 110 of 112 edits. [Lead explanations](mutation-survivors.tsv)
  and [tracks explanations](tracks/mutation-survivors.tsv) account for
  all 40 equivalent changes.

## Costs and remaining limits

The [merged comparison](oracle/baselines/grid-seams/README.md)
records 150 integrated pairs and 11 sizing pairs. The 16-child solve
took 261.78% longer than shipping Rust at the median. Ranks 4 and 12
were +249.56% and +289.76%. Median peak process RSS was 3,817,472
bytes for Rust and 4,292,608 for the overlay. All ten integrated
medians favored Rust. The isolated sizing median was +20.52%.
The [study](research.md) describes the controls and sources of noise.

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
directly. The sizing group owns its publication. The host still
supplies typed layout loans. The lane's BLOCKERS.md records the group requests and reproducers.
