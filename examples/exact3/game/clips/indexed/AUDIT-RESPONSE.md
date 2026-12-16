# Indexed clips audit response

The references below use the later report first. The earlier review is named AUDIT-2. The [full run](evidence.json) records the actual compiler and Rust toolchain, inputs, command exits and Lean totals. Both pure K targets were also checked from a Git archive with the Rust tree variables unset. The test checkout remained byte-identical.

## F2 in both reports and rule R13

Replaced snapshot 002 with [007](vendor/base/007/text.lsrk). Before building, the checker prints every matching published snapshot for each vendored base file and requires byte equality with the newest snapshot. The case mapping and category changes identified in AUDIT-2 lie outside the calls made here. The vectors were regenerated with pinned Rust. [The manifest](vendor/SOURCES.tsv) records byte-identical upstream revisions and SHA-256 hashes for every provider in the join.

## AUDIT-2 F3

Updated the math copies, including shader_fns.lsrk and the complete generated definitions from game/math/shaders/definitions.lsrk. The check compares every vendored math file with its upstream source. The generated definitions travel with the K library.

## F3 and AUDIT-2 F4

[runtime.py](oracle/runtime.py) now requires a nonzero test exit, a skip marker and no completion marker for the selected entry. A control that fell back to the Rust answer and exited successfully used to pass. Replaying a simulated successful exit with the skip marker now fails. The positive run still requires a successful K return per entry. All 2 actual injected skips failed their test binaries.

## Sampling and pairing

The reviewers' node-count, step, infinity, position, range and weight mutations were already refused. The new run retained the 117 fixed comparisons and the seeded checks for pairing and both output palettes. The package has no local tests. The dependent provides the integration cases.

## Verification

The native three-arm suite and Node Wasm run passed 117 comparisons across 2 groups. All 17 mandatory mutations failed replay. The discovery runs began on 91ed8193. The full check and benchmarks used 3214567e. A separate [kmutate sample](oracle/kmutate-final.tsv) covered the earlier implementation files with seed 1 and at most 40 changes per file. It rejected 59 of 61 changes. [Equivalence notes](mutation-survivors.tsv) cover the survivors.
