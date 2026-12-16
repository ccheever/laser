# Web data

The nine assigned rows cover 4,861 lines. Five production files
(2,371 lines) are partial and two test files (848 lines) are replayed.
These seven rows (3,219 lines) reach rung 1. Two test files (1,642 lines) remain
uncredited at rung 0. No whole file reaches rung 2, 3 or 4. Narrower
differentials are recorded in evidence.json. The port is experimental.

## Shared interfaces

All three targeted files remain partial. The module reader now uses the
shared file map to build both maps and merge assets. The evaluator uses
base JSON to decode named and positional refusals and skip nested extra
fields. The evaluator and TypeScript paths use exact-diag for records,
fixes, ranges and warnings. Both use the shared Diagnostic directly.
The adapter supplies range coordinates and materializes K's answer
from spans in a single byte pool. NOTES.md lists the remaining gaps.

## Verification

The check ran in phases under compiler 3214567e and Rust 1.100.1.
The group root has 887 unique declarations. Lean approved 2,996 sites
and retained 1,655 runtime checks on each of native64 and wasm32.
A Git export with RUST_TREE unset passed 224 cases on native-o3, native
ASan/UBSan, Pilot and Node wasm. The export and linked run produced the
same K sources and native archive. The three Rust harvest tests supplied
11 plan, 92 ESM and 27 argument cases. Count supplied 55. Another 39
private cases cover the adapter boundaries.

All 29 million generated comparisons matched, including a million each
for map merges, evaluator reports and checker reports. All 432 list
diagnostics matched. Each of the 60 adapter bindings detected both an
early return and replacement of its computed answer. The dedicated Count
control passed 63 cases and each of nine faults failed a named test.

The 16-file sample produced 153 failed replays, two equivalent edits
and five build errors among 160 attempts. No survivor is unexplained.
All five compiler errors changed an exclusive range to invalid syntax.
They keep the audit check red and are excluded from the refusal count.
See mutation-survivors.tsv and oracle/failures/mutation-build-errors.txt.
See AUDIT-RESPONSE.md for the Linux replay and macOS verification gap.

All five K dependency examples passed on three arms. Across seven pairs
on 30,000 calls with a 512-byte ASCII string, median times were 15.10 ms
Rust and 62.90 ms K. Both processes peaked at 31,392 KiB RSS.
The repository gate timed out at 60 seconds. All seven cap categories,
22 cap tests, the issue check and reference check passed separately.
The latter covered 337 documents and 2,371 references. See
oracle/failures/gate-seams.txt and oracle/gate-parts.txt.

## Integration checkpoint

The linked web library has 451 passes, four missing-esbuild failures
and 117 ignored tests. The doc test, three Caltrain home tests, seven
dependent tests and eight optional exports and evaluator tests passed.
The app-data filter has 13 passes, one missing-esbuild failure and seven
ignored tests. Authored data has 12 passes, two failures and one ignored
test. The initial diagnostic bridge finished all 86 integration targets
with the library and doc tests. There were 1,032 passes, 52 failures and
250 ignored. The stock run reproduced the esbuild failure, the authored
snapshot mismatch and the missing rolldown parser. The typed diagnostic
build is undergoing a separate full run.

## Blockers

The dependency-affected spans below include partially implemented
operations. They do not measure ported lines. BLOCKERS.md gives the
line ranges and the five executable examples under repro/.

| Rust source | Needed to finish | Affected lines |
| --- | --- | ---: |
| app_data.rs | Settled plan, argument lowering and builder transaction with page-key rebuilding | 162/402 (40%) |
| app_data_types.rs | Publication declarations, input map lookup and TypeScript checker | 43/72 (60%) |
| app_data_rust.rs | Transfer between the evaluator codec and live plan, including Refusal compatibility | 19/153 (12%) |
| app_data_rust_plan.rs | Contract bake scheduling, settlement and live answer callback | 80/414 (19%) |
| app_data_esm.rs | TypeScript parser and lexical binding graph, import resolution and bundling | 535/1,330 (40%) |

The app_data_tests live-replies case and the authored_data dataset
formatter and manifest cases bypass the data entries. Both test files
stay at rung 0. No change to the common records is requested.
