# Navigation lane report

The 18 assigned paths are all Rust tests or test helpers. The group is
blocked below rung 3. Only the three extraction helpers in
navigation/applier_helpers.rs replay every original input. The remaining
files have partial experiments listed in coverage.csv and receive no
file credit. No production Rust source belongs to this lane.

| Highest rung | Files | Rust lines |
|---|---:|---:|
| 0 untouched | 17 | 5,174 |
| 1 | 0 | 0 |
| 2 replayed | 1 | 49 |
| 3 | 0 | 0 |
| 4 | 0 | 0 |
| Total | 18 | 5,223 |

## Audit steps

1. The integration merge was current. Update 7 and the running compiler
   agree on 3214567e. Rust reported 1.100.1. SILENT-FINDINGS.md has no
   entry for this group. Its code contains no f32 arithmetic.
2. The checker uses environment-supplied tools and scratch output.
   A full git archive of 8615de2990 passed on macOS arm64. All 76,913
   file paths, modes and contents had the same combined digest before
   and after the check, benchmark and Rust-free replay. Linux x86-64
   remains unverified.
3. The K-only replay consumes committed vectors and uses no Rust tree.
4. The five linked selection functions and three Swift differential
   helpers have individual bypass controls. No row claims rung 3.
5. Every assigned path occurs once across the port. Newline counts
   agree with wc -l. The helper row stays replayed at rung 2.
6. All 7,000,000 native comparisons matched, including panic text.
   The checker also exercised 1,280 single-byte cases and 30 floating-point
   frames. Oversized spans use checked conversion. The largest
   generated text part is 65,536 bytes.
7. Each implementation file gained a fixed boundary test. The five
   refreshed sweeps used the fast stage, 40 edits each and two jobs.

## Results

* The K group built with 147 Lean approvals and 91 residual sites.
  The lead join built 506 sources with 16,726 approvals and 9,553
  residual sites. The inventory matched 274 files and 117,666 lines.
* All 514 checks passed under optimized native, ASan/UBSan, Pilot and
  Wasm. These comprise 496 Rust vectors, 17 local guards and one
  vendored test. The 41 route traces compare 171 states. The portable
  build had 2,704 approvals and 513 residual sites.
* All seven freshly seeded errors were detected. The separate 200-edit
  sample rejected 192, with eight equivalent survivors documented in
  mutation-survivors.tsv. See research.md for intermediate failures.
* Both stock and linked runs passed 13 tests with 51 ignored across the
  three tool binaries and 128 with 77 ignored in exact-macos. The tool
  binaries include another group's one active and 16 ignored cases.
  Five selection functions recorded 14 tool and 4,609 dependent calls.
  The checker detected all five individual bypasses. This only covers
  the selection slice. It does not establish package-wide integration.
* A separate replay with RUST_TREE unset passed all 514 checks on
  three arms. The repository gate passed all four parts, including 22
  cap tests and 2,475 references checked.
* Across nine paired samples, median time per 1,048,576 RGB comparisons
  was 1.227 ms in Rust and 3.468 ms through K. Shared peak RSS was
  1,638,400 bytes. Raw results are in oracle/baseline.json.

## Blockers and next steps

1. The lead excludes a live simulator. Of the 47 assigned cases, 12
   run normally and 34 ignored cases need real UIKit, screenshot,
   lease or resident observations. The wake helper also needs the
   fields group's live editor records. No device was acquired.
2. The products provider is missing at 31a620780c. One more ignored
   case requires development and release iOS SDK products. Device
   tests also need a product and the resident test needs a socket host.
3. The windows provider is missing. The isolated policy trial replays
   39 plans and consumes two Rust queries. It cannot replace the
   integrated plan projection. The provider request is in NOTES.md.

Once the providers and an authorized target exist, replace the policy
trial, replay product failures and observations, then repeat integration
through the actual navigation paths. No new compiler limit was found.
