# Layout API tree

The tree group owns nine Rust files and 4,842 lines by wc -l. Six files reached
rung 3 through runtime K calls in both stock Rust suites. Two source
files still require services from the live job provider. See coverage.csv
for the file ledger and BLOCKERS.md for the two probes and line counts.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 1 | 0 | 0 | |
| 2 | 3 | 2,962 | style.rs, style/undo.rs and all 12 cases in style/tests.rs |
| 3 | 6 | 1,880 | job_tree.rs, style/admission.rs, style/children.rs, style/order.rs, style/state.rs and style/tree.rs |
| 4 | 0 | 0 | |

Rung 2 comprises 2,427 partial implementation lines and 535 replayed
test lines. The gate checks the original bodies of all 25 inline and
standalone Rust tests in scope before running the integrated suites.

## Ownership and blockers

* style.rs still needs a job owner that preserves borrowed style, child
  and text projections across writes and suspension. K owns a standalone
  slot table, heap and editor. The integrated adapter calls K for text
  writes, versions, limits, dependency deltas, reads and several style
  predicates. K validates ancestor cycles, positions and recycling.
  The adapter still uses Rust slots and Rc payloads for insert, style
  replacement and structural mutation. 562 of 1,429 lines occur in
  unchanged Rust function bodies, including wrappers.
* style/undo.rs still needs the transfer of held payloads from live jobs
  to rollback and retirement. K chooses the ancestor repair order,
  reparent phases, child batch boundaries and restoration requests.
  Rust still captures the actual private payloads, performs shared
  style assignment and consumes the saved values. 572 of 998 lines
  occur in unchanged functions. See NOTES.md for the session handoff.
* style/state.rs uses a K cursor for slot and field selection, formatting
  keys, epochs, lists, limits and optional leaf pointers. Rust supplies
  addresses and the requested Debug calls for dependencies, keyword
  counts, refusals, text, box style and text style. The adapter appends
  to the caller's String. The exact trace matched the stock writer byte
  for byte. The independent packed K comparator uses stable handles.

## Verification

The standalone native64 and wasm32 Lean runs each approved 2,673 of
4,429 sites with 1,756 residual. The combined 12-group build at
d60235e72 approved 6,827 of 11,864 on each target with 5,037 residual.
Both release builds passed for both targets. Eight order traces through
65,536 children matched Rust in native and Wasm execution.

The main suite passed 156 checks on native-o3, native-asan-ubsan and
Pilot, including 136 generated from Rust vectors. The second suite
passed ten checks, including seven from txn and one repeated tree
trace. The two suites contain 165 distinct checks. A separate native
diagnostic replay entered all 344 functions in the 15 implementation
files. The function list is in oracle/reach.tsv.

A seeded native run compared 1,000,000 valid text inputs and 1,000,117
scan steps, exercised a heap growth retry and rejected 62,500 invalid
UTF-8 inputs. The separate adapter comparison matched ten panic
payloads and rejected 57 individual K bypasses plus a combined bypass.

The stock release suites passed all 112 exact-layout and 67
exact-layout-flex cases, including normally ignored tests. The Rust
build warns about unused helpers and imports and mutable references
to temporary budgets.

The full repository archive at e97040390 ran under Linux x86-64 on
compiler 2f0700f0 and Rust 1.100.1 against Exact3 fa6a2bcc. The build
passed with RUST_TREE, EXACT3_BASE and LANE_ROOT unset. With RUST_TREE
restored, the full gate used a fresh target directory. The before and
after manifests matched across all 30,220 archive files. The macOS
arm64 run remains unverified. The first archive run at d60235e72
caught a duplicate mutation search string. See research.md for the
failure, correction and earlier failures. The K sources did not change
between those two archives.

All 26 hand-seeded mutations were rejected. A separate kmutate run
sampled one fault per production file. All 15 were refused, with no
timeouts. This sample covers a small fraction of possible mutations.
See oracle/audit.tsv for each changed expression.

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
