# Grid integration report

Keep shipping Rust. The experimental overlay now bypasses all 16
original grid source files. The [assignment ledger](GROUPS.tsv) has
twelve finished groups and no open rows. The [coverage ledger](coverage.csv)
counts newlines in Exact3 fa6a2bcc. The assignment counted the final
line terminator as one extra line in each of the 22 files.

| Highest rung | Source files | Test files |
|---|---|---|
| 3 | 16 complete, 12,671 lines | 6 replayed, 3,033 lines |
| 2, 1 or 0 | 0 | 0 |

The [native overlay](oracle/handoffs.json) runs unmodified tests through
K decisions and a Rust job carrier. Rust presents the solver trait,
keeps the typed pending payloads and performs API storage, tree, child
and fragment calls. K chooses the operation and owns the work cursors,
queue order, storage plan, publication and release decisions. The
adapter is substantial. [Scaffolding counts](README.md) exclude it from
ported K. No independent review or adoption is claimed.

## Verification

The [combined check](evidence.json) passed from a clean archive of
faca60acd with compiler 9d7587d8, rustc 1.100.1 and Exact3 fa6a2bcc.
The evidence audit passed in the archive and in the working tree.
The repository check also passed, including 22 validation tests, issue
format and LLP references.

Each of the optimized native, sanitizer and Pilot runs passed 1,728
tests. All 511 fixed mutations were rejected. Wasm counts describe
different inputs and sometimes overlap the same cases.

| Group | Tests per build | Fixed mutations rejected | Wasm coverage |
|---|---:|---:|---|
| names | 45 | 14 | 45 table tests and 127 identifiers |
| geometry | 23 | 51 | 10,372 rows |
| tracks | 237 | 76 | 235 tests each with arenas and bounded storage |
| place | 472 | 36 | 472 arena tests and 227 additional checks |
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
[placement check](place/oracle/stress.json) matched 478,914 steps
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
  3,769 Lean approvals and 2,108 sites retaining runtime checks. The
  crate build and standalone geometry and frame builds passed with
  the Rust source path set to a missing directory.
* The [ordinary grid comparison](oracle/matrix.json) matched all
  1,353 publications and 183 refusals, including the exact spent and
  remaining credit on 214,893 polls. The overlay checked all 293
  native K exports for duplicate definitions.
* [Geometry](geometry/evidence.json) compared 10,372 results on four
  targets, including the bounded traversal. Both live constructors,
  the ratio calls and traversal reproduced all 3,046 Rust harvest rows.
  The test rejected 51 fixed mutations.
* [Frame](frame/evidence.json) replayed 6,266 distinct cases, including
  the observed phase changes and 64 seeded FIFO and baseline traces.
  All 330 tests passed on each of three builds and all 67 fixed mutations
  were rejected. [Native name stress](oracle/stress.json) matched
  23,800 comparisons. The [mixed lane check](lanes/oracle/mixed.json)
  matched 512 trees at two budgets.
* The sampled faults covered 71 implementation files. The test commands
  rejected 594 of 612. [Lead explanations](mutation-survivors.tsv) and
  [tracks explanations](tracks/mutation-survivors.tsv) account for
  the 18 equivalent changes. The sample leaves other possible faults untested.

## Costs and remaining limits

Across 15 pairs the joined 16-child solve took 63.89% longer at
the median. Peak process RSS was 3,833,856 bytes for Rust and 3,981,312
for the overlay. Resuming lanes one credit at a time took 167.69%
longer. Full-credit lanes took 30.19% longer. The [study](research.md)
records 30 workloads with controls, uncertainty and peak memory.
All ten joined medians favored Rust. A separate [last-credit
trial](oracle/baselines/last-credit/README.md) eliminated 40,960
wrapper calls in a batch of 128 one-credit solves. The timing ranges
overlap. The default solver keeps the simpler reply format.

Shared records pass through read-only, contract-free native helpers.
Edited, nested and boolean fields and generated owner ABIs still require
the joined build. Internal arenas work on Wasm. The root runner stages
the direct and bounded checks for tracks and sizing in scratch while
their standalone checks expect an earlier compiler limitation. See
[lead notes](LEAD-NOTES.md) for the two changes. No source row remains
blocked. Owner methods still need unsigned word slices for signed
depths. The typed API remains in the host. The lane's BLOCKERS.md
includes the small reproducers, diagnostics and workarounds.
