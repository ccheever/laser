# Layout API tree

The tree group owns nine Rust files and 4,851 lines. Six files reached
rung 3 through runtime K calls in both stock Rust suites. Two source
files still require services from the live job provider. See coverage.csv
for the file ledger and BLOCKERS.md for the two probes and line counts.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 1 | 0 | 0 | |
| 2 | 3 | 2,965 | style.rs, style/undo.rs and all 12 cases in style/tests.rs |
| 3 | 6 | 1,886 | job_tree.rs, style/admission.rs, style/children.rs, style/order.rs, style/state.rs and style/tree.rs |
| 4 | 0 | 0 | |

Rung 2 comprises 2,429 partial implementation lines and 536 replayed
test lines. The gate checks the original bodies of all 25 inline and
standalone Rust tests in scope before running the integrated suites.

## Ownership and blockers

* style.rs still needs a job owner that preserves borrowed style, child
  and text projections across writes and suspension. K owns a standalone
  slot table, heap and editor. The integrated adapter calls K for text
  writes, versions, limits, dependency deltas, reads and several style
  predicates. It still uses Rust slots and Rc payloads for insert, style
  replacement and structural mutation. 612 of 1,430 lines occur in
  unchanged Rust function bodies, including wrappers.
* style/undo.rs still needs the transfer of held payloads from live jobs
  to rollback and retirement. K chooses the ancestor repair order,
  reparent phases, child batch boundaries and restoration requests.
  Rust still captures the actual private payloads, performs shared
  style assignment and consumes the saved values. 715 of 999 lines
  occur in unchanged functions. See NOTES.md for the session handoff.
* style/state.rs uses a K cursor for slot and field selection, formatting
  keys, epochs, lists, limits and optional leaf pointers. Rust supplies
  addresses and the requested Debug calls for dependencies, keyword
  counts, refusals, text, box style and text style. The adapter appends
  to the caller's String. The exact trace matched the stock writer byte
  for byte. The independent packed K comparator uses stable handles.

## Verification

The standalone native64 and wasm32 Lean runs each approved 2,668 of
4,422 sites with 1,754 residual. The combined 12-group build at
c1461ee42 approved 6,822 of 11,857 on each target with 5,035 residual.
Both release builds passed for both targets. Eight order traces through
65,536 children matched Rust in native and Wasm execution.

The main suite passed 152 checks on native-o3, native-asan-ubsan and
Pilot, including 136 generated from Rust vectors. The second suite
passed ten checks, including seven from txn and one repeated tree
trace. The two suites contain 161 distinct checks.

A seeded native run compared 1,000,000 valid text inputs and 1,000,117
scan steps, exercised a heap growth retry and rejected 62,500 invalid
UTF-8 inputs. The separate adapter comparison matched five panic
payloads and rejected 53 individual K bypasses plus a combined bypass.

The stock release suites passed all 112 exact-layout and 67
exact-layout-flex cases, including normally ignored tests. The Rust
build warns about unused helpers and imports and mutable references
to temporary budgets. An earlier source mismatch
during a scheduled merge stopped publication. The clean gate passed
in an archive of c1461ee42. The final rerun of the boundary suite
included the added undo refusal and reproduced the same evidence.
Both checks required the same compiler digest and production source.

All 26 hand-seeded mutations were rejected. A separate kmutate run
sampled one fault per production file. The missed refusal on pending
undo led to another test and a targeted rerun. All 15 were refused,
with no timeouts. The sample is small. See oracle/audit.tsv and
research.md for the earlier survivors and failed runs.

The repository check passed all 22 budget tests, issue validation
and the reference check of 1,673 references in 271 LLP documents.

## Baseline

Nine paired samples of 2,000 calls over 16,386 borrowed bytes gave a
median of 22.39 ms in Rust and 17.89 ms in K. The second Rust control
varied from 18.8 to 35.1 ms. The Rust entry also pays for dynamic tree
reads. No speed conclusion follows. Neither scan allocates per call by
inspection. The K tree uses a 24-word header, 56 u64 words per slot,
213 per shared style and 27 per text style before heap headers.
The heap reuses whole blocks and can fragment. See oracle/samples.csv
for the raw pairs and research.md for the allocation model.
