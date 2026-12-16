# Kept saves audit response

The references below use the later report first. The earlier review is named AUDIT-2. The [full run](evidence.json) records the actual compiler and Rust toolchain, inputs, command exits and Lean totals. Both pure K targets were also checked from a Git archive with the Rust tree variables unset. The test checkout remained byte-identical.

## F2 in both reports and rule R13

Replaced snapshot 002 with [007](vendor/base/007/text.lsrk). Before building, the checker prints every matching published snapshot for each vendored base file and requires byte equality with the newest snapshot. The case mapping and category changes identified in AUDIT-2 lie outside the calls made here. The vectors were regenerated with pinned Rust. [The manifest](vendor/SOURCES.tsv) records byte-identical upstream revisions and SHA-256 hashes for every vendored module in the library.

## F3 and AUDIT-2 F4

[runtime.py](oracle/runtime.py) now requires a nonzero test exit, a skip marker and no completion marker for the selected entry. A control that fell back to the Rust answer and exited successfully used to pass. Replaying a simulated successful exit with the skip marker now fails. The positive run still requires a successful K return per entry. All 3 actual injected skips failed their test binaries.

## AUDIT-2 F5 and C2

The new gsc_prefix replay compares 35 Rust identity results. It spans versions 2 to 6 at seven lengths, including truncated and complete version 3 inputs. Rejecting version 3 now fails the replay (M09). C2 changes the capacity quotient only for an even state length. The bridge always allocates 5 + 2n words. The additional core test run records each case separately in core_cases, including direct calls into the shared save provider. The run requires a specific K operation for each test file, such as the save parser, route or field-change planner, schema layout check or data cursor. All 47 cases passed individually, including the ignored guide timing case. In 46 cases a K return was recorded and skipping an entry caused failure. The seeded registration panic at lines 59–63 reaches no game operation. The additional registration replay sends its caught outcome to both the unmodified helper and gsc_registration. Skipping that K predicate fails the seeded case. Typed reconstruction and game code remain Rust operations. Belfry fails its original report assertion before invoking the checker in both stock and overlay runs.

## Verification

The native three-arm suite and Node Wasm run passed 145 comparisons across 3 groups. All 23 mandatory mutations failed replay. The discovery runs began on 91ed8193. The full check and benchmarks used 3214567e. A separate [kmutate sample](oracle/kmutate-final.tsv) covered the earlier implementation files with seed 1 and at most 40 changes per file. It rejected all 40 changes.

The separate registration helper replay recorded 92 outcomes and checked one million generated typed errors on 3214567e. Five original test functions and the independent boundary examples all failed a skipped predicate. See [the additional sweep](oracle/kmutate-registration.tsv) and [the equivalent guard](mutation-survivors.tsv).
