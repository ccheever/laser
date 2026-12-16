# Kept saves audit response

## F1. Continued identities

The reviewer’s S1 edit dropped the content comparison. The old generator used a registration without continuations. [The new fixture](oracle/continued.rs) continues (1, 1) as (3, 1). A valid save with identity (1, 2), its own real load report and the matching post-load hash must return the exact message below.

```text
continued identity Identity { logic: 1, content: 1 } has no kept save; add a fixture with its drive and hash
```

With S1 applied, the linked differential returned Ok(()) on this first fixture. The three-arm replay reported FAIL test_gsc_trace and 2/3 passed. The fast Wasm replay failed laser_test_gsc_trace. The unmodified K agreed on all 29 traces. Eleven new traces include the converse mismatch, high bits, split matches and exact hits at either end of the fixture list. Both single-field omissions are in the [fixed cases](oracle/mutations.tsv). [The generated test](oracle/generated.rs) adds a million continued checks to the previous three million comparisons. It reaches both the missing-save and ordinary-load branches. Only check.lsrk needed a new [discovery run](oracle/kmutate-final.tsv). With seed 1 and two jobs, the fast Wasm trace rejected all 40 trials on 3214567e.

## N1. Combined save replay

[The 47-case test](oracle/core_cases.py) uses a patched join. It substitutes GDReader from game/data/types.lsrk and the paired game/data/codec.lsrk for the older delivery copies. It takes only base_compare from the additional text module. The join hash in evidence identifies that exact composition. The sibling checkouts stay unchanged. Of 47 passing cases, 46 reached a game entry and failed a forced skip. The panic closure has no game call. Its caught outcome also goes through the separate K registration predicate. The 92 predicate vectors, million generated cases, six skip checks and stock-answer control passed.

Belfry still fails kept_second_bell_reaches_the_pinned_summit on both sides at save_migration.rs line 96 before it calls check. The actual report has an extra change for field 7553442256161566905. All 13 rows stay at rung 2.

## F2. Cargo failures

[The runner](oracle/check.py) now stops on an incomplete build with the stock or overlay phase, package, command, status and full Cargo output in scratch evidence. A simulated exact-gpu-metal build failure preserved the xcrun metal exit status 72 diagnostic for both packages and phases. [Parser regressions](oracle/results.py) cover missing and partial summaries, crashes, equal failure sets and changed test names with equal counts. A complete run compares the counts and the sorted failing test names qualified by target. Identical failures remain visible in the evidence.

## Per-entry controls and replay

[The current run](evidence.json) rejected all 3 entry skips and all 3 stock-answer substitutions. [The harness](oracle/answers.py) first requires a matching public result. It changes one return or edited buffer after a successful K call, then requires a visible difference. A second process calls the changed implementation and substitutes the unmodified Rust scenario result. The same test has to reject that substitution. Both processes must record the completed K entry and its change. Selection is per process in one instrumented build.

The [sweep manifest](oracle/sweeps.json) separates historical discovery inputs from the current ones. Each key covers the actual compiler pin and file hashes. The current native and Wasm checks use 3214567e. The fast Wasm stage rejected all 25 fixed mutations. The full run checked the [receipt](oracle/fixed.json) and replayed the original vectors on all four engines. Snapshot 007 still matches byte for byte. The checker uses the newest published contents even if the snapshot label changes.

## Earlier reviews

### F2 in both reports and rule R13

Replaced snapshot 002 with [007](vendor/base/007/text.lsrk). Before building, the checker prints every matching published snapshot for each vendored base file and requires byte equality with the newest snapshot. The case mapping and category changes identified in AUDIT-2 lie outside the calls made here. The vectors were regenerated with pinned Rust. [The manifest](vendor/SOURCES.tsv) records byte-identical upstream revisions and SHA-256 hashes for every vendored module in the library.

### F3 and AUDIT-2 F4

[runtime.py](oracle/runtime.py) now requires a nonzero test exit, a skip marker and no completion marker for the selected entry. A control that fell back to the Rust answer and exited successfully used to pass. Replaying a simulated successful exit with the skip marker now fails. The positive run still requires a successful K return per entry. All 3 actual injected skips failed their test binaries.

### AUDIT-2 F5 and C2

The new gsc_prefix replay compares 35 Rust identity results. It spans versions 2 to 6 at seven lengths, including truncated and complete version 3 inputs. Rejecting version 3 now fails the replay (M09). C2 changes the capacity quotient only for an even state length. The bridge always allocates 5 + 2n words. The additional core test run records each case separately in core_cases, including direct calls into the shared save provider. The run requires a specific K operation for each test file, such as the save parser, route or field-change planner, schema layout check or data cursor. All 47 cases passed individually, including the ignored guide timing case. In 46 cases a K return was recorded and skipping an entry caused failure. The seeded registration panic at lines 59–63 reaches no game operation. The additional registration replay sends its caught outcome to both the unmodified helper and gsc_registration. Skipping that K predicate fails the seeded case. Typed reconstruction and game code remain Rust operations. Belfry fails its original report assertion before invoking the checker in both stock and overlay runs.

### Verification

The native three-arm suite and Node Wasm run passed 156 comparisons across 3 groups. All 25 mandatory mutations failed replay. The discovery runs began on 91ed8193. The full check and benchmarks used 3214567e. A separate [kmutate sample](oracle/kmutate-final.tsv) covered the earlier implementation files with seed 1 and at most 40 changes per file. It rejected all 40 changes.

The separate registration helper replay recorded 92 outcomes and checked one million generated typed errors on 3214567e. Five original test functions and the independent boundary examples all failed a skipped predicate. See [the additional sweep](oracle/kmutate-registration.tsv) and [the equivalent guard](mutation-survivors.tsv).
