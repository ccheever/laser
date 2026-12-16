# Contract lower controls

The controls group owns nine Rust source files, 3,279 assigned lines.
All nine are complete at rung 3. No rows remain at rung 0, 1 or 2.
The coverage ledger counts only these files and excludes 2,036 K
implementation lines, test and adapter scaffolding, generated bindings,
dependency snapshots and other groups from the Rust totals.

## Reproduce

From controls, run `bash check.sh` with the pinned tools, scratch cache
and target variables, and RUST_TREE pointing at the pinned checkout.
The Rust-free replay uses `bash check.sh k-only` with RUST_TREE unset.
A clean target runs kmutate for each implementation file. To force a
new sweep on an existing target use `bash check.sh resweep`.
The driver writes its report under
`$CARGO_TARGET_DIR/lower_controls/evidence.json`. See
[the audit response](AUDIT-RESPONSE.md) for all seven findings and
[the evidence](evidence.json) for the recorded commands and outputs.

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, Rust 1.100.1,
  Laser 3214567e49a7c269f30b969994aa3e2fde1541a2. The reference
  checkout has no Git metadata. Its revision comes from the environment.
  Cargo built offline with the lockfile.
* Lean certified 4,572 of 7,272 sites. The remaining 2,700 keep their
  runtime checks.
* The original Rust bodies produced 50,132 unique private packets,
  including 579 new witnesses. All matched native K byte for byte.
  The public picker produced another 209 vectors for 50,341 in total.
* All 6,312 tests passed on native optimized, ASan/UBSan and Pilot.
  All 99 Wasm exports passed. The driver checks every intended
  case against the version 2 Laser test report.
* The generated comparison matched on 10,001,034 ordinary calls
  and another 2,000,000 segmented picker comparisons. All 1,112,064
  Unicode scalar whitespace classifications agreed.
* All 98,424 results for the six motion math primitives matched libm
  0.2.16. Linux platform math differed in 1,681 cases by one ULP each.
* The stock lower suite passed 205 tests. All 25 exact-core-eval tests
  passed through K. The two stock traces recorded 1,120,242 and 125
  calls respectively. Twelve additional probes made 6,468 calls.
  All 41 operations detected both an incorrect early return and
  substitution of the correct Rust result without a native call.
* The three normally ignored operand-limit cases passed on the reference
  and adapted binaries. All 100 distinct captures were already in the
  committed suite. The anatomy fixture passed all three arms. Wrong
  blame handles changed 1,493 answers across all 96 diagnostic sites.
  All 38 wrong selectors and the changed wildcard were detected.
* The new audit replay rejected m4, m6, m12 and m16 individually.
  The standalone seed 41 sweep ran three faults per implementation
  file on this compiler. It rejected 52 of 54. The two equivalent
  changes are explained in mutation-survivors.tsv. The subsequent
  full run reused all 18 local records after fingerprint verification.
  The committed oracle/mutations.json
  is an audit record and cannot populate a clean target.
* The media acceptance benchmark alternated seven optimized pairs of
  800,000 calls. The medians were 21.098 ms for Rust and 9.497 ms for
  K including FFI. Combined peak RSS was 50,688 KiB. These timings
  cover only the media predicate.
* npm run check passed, including 22 budget tests and 2,306 references
  in 337 LLP documents with zero errors and zero unchecked references.

## Clean checkout and integration

The Linux x86-64 runs used git archive 7d396d9d15. All 63,265 tracked
files matched their Git blobs after both checks. The K-only run used
a separate target and cache with RUST_TREE unset. No macOS arm64 host
was available for execution. The parent assembly now includes all 553
files and passed laser check with zero diagnostics. The previous color
and motion conflict is resolved. No controls row has an open blocker.

## Ownership and limitations

Only control policy is replaced. The caller still owns syntax,
class and theme producers, plan expression compilation, symbol validation
for tips, job lifetime and publication. See README.md for the typed
packet contract. The adapter can copy subtrees and prepare more class
lookups than the policy consumes. Coverage is differential evidence for
the observed and constructed decisions. It does not imply exhaustive
input coverage, unchecked wire safety or autonomous K lowering of the
other modules.

## Failed checks and corrections

The independent audit found five stale vendor files, a missing libm
join, four undetected mutations and an incomplete mutation cache key.
The refreshed join preserves vendor verification. The isolated audit
replay first failed LSR0202 because ClProfile was unused after pruning.
Removing that import from the focused test resolved the error.

The development sequence and error output are preserved in research.md
and BLOCKERS.md. The key failures were a missing Rust linkage path,
capture type inference and trace interleaving, K LSR0107, LSR0002 and
LSR0202, a 733/735 shape replay, 128 mismatched authored/composed
handles, a relative vector filename and Cargo status lines read as JSON.
The pre-audit generator also needed a separate FFI rlib and two fixed
descriptor names. Sourcing check.sh directly gave the wrong driver path.
The first archive check was stopped for extra boundary coverage. See
research.md for the errors and corrections. Intentionally refused
faults and expected bypass failures have separate counts. git diff
--check flags the separator of the empty third column on 34,775 TSV
records. It passes for all files other than that TSV.
