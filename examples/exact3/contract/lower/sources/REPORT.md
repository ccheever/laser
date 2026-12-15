# Contract lowering sources

All 8 assigned source files reached rung 3, covering 1,826 Rust
lines. Rungs 0, 1, 2 and 4 have zero rows at their highest attained rung.
No Rust test file is assigned here. No group blocker remains.

## Independent audit preparation

1. Compiler `2f0700f0` and `rustc 1.100.1 (20ddd0171 2026-11-25)` passed the full run. Lean approved 1,776 of 2,935 sites. The remaining 1,159 retain runtime checks. No silent wrong-result finding applied here.
2. On Linux x86-64, both commands passed in a clean `git archive` of `1c0c346a2`. The manifests of 30,221 files matched before and after, including contents, sizes and modification times. macOS arm64 was unavailable.
3. `./check.sh k` built native and Wasm from committed K with `RUST_TREE` unset.
4. The unchanged default suites passed 205 contract-lower and 177 exact-engine-origin tests. The 13 additional probes passed against both libraries. All 33 host entries ran. Seeded early returns failed 23 test invocations directly and the other 10 missed mandatory post-call traces.
5. The group table has 8 unique source rows counted with `wc -l`. Evidence uses the compiler environment pin, actual binary hash and `rustc --version`. The lead owns the duplicate parent rows.
6. All 771 Rust vectors matched in 97 tests on optimized native, sanitizer and Pilot. All 97 Wasm tests passed. The native generator compared 8,000,000 cases across eight entries. Request checks covered 38 reasons and 20 distinct multiple-error orders. Six supplemental refusal probes matched IDs, text and spans.
7. All 12 CLI mutations failed a test. Across 12 implementation files kmutate seeded 480 changes, rejected 474 and left 6 equivalent changes documented in mutation-survivors.tsv. No timeout or unexplained survivor remains.

## Integration and limits

The default suites ignored 3 and 2 tests. I ran all five separately
using the test executables from the first archive with the same K library
and adapter. All passed, including the origin replay with seed 1162 and
the 200-session model. The two test trees matched the reference byte for
byte across 20 and 42 files respectively before adding the extra target.

The group owns admission, lookup, JSON edits, expression graph checks,
schedule and resource operations, tool checks and diagnostics. The
adapter borrows the other groups' Rust expression, type, scope, origin,
extension and Plan services. This report covers only the assigned group.
See NOTES.md and BLOCKERS.md for the aggregate dependency and coverage
issues, and research.md for failure history. Repository checks passed.

## Measurement

The pointer baseline accepted 150,000 of 250,000 in each of nine
pairs. Median Rust time was 1.39 ms and K time was 20.59 ms. The
process peak was 10,752 KiB under the Python launcher. The first
time-based measurement was 1,536 KiB. These process totals include
both implementations. Keep shipping Rust.
