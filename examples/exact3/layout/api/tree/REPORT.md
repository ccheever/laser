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
  columns, shared properties, some lengths and arbitrary floats. The state
  formatter's u32 slot count excludes a full 2^32-slot directory.

## Independent review

The packed tree reports invalid length for a NaN and prioritizes a
writing-mode refusal. The new child and parent tests reject M7. M4
fails directly on a 127-child insertion. The bitmap comparison now
passes the actual sibling count on appends and checks every poll.
K selects anonymous style fields. A wide top-frame loan separates
the raw text marker from the valid index 0xffffffff. The 19 additional
cursor traces compared 95 steps with Rust using synthetic positions.
No multi-billion-child allocation was attempted.

The first three sweeps used 65b8b23923. The new frame and style file
used 96634c0052. Of 160 sampled faults, 139 have verified fast-stage
refusals and 15 have isolated failed tests. The six equivalences are in
mutation-survivors.tsv. Five native order traces were stopped after
they stalled. Only the completed isolated failures count for those
five. See AUDIT-RESPONSE.md for the original survivors and follow-up
tests. The 52 historical samples have only compiler pins and do not
contribute to these counts.

## Verification

The clean Linux x86-64 check used compiler 3214567e, Rust 1.100.1 and
Exact3 fa6a2bcc. The release builds ran without RUST_TREE, LANE_ROOT
or EXACT3_BASE. Both native64 and wasm32 passed Lean with 3,530 of
5,634 sites approved and 2,104 residual on each. All vendored base
inputs matched snapshot 007. The reviewer previously reproduced the
earlier revision on Darwin. The new changes ran on Linux only.

The main archive was 920d9be32b. The K-only and full checks left all
1,164 source files unchanged. The harvested answers matched the committed
file byte for byte. The limits stage ran again from 50c069c24b with
the identical main output after the overlap counter was changed to
compare actual test names. Both K suites ran on native-o3,
native-asan-ubsan and Pilot.

The separate parent API command `./check.sh build` still failed on
aa4e82d684 at `oracle/groups.py:121` on `assert file!="fields.lsrk"`.
It reserves the same filename for generated records and the published
field service. See NOTES.md for the change requested from the lead.
The repository gate passed 22 budget tests, issue validation and 2,371
references across 337 design documents.

| Check | Result |
|---|---|
| Main replay | 198 passed, including 136 harvested vectors |
| Limits | 30 passed, including nine transaction cases and two repeats |
| Function entry in direct replay | 417 production and 24 adapter, none absent |
| Stock Cargo release suites including ignored cases | 112 exact-layout and 67 exact-layout-flex passed |
| Integrated omissions refused | 35 methods and 89 binding checks including the combined bypass |
| Journal trace | 12 commit and rollback cases matched, 16 corrupted answers refused |
| Directed K mutations refused | 39 of 39 |
| Generated text | 1,015,772 valid, 1,000,000 nonempty paged, 1,015,889 scan steps, 63,486 invalid UTF-8 refused |
| Bitmap state | 500,000 generated, 24 boundary and 52 append cases over 680,331 polls |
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
