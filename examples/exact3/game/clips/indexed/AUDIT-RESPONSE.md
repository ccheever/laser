# Indexed clips audit response

## Indexed sampling

The reviewer confirmed the port and rejected both new mutations, C1 and C2. The K implementation and vectors are unchanged. The package has no original tests. Its Clips consumer passed 99 tests and ignored four on both sides. The linked generator compared 3,000,006 results. The source row retains rung 3.

The shared Cargo checks now retain build diagnostics and compare failure names and totals.

## Per-entry controls and replay

[The current run](evidence.json) rejected all 2 entry skips and all 2 stock-answer substitutions. [The harness](oracle/answers.py) first requires a matching public result. It changes one return or edited buffer after a successful K call, then requires a visible difference. A second process calls the changed implementation and substitutes the unmodified Rust scenario result. The same test has to reject that substitution. Both processes must record the completed K entry and its change. Selection is per process in one instrumented build.

The [sweep manifest](oracle/sweeps.json) separates historical discovery inputs from the current ones. Each key covers the actual compiler pin and file hashes. The current native and Wasm checks use 3214567e. The earlier three-arm run on the same pin and inputs rejected all 17 fixed mutations. The full run checked the [receipt](oracle/fixed.json) and replayed the original vectors on all four engines. Snapshot 007 still matches byte for byte. The checker uses the newest published contents even if the snapshot label changes.

## Earlier reviews

### F2 in both reports and rule R13

Replaced snapshot 002 with [007](vendor/base/007/text.lsrk). Before building, the checker prints every matching published snapshot for each vendored base file and requires byte equality with the newest snapshot. The case mapping and category changes identified in AUDIT-2 lie outside the calls made here. The vectors were regenerated with pinned Rust. [The manifest](vendor/SOURCES.tsv) records byte-identical upstream revisions and SHA-256 hashes for every provider in the join.

### AUDIT-2 F3

Updated the math copies, including shader_fns.lsrk and the complete generated definitions from game/math/shaders/definitions.lsrk. The check compares every vendored math file with its upstream source. The generated definitions travel with the K library.

### F3 and AUDIT-2 F4

[runtime.py](oracle/runtime.py) now requires a nonzero test exit, a skip marker and no completion marker for the selected entry. A control that fell back to the Rust answer and exited successfully used to pass. Replaying a simulated successful exit with the skip marker now fails. The positive run still requires a successful K return per entry. All 2 actual injected skips failed their test binaries.

### Sampling and pairing

The reviewers' node-count, step, infinity, position, range and weight mutations were already refused. The new run retained the 117 fixed comparisons and the seeded checks for pairing and both output palettes. The package has no local tests. The dependent provides the integration cases.

### Verification

The native three-arm suite and Node Wasm run passed 117 comparisons across 2 groups. All 17 mandatory mutations failed replay. The discovery runs began on 91ed8193. The full check and benchmarks used 3214567e. A separate [kmutate sample](oracle/kmutate-final.tsv) covered the earlier implementation files with seed 1 and at most 40 changes per file. It rejected 59 of 61 changes. [Equivalence notes](mutation-survivors.tsv) cover the survivors.
