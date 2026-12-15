# Contract lowering sources

All eight assigned Rust files reached rung 3, covering 1,826 lines.
No shared Rust test file is assigned here. Each path occurs once across
the Exact3 coverage ledgers. No group blocker remains.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 8 | 1,826 |
| 4 | 0 | 0 |

## Verification

I ran both checks from a fresh git archive of 9db634396 on Linux x86-64.
The 49,094-file manifests matched after the run, including SHA-256 digests,
sizes and modification times. The archive used the existing build caches.
Compiler 91ed8193, Exact3 fa6a2bcc and rustc 1.100.1 were selected by
the environment. The full hashes and measured counts are in evidence.json.

* The K-only check built native and Wasm with RUST_TREE unset. Lean
  approved 1,788 of 2,958 sites. The remaining 1,170 retain runtime checks.
  All nine base inputs match snapshot 006.
* The 802 Rust vectors matched in 101 three-arm tests on optimized native,
  ASan/UBSan and Pilot. All 101 Wasm exports passed under Node. The native
  differential compared one million generated cases on each of eight
  entries and all 65,536 encoded paging byte pairs. The request comparison
  covered all 38 reasons and 20 multiple-error orders.
* The unchanged default Cargo suites passed 205 contract-lower tests
  and 177 exact-engine-origin tests. The 19 supplemental probes passed
  against both implementations and matched eight refusal IDs, messages
  and spans. All 34 host calls ran. Returning early from each one in
  turn caused a named Rust test to fail.
* All 16 CLI faults failed tests. The check executed kmutate on every
  implementation file. It rejected 475 of 480 changes with zero timeouts.
  The five equivalent changes have individual explanations. Both reviews'
  mutations were also replayed under Pilot. Only the redundant guard M8
  survived. See AUDIT-RESPONSE.md and mutation-survivors.tsv.
* The default commands ignore three lower and two origin cases. I ran
  all five separately on the same production library and adapter in the
  first 006 archive. All passed, including the 200-session model and
  the origin replay with seed 1162. I compared 20 lower and 42 origin
  test files byte for byte with the reference. The only extra file was
  the supplemental target. The repository checks passed.

## Audit history and remaining limits

The stale JSON reader failed all seven malformed escape cases. The new
reader rejects them. The first 006 archive hit a Wasm Lean cutpoint
failure in the four-case scheme test. Spelling out the same four cases
fixed it. BLOCKERS.md and research.md preserve the error and reproducer.
The release builds disable Cargo LTO as in the earlier reviewer's successful
macOS run. I could only rerun Linux locally.

The lead's 283-file join verified 15,376 of 24,667 sites. This report
covers the sources group. Its bridge borrows the surrounding expression,
checked type, scope, origin, view extension and Plan services. The
group owns request admission, name lookup, module edits, expression
graph decisions, schedules, resource operations, tool checks and
diagnostics. The caller supplies checked type display and Debug strings.

## Measurements

The pointer benchmark accepted 150,000 of 250,000 inputs per batch.
Nine paired samples gave median times of 1.57 ms for Rust and 19.11 ms
for K, with 10,752 KiB process peak RSS across both implementations.
In the archive run the 16,000-key rewrite took 8.88 ms ascending and
70.91 ms descending in K. See AUDIT-RESPONSE.md for the full series.
Separate module declaration insertion and package conflict checks can
still take quadratic time in the number of declarations. The shared-host
measurements support retaining the shipping Rust implementation.
