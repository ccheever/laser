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

* style.rs uses shared/tree.lsrk for slot issuance, generation reuse and
  the free list. The Rust job still materializes borrowed styles and
  node values and runs high-level insertion, anonymous style construction
  and structural changes. Full nested calc and grid references need
  stable cross-group storage. The slot directory and LaStyleHold require
  paging beyond the current u32 spans. Raw lengths and scan offsets use
  u64. An oversized snapshot retains its full Rust text view.
* style/undo.rs imports LaFieldSave and LaRemovedSave from
  shared/fields.lsrk. K now owns the saved epochs, limit, refusal handle,
  leaf membership, style blocks and removed scalar row. K also owns
  child progress, the parent epoch and each restored ordinal. It uses
  shared/leaves.lsrk to direct source transfer and retirement. Rust
  still supplies typed styles, child and bitmap views and measurement
  callbacks. Rust assembles the ancestor walks, classifies shared
  style changes and coordinates the outer journal. AncestorUndo is
  open in SEAMS.tsv. See NOTES.md for the requested fields.
* style/state.rs writes keys, counts, pointers, dependency and keyword
  values, refusals and escaped text in K. Only BoxStyle and
  TextStyle still require nested Rust Debug and floating point output.

## Verification

The clean Linux x86-64 check used compiler 3214567e, Rust 1.100.1 and
Exact3 fa6a2bcc. The release builds ran without RUST_TREE, LANE_ROOT
or EXACT3_BASE. Both native64 and wasm32 passed Lean with 3,009 of
4,953 approved and 1,944 residual. The group checked all vendored
inputs against snapshot 007. The Python scripts parse as Python 3.9.

The reviewer’s M4 and M6 were rejected in separately linked adapter
builds. See AUDIT-RESPONSE.md for the two witnesses, the 4 GiB length
fix and the Darwin workaround. The Apple SDK remains unverified.

The parent API `./check.sh build` passed on the same pin. Both
targets certified 7,850 of 13,843 sites with 5,993 residual. Joined
Wasm used zero imports. All 66,112 products and the accepted-root
replay passed. The combined source SHA-256 was
`d4c31b3e5ce32d29fe25d6368cf8e95aca4177568568b44b4b2b4204660886ce`.
The published modules certified 2,606 of 3,994 sites per target.
The shared gate passed 66 tests and 822 stock page operations and
rejected all 18 injected faults, including the skipped orphan step.
The tree library imports the published modules. The single-body parent
join still selects portable.lsrk. See BLOCKERS.md and NOTES.md.

The separate kmutate sweep refused 42 of 44 sampled changes across
22 files. All eight final samples on the four edited K files were
refused. The new tests cover the invalid header, stale key, field
limits and block retirement missed on the first attempt. The two
equivalent changes are documented in
mutation-survivors.tsv. The sweep returns nonzero for the two
survivors. Each sample has its compiler in oracle/audit.tsv.
The repository gate passed 22 budget tests, issue validation and 2,305
references across 337 design documents.

The clean check used a git archive of 1a472fe931. After the K-only
build, the full comparison ran with RUST_TREE restored. Both commands
left all 63,230 source files unchanged. Harvested answers matched the
committed file byte for byte. The measured compiler SHA-256 matches
evidence.json. The two test files each ran separately. Both reported
complete on native-o3, native-asan-ubsan and Pilot with no failures.

| Check | Result |
|---|---|
| Main replay | 172 passed, including 136 harvested vectors |
| Limits | 29 passed, including nine transaction cases and one repeat |
| Function entry in direct replay | 389 production and 24 adapter, none absent |
| Stock Cargo release suites including ignored cases | 112 exact-layout and 67 exact-layout-flex passed |
| Integrated omissions refused | 34 methods and 73 binding checks including the combined bypass |
| Journal trace | 12 commit and rollback cases matched, six corrupted answers refused |
| Directed K mutations refused | 36 of 36 |
| Generated text | 1,000,000 valid, 1,000,117 scan steps, 62,500 invalid UTF-8 refused |
| Bitmap decisions | 200,000 compared |
| Order | Eight traces per target |
| Unicode | 2,224,128 case mappings and 1,112,064 debug scalars |
| Boundaries | 12 wide length checks, 17 refusal formats, 20 rollback poll traces and 10 panic messages |

An intermediate parent build failed at oracle/seams.py:143 when
the independent reference loops moved out of undo.lsrk. The reference
pair is back in that file. The group build uses journal.lsrk for the
published implementation. The clean group and parent results above
include that fix. See research.md for the failure and the separate
earlier fixes to refusal formatting and rollback after insertion.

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
style hold. A linked removal needs 68 + 5*n words for n children plus
typed views. The packed tree keeps the existing child list and saves
56 + 4*n words. See research.md for setup costs and remaining limits.
