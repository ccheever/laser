# Layout API tree

The tree group covers nine Rust files and 4,842 lines by wc -l.
The sparse insertion and rollback fixes passed the release suites.
See AUDIT-RESPONSE.md for both reviews, coverage.csv for each row and
BLOCKERS.md for the remaining work. Each source path occurs once across
the port.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 1 | 0 | 0 | |
| 2 | 4 | 2,997 | style.rs, style/state.rs, style/undo.rs and all 12 cases in style/tests.rs |
| 3 | 5 | 1,845 | job_tree.rs, style/admission.rs, style/children.rs, style/order.rs and style/tree.rs |
| 4 | 0 | 0 | |

Rung 2 comprises 2,462 partial implementation lines and 535 replayed
test lines. The gate preserves the original bodies of all 25 inline
and standalone Rust tests in scope.

## Ownership and blockers

* style.rs still needs a job owner that preserves borrowed style, child
  and text projections across writes and suspension. K owns a standalone
  slot table, heap and editor. The integrated adapter calls K for text
  writes, versions, limits, dependency deltas, reads and several style
  predicates. K validates ancestor cycles, positions and recycling.
  The adapter still uses Rust slots and Rc payloads for insert, style
  replacement, anonymous style construction and structural mutation.
  The packed K version uses one u32-indexed loan for rows. Of 1,429
  lines, 562 occur in unchanged Rust functions, including wrappers.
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

A fresh archive of a35e4eccc passed on Linux x86-64 with compiler
91ed8193, Rust 1.100.1 and Exact3 fa6a2bcc. The build used no Rust
checkout, LANE_ROOT or EXACT3_BASE. The full command then ran with
RUST_TREE restored. Both commands left all 49,100 archive files
unchanged. The Python scripts parse under Python 3.9 grammar.
The Darwin SDK linker failure remains unverified on this machine.

Standalone native64 and wasm32 Lean each approved 2,714 of 4,527 sites
with 1,813 residual. After the integration merge at 8962c013c1, the
combined build approved 7,513 of 13,120 per target with 5,607 residual.
All four release builds passed. The joined Wasm module had no imports.
The combined build confirmed both text modules match snapshot 006.
The tree check verifies its text, the parent table and five math files.

The main suite passed 161 checks on native-o3, native-asan-ubsan and
Pilot, including 136 generated from Rust. The second suite passed 27
checks including nine from txn and one repeated tree trace. That gives
187 distinct checks. A native diagnostic replay entered all 349 production
and 24 K adapter functions. The two other Rust answer records cover
8,192 and 65,536 children. All eight order traces matched on native
and Wasm.

The seeded text comparison matched 1,000,000 valid inputs, 1,000,117
scan steps and 62,500 invalid UTF-8 refusals. The allocator needed no
growth retries on this workload. The gate compared 200,000 pending
bitmap decisions, 2,224,128 Unicode mappings, all 20 one-credit rollback
traces and ten panic messages. The 29 hand-seeded mutants failed as
intended. The diagnostic adapter rejected 32 per-method omissions and
58 binding bypasses including the combined bypass.

The stock release suites passed all 112 exact-layout and 67
exact-layout-flex cases, including normally ignored tests. Rust warned
about unused imports, variables and helpers. The repository check
passed all 22 budget tests, issue validation and 2,120 references in
310 LLP documents.

The archived kmutate sweep refused 35 of 36 sampled changes across
15 production files and three K adapter files. No fault timed out.
It exited 1 for the equivalent free-list comparison described in
mutation-survivors.tsv. The site-by-site record is in oracle/audit.tsv.
The sample does not cover every possible change.

## Baseline

Nine paired samples of 2,000 calls over 16,386 borrowed bytes gave a
median of 22.39 ms in Rust and 17.89 ms in K. The second Rust control
varied from 18.8 to 35.1 ms. The Rust entry also pays for dynamic tree
reads. No speed conclusion follows. Neither scan allocates per call by
inspection. The K tree uses a 24-word header, 56 u64 words per slot,
213 per shared style and 27 per text style before heap headers.
The heap now splits and coalesces ranges. First-fit search takes linear
time in the number of free blocks. See oracle/samples.csv
for the raw pairs and research.md for the allocation model.
