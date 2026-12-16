# Layout API tree

The nine owned files account for 4,842 Rust lines by wc -l. Each path
occurs once across the port. No row was raised in this round.

| Highest rung | Files | Rust lines | Scope |
|---|---:|---:|---|
| 1 | 0 | 0 | |
| 2 | 4 | 2,997 | style.rs, style/state.rs, style/undo.rs and all 12 cases in style/tests.rs |
| 3 | 5 | 1,845 | job_tree.rs, style/admission.rs, style/children.rs, style/order.rs and style/tree.rs |
| 4 | 0 | 0 | |

Rung 2 comprises 2,462 partial implementation lines and 535 replayed
test lines. The release overlay preserves all original test bodies.

## Ownership and blockers

* style.rs now uses LaCalculationStore for linear insertion, comparison
  installation, interning, resolution and one-row rollback. K pages
  slot access and writes every byte of StoredText. Rust supplies
  borrowed expression and nested style views and still coordinates
  high-level insertion, lazy anonymous storage and structural
  changes. Calculation rows and the style heap still have u32 word
  spans. An oversized snapshot retains its u64 page ticket separately.
* style/undo.rs now uses shared node tickets and source depth checks
  alongside LaFieldSave and LaRemovedSave. K owns paged withdrawal,
  child progress, rewind and slot restore. It resumes dependency and
  keyword work with the shared ancestor owner. Rust owns the enclosing
  journal stack, typed views and measurement callbacks, assembles
  bitmap and refusal walks and classifies shared style changes. Wide
  child journals need a page interface for the rewind data.
* style/state.rs uses the shared writer for 40 box and 16 text fields.
  K formats scalar and supported nested values. For unsupported fields
  the adapter supplies individual Debug values. These include grids,
  columns, shared properties, some lengths and arbitrary floats.

## Current audit checkpoint

The packed NaN case, insertion threshold and append faults now fail
directly. The child cursor uses one frame at a time and K chooses the
anonymous style fields. The new sweeps and the clean build are in
progress. The previous run below remains the last completed gate.

## Verification

The clean Linux x86-64 check used compiler 3214567e, Rust 1.100.1 and
Exact3 fa6a2bcc. The release builds ran without RUST_TREE, LANE_ROOT
or EXACT3_BASE. Both native64 and wasm32 passed Lean with 3,501 of
5,604 approved and 2,103 residual. The group checked all vendored
inputs against snapshot 007.

The earlier review’s M4 and M6 were rejected in separately linked
adapter builds. See AUDIT-RESPONSE.md for the two witnesses, the 4 GiB length
fix and the Darwin workaround. The Apple SDK remains unverified.

The separate parent API command `./check.sh build` failed. Its first
error named two unresolved removal helpers. Moving their declarations
into provider.lsrk fixed both. The parent now stops at
`oracle/groups.py:121` on `assert file!="fields.lsrk"`. It uses
the same filename for generated records and the published field
service. See NOTES.md for the change requested from the lead.

The separate kmutate sweep rejected all 12 samples on the six edited
production files. The cumulative ledger has 50 rejections among 52
samples on 26 files. See oracle/audit.tsv for each change and compiler
pin and mutation-survivors.tsv for the two earlier equivalent cases.
The repository gate passed 22 budget tests, issue validation and 2,371
references across 337 design documents.

The clean check used the layout API and base snapshots from a git
archive of fea82fd4dc. After the K-only build, the full comparison
ran with RUST_TREE restored. Both commands left all 1,157 archived
source files unchanged. Harvested answers matched the committed file byte for
byte. Both K suites ran on native-o3, native-asan-ubsan and Pilot.

| Check | Result |
|---|---|
| Main replay | 181 passed, including 136 harvested vectors |
| Limits | 29 passed, including nine transaction cases and one repeat |
| Function entry in direct replay | 414 production and 24 adapter, none absent |
| Stock Cargo release suites including ignored cases | 112 exact-layout and 67 exact-layout-flex passed |
| Integrated omissions refused | 34 methods and 86 binding checks including the combined bypass |
| Journal trace | 12 commit and rollback cases matched, 16 corrupted answers refused |
| Directed K mutations refused | 36 of 36 |
| Generated text | 1,015,772 valid, 1,000,000 nonempty paged, 1,015,889 scan steps, 63,486 invalid UTF-8 refused |
| Bitmap decisions | 200,000 compared |
| Order | Eight traces per target |
| Unicode | 2,224,128 case mappings and 1,112,064 debug scalars |
| Boundaries | 12 wide length checks, 17 refusal formats, 20 rollback poll traces and 10 panic messages |

The first freestanding adapter compile with the new owners lacked
LASER_WASM_STORAGE. A subsequent paid_by_use run detected two leaf symbol matches in
no_leaf. The fix keeps the callback view in the optional provider.
See research.md for those results, the projected free-list fix,
the initial mutation survivors and the repeat runs.

## Baseline

Nine samples from 1a472fe931 of 2,000 rendered-text calls over
16,386 bytes gave medians of 66.436 ms in Rust, 114.151 ms in K
and 62.979 ms in the second Rust control. The K median was slower.
The control varied from 44.27 to 100.93 ms on this shared machine.
The Rust call includes tree dispatch. See oracle/samples-1a472fe931.csv.
Neither scan allocates per call by inspection. The integrated scan uses
nine words and borrows up to 16 KiB per page.

The K directory needs a 24-word header and 56 u64 words per provisioned
slot. The linked field ticket uses 16 words including the nine-word
style hold, plus a 12-word journal extension. A linked removal needs
68 + 5*n words for n children plus typed views. The packed tree keeps the existing child list and saves
56 + 4*n words. See research.md for setup costs and remaining limits.
