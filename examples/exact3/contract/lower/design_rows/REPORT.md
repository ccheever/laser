# Retained design rows

No file changed status at 9fde8624b6. The complete files are
control_roles.rs and theme/inherit.rs. The new services advance
theme/rows.rs, which remains partial at rung 3.

| Highest rung | Rust files | Physical lines |
|---|---:|---:|
| 0, 1, 2 and 4 | 0 | 0 |
| 3 complete | 2 | 1,126 |
| 3 partial | 1 | 1,211 |
| Total | 3 | 2,337 |

## What moved into K

[cl_rows_ask](checks.lsrk) uses the shared ClRowCheck. K selects the
next ancestor, element, token, leaf, component or style request.
It accepts one response for the outstanding serial, retains the
element use list, and stops on a failed read or the first diagnostic.
K publishes the verdict, failing row and error handles and the pass
bit used by the lazy prior check. Rust lends the actual syntax and
returns provider responses, including displayed errors and spans.

[cl_rows_catalog and cl_rows_declared](answers.lsrk) build and query
the shared ClAssetCatalog. K folds ASCII names and indexes the
original and folded identities with kinds 8 and 7. A single projection
serves repeated reads of a Declared snapshot in the same preview.
Distinct spellings keep their ordinals and the first folded match wins.
This row has no icon mutation or stack insertion path.

## What still waits

* The capture owner must lend a live checked job, retained scan,
  ticket, document revision and expression identities. The detached
  rows lack those handles, the root type and shape tables and the
  edits for externally pushed scopes. The K lifecycle test covers
  release and rebinding without a live producer.
* The original Forma source book, private fold data, checker,
  profiles and quiet binding for both snapshots are still external.
  The K overlay materializes synthetic tokens and controls retry.
  See [the parent request](../NEEDS.md) for the fold producer.
* Conditional classes, checked style values, named tokens and
  displayed error substitution still require sibling providers.
  Font family parsing, face requests, declared handles for the
  retained scan and live file observations are also outstanding.
  [NOTES.md](NOTES.md#for-the-lead) specifies each required input.

## Verification

The [evidence](evidence.json) records compiler 3214567e49a7, Exact3
fa6a2bcc0b30 and rustc 1.100.1 (20ddd0171 2026-11-25). Both K modules also built
from an empty cache with no Rust tree. Lean certified 2,989 of
4,935 sites and left 1,946 runtime checks. Seven
base files matched snapshot 007.

* 111 Rust tests reproduced 707 vectors. 752 tests passed on
  optimized native, ASan/UBSan and Pilot. Node passed 748 Wasm tests.
* The standalone adapter matched all 205 passing lower tests and
  25 evaluator tests by name. The retained-query probe matched the
  original Rust output byte for byte, including the deferred ancestor.
* All 43 skipped calls were detected. 36 failed the test directly
  and 7 needed the completion check. The
  gate caught 43 exact replays without K and 43 post-call errors.
  All 16 replacements of successful answers with refusals failed.
  The supplemental trace reached cl_rows_ask, cl_rows_catalog and
  cl_rows_declared. Each failed on a skip or substituted answer.
* 1,000,000 generated inputs at seed 71 covered provider order,
  catalog identity, 594,612 invalid UTF-8 inputs and all 256 byte
  tags. The two preview paths agreed on 2,048 requests. Both
  admitted 1,940 and refused 108. The successful requests
  dropped 1,773 expressions in total.
* All nine native stress tests passed, including 65,536 ancestors,
  65,536 declared names, 65,536 nested bindings and a 100,000-name cycle.
* All 70 deliberate mutations failed on all three engines. Only
  checks.lsrk and answers.lsrk were resampled. They refused all 16
  changes with zero timeouts. Sixteen other files retain historical
  results. Across those runs 138 of 144 changes were refused. The
  [six equivalent changes](mutation-survivors.tsv) have written proofs.
* The clean Linux x86-64 archive ran without KPORT or LANE_ROOT.
  Names, modes and contents of 76,824 files had identical SHA-256
  before and after the check and benchmark, e05827ba9e6ab9f71d904135ec2654aec6d7139b5d3e271d8d212712f2bbad5a.
  macOS arm64 was unavailable.

## Joined checks and timing

The parent coverage audit passed for 186 paths. Its ledger counts
2,340 newline segments here. The physical counts are 575, 551 and
1,211 in ledger order. The repository passed 22 regression tests,
budgets, issue format and reference validation.

The [joined run](joined.json) used 642 input files. Lean certified
38,926 of 61,716 sites. The parent runner passed 205 lower tests,
177 exact-engine-origin tests, 25 exact-core-eval tests, 110 CLI
tests and 12 termination tests. Separate runs passed the three ignored
width tests and both ignored sessions. Another 25 probes passed.
The joined lower trace reached cl_rows_ask. The catalog paths are
covered by the separate retained query. The staged kernel-style
sibling has SHA-256 eda3d96062a135e4c001d90937e1aed678d488c56743065e8f66b530c7b38dc9.
See the [suite totals](oracle/joined-suites.tsv) and the [scratch
assembly details](BLOCKERS.md). No shared source was edited.

The [audit follow-up](AUDIT-RESPONSE.md) documents the previous
quadratic lookup. At 20,000 elements this run recorded
60.71 ms packing, 38.63 ms in Rust and
5.28 ms for K and comparison. Seven paired batches of
200,000 plain places took a median 8.199 ms in Rust and
8.758 ms in K. Combined peak RSS was 120,376 KiB. Timings
on the shared host vary. See [raw pairs](oracle/bench.log) and
[research notes](research.md).
