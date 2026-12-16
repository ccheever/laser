# Contract lowering sources · third audit

All eight assigned files are complete at rung 3. Their 1,826 Rust
lines each count once across the Exact3 ledgers. No partial or
untouched files remain. No group blocker remains.

| Highest rung | Files | Rust lines |
| --- | ---: | ---: |
| 0 | 0 | 0 |
| 1 | 0 | 0 |
| 2 | 0 | 0 |
| 3 | 8 | 1,826 |
| 4 | 0 | 0 |

## F1

All four non-equivalent changes survived the previous vectors and
failed with the new ones. I added eleven Rust selection cases for
owner presence, served arity and the exact schema prefix, plus twelve
header cases covering the ASCII boundaries. The native generator
also caught R3 with the previous fixed vectors. I left the production
implementation unchanged. [AUDIT-RESPONSE.md](AUDIT-RESPONSE.md)
maps the findings to the failing tests.

## Verification

I ran the K-only and full checks in a fresh git archive of 3acbc4a5c0
on Linux x86-64 with compiler 3214567e, Exact3 fa6a2bcc and rustc
1.100.1. The checks use the lane's external build caches. The reviewer
ran the previous group revision on macOS arm64 with compiler 91ed8193. The
full hashes, commands and measured counts are in [evidence.json](evidence.json).

* With RUST_TREE unset, the native and WebAssembly builds passed.
  Lean approved 1,791 of 2,958 sites. The remaining 1,167 keep runtime
  checks. All nine base files match snapshot 007 byte for byte.
* The 825 Rust vectors matched in 103 tests on optimized native,
  ASan/UBSan and Pilot. All 103 Wasm exports passed under Node. The
  Rust differential checked one million generated inputs per entry
  for eight entries, 65,536 paging pairs, all 38 request reasons and
  20 multiple-error orders.
* All 20 deliberate mutations failed tests, including the four new
  controls. The other seven mutations from this review also failed
  under Pilot in a separate run.
* The default Cargo suites passed 205 contract-lower and 177
  exact-engine-origin tests. The 19 supplemental probes passed against
  both implementations. Eight refusal IDs, messages and spans matched.
  Each of 34 host entries ran and each bypass caused a named Rust test
  to fail.
* I ran all five ignored tests separately from the same binaries.
  The three operand-limit tests, the 200-session model and the single
  origin session with seed 1162 passed. All 20 lower and 42 origin
  test files match the reference bytes.
* The three changed replay suites triggered fresh samples for request,
  request_messages and module_sources. On 3214567e, 118 of 120
  mutations failed tests, two were equivalent and none timed out.
  The nine unchanged suites retain their 91ed8193 results, with 357
  rejected and three equivalent. Of 480 total mutations, 475 failed
  tests. [The survivor ledger](mutation-survivors.tsv) explains each
  equivalent change.
* The 60,626-file archive manifests matched before and after the
  checks, including SHA-256 digests, sizes and modification times.
  The repository checks passed.

## Limits and lead integration

The bridge borrows expression, checked type, scope, origin, view
extension and Plan services from the surrounding lowerer. The caller
provides checked type display and Debug strings. K owns the group
decisions and diagnostics. The generated bindings use u32 lengths.
Inputs over 4 GiB are outside this comparison and could trap in the
adapter. Separate module insertion and package conflict checks can
still take quadratic time in the number of declarations.

At e8e8008207, the parent join stops on an unreviewed color dependency
and then a duplicate design helper. In scratch only, adding six matching
alias records and qualifying the private helper allowed the 515-file
assembly to verify 30,392 of 47,514 sites. [NOTES.md](NOTES.md)
describes the edits for the lead. [BLOCKERS.md](BLOCKERS.md) records
the errors and past compiler friction. The parent assembly remains
outside the eight-file result.

## Measurements

The pointer benchmark accepted 150,000 of 250,000 inputs per batch.
[Nine paired samples](oracle/bench.txt) gave median times of 2.06 ms
for Rust and 14.25 ms for K, with 10,752 KiB process peak RSS across
both implementations. The 16,000-key rewrite took 9.39 ms ascending
and 64.49 ms descending in K, against 5.03 ms and 3.53 ms in Rust.
The shared-host measurements support retaining the shipping Rust
implementation.
