# Delivery response to both independent audits

The two reports cover the same implementation at 1769894ff. The findings
below use the numbering in AUDIT.md and name the additional findings in
AUDIT-2.md. The new archive run uses compiler 91ed8193, Rust 1.100.1
and the unmodified Exact3 checkout. The standalone K run and paired measurements
used b94ff5aae. The full rerun uses 2a40558fe, with identical K and
a correction to the outer test command described below. The available host runs Linux x86-64. An independent
macOS arm64 rerun is still needed.

## F1 in both reports — use the K answer

The original symbol set check could detect an absent call but accepted
an ignored result. The ordinary stock and mixed suites still run before
any probe. The check then compiles six additional tests in the scratch
overlay. Each exercises the actual adapter with a normal reply and with
one real K result inverted by the instrumented binding. It must observe
the opposite answer on the second call. It fails separately if the call
never takes place. These tests run only in the probe build. The overlay
sources are restored before the signed journeys.

The checks in [dependence.py](oracle/adapter/dependence.py) cover directory
leaf errors, retention checkpoint equality, asset path validation,
seeking, schema validity and telemetry tag filtering. All six passed.
In a separate scratch build I replaced the body of is_leaf with the
reviewers' Rust predicate. FAULT_1A failed with `skipped K entry del_leaf`.
Calling `del_leaf(false,false,false)` first (FAULT_1B) failed with
`ignored result of del_leaf`. The two failure modes are distinguished
even when the ordinary answer agrees with Rust. These interventions
cover six decisions. The broader symbol controls measure call presence.

## F2 in both reports and F6 in AUDIT-2.md — missed boundaries

| Mutation | New behavioral check |
| --- | --- |
| M1, backward seek exactly to zero | Rust Cursor over ten bytes, position ten, Current(-10) and End(-10). Both return zero. The native generator compares success and final position including failed seeks. |
| N1, allowing g in a digest | The private Rust digest_name body supplies answers for last-byte 0, 9, colon, A, a, f, g, slash and backtick. |
| N3, dropping byte 64 | The same vectors retain a valid 63-byte prefix. The generator also changes arbitrary bytes of 63-, 64- and 65-byte names. |
| M6, checked SHA length | A synthetic initial hash state with byte length 2^61 must yield the padding digest for a zero bit count. Checked multiplication traps. |
| M7, missing U+009F | The stock stage operation supplies the answers for U+009E, U+009F and U+00A0. |
| M8, skipping uppercase Z in the telemetry filter | Equivalent. No forbidden ASCII substring contains z, so Z and z both mismatch every keyword at that byte. |

The five non-equivalent edits above are fixed negative controls in
[mutations.tsv](oracle/mutations.tsv). Each must fail a test on the
changed program. The old text-presence guard alone earned no credit.
The other reviewer edits were already caught. The revised set and
index tests also check long common digest prefixes, duplicate rows,
the first invalid grant, missing range fields and the second leg of a
staged schema bridge.

I ran kmutate on each of the 17 delivery implementation files, using
the copied join, its committed Rust vectors and its private tests.
The first samples had 33 survivors. I added tests and resampled the
affected files. The final logs record 675 refused edits, five equivalent
edits and zero timeouts. [The survivor table](mutation-survivors.tsv)
explains all five. The unchanged dependencies are verified separately.

## F3 in both reports — macOS and test accounting

* The runner exports CARGO_PROFILE_RELEASE_LTO=false. The standalone
  rustc link now consumes native dependency objects without asking the
  Apple linker to read LLVM 23 bitcode.
* The directory adapter converts mode bits with checked conversion to
  the platform RawMode. The conversion compiled with both u16 and u32
  stand-ins on Linux. With actual K flags for kinds 0 through 9 and both
  write modes, the results were 448 for kind 3, 384 for kind 5 and 0
  otherwise. This checks width conversion only.
* Both Cargo suites use captured libtest output and one test thread.
  The check requires the number of named successes to equal the sum
  of unfiltered suite totals. A missing boot test line now fails even
  if both logs omit it. Removing the boot line from a successful Linux
  log gave `incomplete test log` with 125 of 126 passes accounted for.
  The nested filtered test is excluded.
* The first Linux archive run set RUST_TEST_THREADS=1 in every process.
  Its nested libtest prefixed the timing line with the test name. Stock
  launch_work.rs:454 reported `called Option::unwrap() on a None value`
  in 12 tests. Passing --test-threads=1 to the outer suite only and
  using the standard parallel output format for the child restored all
  13 tests. The assertions and the upstream test source are unchanged.
* The macOS Swift mutation driver remains in the stock and mixed suites.
  Its external run is recorded separately from tests that require hits on
  a Rust thread. I added a simulated Swift pass to both Linux logs and
  exercised the Darwin parser branch. It kept the three native hit
  requirements and recorded the Swift driver separately. A different
  hitless test failed, as did the Swift exemption on the Linux branch.
* Cargo remains locked and offline. A populated dependency cache is
  required. I used the original workspace without stubbing the parser or
  removing dependencies. Linux strace injection and APFS disk exclusions
  are reported by platform.

## F4 in both reports — Format-7

I lowered tests/format7_admission.rs to replayed, rung 1. The signed
fixture runs only in the mixed native Cargo suite. The separate contract
vectors and generated comparisons do not give it three-arm coverage.

## F5 in both reports — index growth

* K heap-sorts packed retention rows in place and compacts duplicates.
  The host lends room for the previous set and the entire new batch.
  Each retained batch costs O(n log n). Sweep membership uses binary
  search, including the final digest byte.
* K merges already ordered optional table maps, evolution collections,
  grants and capabilities with advancing cursors. Each side is consumed
  once. Installed asset lookup uses binary search over the original
  ordered receipt keys.
* The former per-insert shifts are gone. K orders the full manifest
  by 32 stable byte radix passes, then checks equal keys for conflicts.
  The adapter stops collecting at the first bad path. A conflicting
  length in the earlier prefix still has precedence.

[The native comparison](oracle/adapter/audit.rs) checks sorted bytes,
row ordinals, each lookup and the contract result against Rust at 2,000,
4,000, 8,000 and 16,000 entries. The evidence records elapsed nanoseconds
in the order size, Rust reference map, K union, K manifest, all K asset
lookups and mixed contract check. Timing is diagnostic on a shared host.

## F6 in AUDIT.md and F7 in AUDIT-2.md — vendored code

The U+A7DD and U+0277 regression failed on the old snapshot
(`laser_test_del_unicode18`) before replacement. It passed on snapshot
006. The native check compares upper and lower mappings for every valid
Unicode scalar with the pinned Rust standard library. The old copy also
exported unused case conversion code, so testing base_compare alone was
insufficient. SHA-512, Ed25519, trust lib and origin are refreshed.
Every run compares the local base bytes with the published snapshots,
prints matching versions and requires the newest one. Other vendored K
sources must match their peer files byte for byte.

## Remaining scope

[Coverage](coverage.csv) names the remaining Rust serializers, typed
errors, data projection, host operations and const-callable predicates.
Large typed packets above the u32 ABI and the absence of a portable
exported owner ABI remain limits. The whole crate remains partial.
