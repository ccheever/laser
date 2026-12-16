# Contract lowering vocabulary

Branch lane/contract-lower-g-vocabulary.

All six assigned files have rung 3 evidence for the behavior in
coverage.csv. Rungs 0, 1, 2 and 4 have zero rows. The only complete
row is part_colors.rs (80 lines). Five partial files account for 2,075 of
the 2,155 assigned Rust lines. This counts whole files, including work
already in K. No status or rung was raised.

Exact3 fa6a2bcc, Laser 3214567e and rustc 1.100.1 (20ddd0171 2026-11-25).
See evidence.json for the host, pins, commands and complete results.
The full check ran in a scratch copy. The checkout produced the
same K source, module and vector hashes. The standalone K build also
passed with RUST_TREE unset. These checks cover the vocabulary group.
The parent join was assembled without compiling the full crate.

## What moved

* dataset.rs now passes raw binary64 bits into K for Display rendering
  and borrows spelling offsets. cl_dataset_commit publishes the ordered
  batch through cl_admit_bindings after code validation. The Rust overlay
  lends actual assembled bytes, reads the result from a private Plan
  builder and attaches the projected row. The live job retains its own
  pool. The two paths must never append the same range twice.
* vocab.rs uses K tag and style ordinals and verifies descriptor bytes
  before projecting typed Rust borrows. Four Rust name caches and the
  shorthand HashMap are gone. The K search locates static style slices.
  The corpus compares complete typed tags and attributes.

## Verification

* The pre-edit run passed 123 native groups and 118 Wasm groups,
  374 application lines, 5 build and 50 runtime skips
  and both Cargo suites. The new run below includes the merged syntax visitor.
* Lean approved 4,181 of 6,357 production sites and 6,575 of
  8,795 Wasm sites. The other sites retain runtime checks.
* 1,935 pinned vectors, 7 generated declarations, 127 groups on
  optimized native, ASan/UBSan and Pilot, and 122 exported Wasm tests passed.
* 14,000,000 generated comparisons across 14 readers matched, including
  9,976 scanner refusals. The numeric sample covers both zeros,
  infinities, NaN, a subnormal and the full finite magnitude range.
* 9 deliberate edits caused 18 failing test groups. The focused
  kmutate sample rejected 38 of 40 changes. The two equivalent
  formatter edits are explained in mutation-survivors.tsv. No timeout.
  The historical four-file sample on 3214567e remains in oracle/mutations.tsv.
* 379 lines matched the unmodified application corpus. All 5
  build and 57 runtime entries were observed. Both the 62 skips
  and the 62 calls with discarded returns and edits changed the result
  or failed. These probes perturb the ABI. They do not rebuild a fresh
  Rust fallback implementation for each individual entry.
* contract-lower passed 205 tests with 3 ignored and 0 failures.
* exact-core-eval passed 25 tests with 0 ignored and 0 failures.
* Seven matched word runs had medians of 95,148,292 ns for Rust
  and 39,216,250 ns for K, combined peak RSS 1,949,696 bytes.
  Load varied. The word comparison does not measure Plan publication.

## Open dependencies

* dataset.rs needs the active expression assembler, key and code
  interning, shadow colors and the final node and origin writer.
* vocab.rs needs native module admission, lint providers and Rust's
  static borrows for schema strings and the typed attribute slice.
* build.rs uses the pinned schema image. Cargo file access, Rust
  declaration rendering and replacement-schema failures remain in Rust.
* editor_grammar.rs needs the entry job's parse, type, analysis and
  lower_all handles, error rendering and the serde_json::Value bridge.
* style_hosts.rs needs class-expanded attributes and shipped target
  descriptions in the active generation.

NOTES.md describes the interfaces. The lane BLOCKERS.md and repro/
record host and borrow boundaries. None is a new compiler regression.

## Next step

Connect cl_dataset_commit to the expression and node owners in a
single live Plan build. Exercise it with both an earlier binding and
a dataset argument. Keep the standalone overlay out of that path.

## Check history

Cargo warned about the unused serde_json build dependency on the
scratch manifest. The pinned manifest and three full-width operand
test ignores are unchanged. Earlier adapter runs failed with
“error[E0463]: can't find crate for cl_ffi” before the scratch build
linked the binding library directly. See research.md for prior misses.

The first focused Wasm test saw a detached JS view after memory growth.
Reloading the view passed on the same binary. A malformed row originally
had two reasons to refuse. The isolated vector raised the sampled
refusals from 37 to 38. The first descriptor smoke trial omitted
RUST_TREE and failed with NotPresent. Supplying the pinned tree fixed it.
An intermediate differential run was stopped at parity after the shared
syntax visitor changed. The full run restarted with the revised visitor.
The repository npm gate timed out with ETIMEDOUT and
“5 check(s) failed in 61.59s.” The gate reported the following failures.

    budgets: spawnSync node ETIMEDOUT
    caps tests: spawnSync node ETIMEDOUT
    issues: spawnSync node ETIMEDOUT
    LLP references and metadata: spawnSync python3 ETIMEDOUT
    Gate exceeded its 60-second budget.

All four commands passed separately, including 7 budget categories,
22 caps tests, issue format and LLP reference validation (337 documents, 2,475 references).
