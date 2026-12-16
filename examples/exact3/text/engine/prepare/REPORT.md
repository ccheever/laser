# Paragraph preparation lane

All four assigned files reached rung 3 for the behavior in coverage.csv.
Two source files are partial and two test files are replayed. No source
file is complete. The four files span 1,791 physical lines. The lead's
inventory counts four additional terminal empty entries.

| Highest rung | Source files | Test files |
|---|---:|---:|
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 2 | 2 |
| 4 | 0 | 0 |

The Cargo adapter calls K for the outer poll, cancellation decision,
offers, filters, run projection, glyph advances, trim, prefix arithmetic,
break safety and retained size. Separate K sessions exercise compact
break storage, edit checkpoints, metrics, lease publication, tickets
and retirement. Cargo still uses Rust for that storage and lifetime.

## Checks

* `./check.sh` matched 1,839 main vectors and 56 session vectors.
  All 31 cases passed in each of optimized native, sanitizer, Pilot
  and Wasm. `./check.sh k` passed with the Rust path unavailable.
* Lean reported zero counterexamples for native64 and wasm32. On each
  target the main module had 51 approved and 6 residual checks. The
  session module had 41 approved and 5 residual checks. They overlap.
* Stock and adapted `cargo test --locked --offline` passed 81 engine
  tests with 7 ignored and 3 balance tests with none ignored. Generated
  checks compared 1,048,576 spans and 1,048,576 glyph updates. All 24
  runtime entries were observed. All 24 bypass controls retained stock
  results while detecting the missing native return.
* K rejected 34 of 34 targeted faults and 315 of 320 sampled mutations.
  The five survivors are equivalent on the valid inputs described in
  mutation-survivors.tsv. The table sample rejected all 40 mutations
  after the rollback test was added.
* The combined source from `../oracle/groups.py` built in release mode
  with Lean on both targets. See joined.json for the 1,516-symbol
  manifest and hash. Lean approved 1,749 of 2,824 checks with 1,075
  residual and zero counterexamples. Only the group adapter was tested
  in Cargo. The combined builds check linkage across groups.

## Adoption

Keep shipping Rust. Across 21 optimized pairs the median adapted K/Rust
time ratio for 271 paragraphs was 0.977 (95% interval 0.797–1.111).
The result is inconclusive. Filter switching regressed to 2.267 times
Rust (2.259–2.281). Both retained 2,457,061 Rust heap bytes for the
corpus and zero additional bytes for switches. Transient K arena memory
and scheduled shaper latency remain unmeasured. See bench.json and
research.md. The lane prohibits independent reviewers.

## Remaining work for integration

1. The pinned generic shaper borrows style and collector data across
   suspension. K rejects stored slice loans (LSR1001) and public
   callback parameters (LSR0105). The host still holds the future and
   enqueues typed Items on drop. Agree on payload storage, request IDs
   and a release adapter. See BLOCKERS.md for minimal reproductions.
2. PreparedRef consumers borrow real Rc-backed tables and the footprint
   test observes core identity. Migrate all holders together before
   replacing the Rust tables with the session stores. See NOTES.md.
3. Selection and itemization still need te_settings_admit,
   te_itemize_steps and te_isolated_steps. Link those with the existing
   bidi and CSS owners, rerun the integrated tests and profile the
   complete path before reconsidering adoption.

## Repository checks

The first `npm run check` passed all seven budget categories, 22 of 22
caps tests and issue format. It then reported the following failure.

    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.
    2 check(s) failed in 60.01s.

Standalone `python3 ref-check` passed with 337 LLP documents, 2,475
references in 74,445 files, zero errors and zero unchecked.
The unchanged `npm run check` passed on retry in 37.83 seconds.

## Update 7 follow-up on prepare.rs

The rerun at 3214567e passed before editing. K now owns the batched
width and trim scan and pending space ranges. The full check passed
1,923 vectors and 34 tests per build. Lean approved 72 sites with 11
residual in the main library on each target. The batch sweep rejected
38 of 40 edits. Both survivors are documented. All 24 bypasses and
24 changed native results were detected. All 66 floating cases matched.
The release corpus ratio was 1.063 and filter switching took 2.262
times Rust. The generic shaper dependency covers 262 lines. See
BLOCKERS.md for the exact span list. The prepared.rs follow-up remains.
