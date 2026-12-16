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
* style/undo.rs now transfers removed rows and uses shared/styles.lsrk
  to retain, exchange and release immutable blocks. The K leaf journal
  uses shared/leaves.lsrk for source actions and tracks depth. Rust lends
  typed views and dynamic measurement callbacks and still coordinates
  the outer journal and shared style classification. The combined
  transaction codec needs original ticket identity and depth. See NOTES.md.
* style/state.rs writes keys, counts, pointers, dependency and keyword
  values, refusals and escaped text in K. Only BoxStyle and
  TextStyle still require nested Rust Debug and floating point output.

## Verification

The clean Linux x86-64 check used compiler 3214567e, Rust 1.100.1 and
Exact3 fa6a2bcc. The release builds ran without RUST_TREE, LANE_ROOT
or EXACT3_BASE. Both native64 and wasm32 passed Lean with 2,918 of
4,802 approved and 1,884 residual. The group checked all vendored
inputs against snapshot 007. The Python scripts parse as Python 3.9.

The reviewer’s M4 and M6 were rejected in separately linked adapter
builds. See AUDIT-RESPONSE.md for the two witnesses, the 4 GiB length
fix and the Darwin workaround. The Apple SDK remains unverified.

The parent API command stopped at "update the recorded compiler pin"
with its older pin 335a4d45. Its
combined build routine ran separately on 3214567e. Both targets built
with 7,839 of 13,808 sites approved, 5,969 residual. Joined Wasm used
zero imports. The 66,112 Wasm products and accepted-root replay passed.
The combined source SHA-256 was
`e1295c82adc5651253bbe8582f1079b071192a64204922afdd75167e5134088c`.
Published modules certified 2,200 of 3,452 sites on each target.
The shared checks passed 51 tests and 822 page operations.
The tree library imports the published modules. The single-body parent
join still selects portable.lsrk. See BLOCKERS.md and NOTES.md.

The separate kmutate sweep refused 40 of 42 sampled changes across
21 files. Each behavioral survivor was refused on resampling after a
regression test. The two equivalent changes are documented in
mutation-survivors.tsv. The sweep returns nonzero for the two survivors. Each sample has
its compiler in oracle/audit.tsv.
The repository gate passed 22 budget tests, issue validation and 2,288
references across 337 design documents.

The clean check used a git archive of acdaf7b59b. After the K-only
build, the full comparison ran with RUST_TREE restored. Both commands
left all 60,640 source files unchanged. Harvested answers matched the
committed file byte for byte. The measured compiler SHA-256 matches
evidence.json. The two test files each ran separately. Both reported
complete on native-o3, native-asan-ubsan and Pilot with no failures.

| Check | Result |
|---|---|
| Main replay | 170 passed, including 136 harvested vectors |
| Limits | 29 passed, including nine transaction cases and one repeat |
| Function entry in direct replay | 379 production and 24 adapter, none absent |
| Stock Cargo release suites including ignored cases | 112 exact-layout and 67 exact-layout-flex passed |
| Integrated omissions refused | 34 methods and 71 binding checks including the combined bypass |
| Directed K mutations refused | 32 of 32 |
| Generated text | 1,000,000 valid, 1,000,117 scan steps, 62,500 invalid UTF-8 refused |
| Bitmap decisions | 200,000 compared |
| Order | Eight traces per target |
| Unicode | 2,224,128 case mappings and 1,112,064 debug scalars |
| Boundaries | 12 wide length checks, 17 refusal formats, 20 rollback poll traces and 10 panic messages |

The first integrated run of the new formatter failed on a private
UnsupportedSpace value. The next run caught a stale epoch when an
insertion followed a style snapshot. Both original tests and the
reduced witnesses pass at acdaf7b59b. See research.md for the errors
and corrections. The Apple linker change still needs a Darwin run.

## Baseline

Nine samples of 2,000 rendered-text calls over 16,386 bytes gave
medians of 16.395 ms in Rust, 19.416 ms in K and 17.360 ms in the
second Rust control. The Rust call includes tree dispatch. Load varied
across the samples in oracle/samples-acdaf7b59b.csv. Neither scan
allocates per call by inspection. The integrated scan uses nine words
and borrows up to 16 KiB per page. The K directory needs a 24-word
header and 56 u64 words per provisioned slot, in addition to the host
views. A style ticket uses nine words. See research.md for the storage
model and earlier samples.
