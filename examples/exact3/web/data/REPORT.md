# Web data

The nine assigned rows cover 4,861 lines. Five production files
(2,371 lines) are partial and two test files (848 lines) are replayed.
These seven rows (3,219 lines) reach rung 1. Two test files (1,642 lines) remain
uncredited at rung 0. No whole file reaches rung 2, 3 or 4. Narrower
differentials are recorded in evidence.json. The port is experimental.

Compiler 91ed8193 and Rust 1.100.1 are in use. The latest joined
native64 and wasm32 builds passed Lean with 2,480 approved and 1,328
residual sites per target. The latest replay passed 207 tests on all four
targets. Twenty-one native comparisons each passed a million generated
cases, 432 list-limit diagnostics matched and all 54 early returns before
K were detected. Four dedicated Count faults were rejected. The sampled
audit found missing tests for UTF-8 edits and evaluator frames. Both now have
regressions. The final sample rejected 103 of 104 changes. The one
equivalent runtime.lsrk comparison is in mutation-survivors.tsv.
The 207 cases also passed a separate build without RUST_TREE.

The regular app-data tests passed 13 and failed one. Authored data
passed 12 and failed two. Three Caltrain home tests, three browser
exports, one authored export, four optional evaluator fixtures and
seven dependent exact-web-bake tests passed. The 12 original publication
tests all passed with recorded calls to K. Those 12 overlap the
app-data filter and export fixtures. The web library passed 451,
failed four and ignored 117. All four failures report missing esbuild.
The library includes the app-data filter. The doc test passed.

The benchmark measured 30,000 Count calls on 512 ASCII bytes per
sample. The seven-pair medians were 14.31 ms Rust and 60.15 ms K.
Both processes peaked at 27,592 KiB RSS on Linux. See baseline.json.

The npm gate exceeded 60 seconds. The seven budget categories,
22 cap tests, issue check and reference check all passed separately.
The latter found zero errors and zero unchecked references across 310
documents and 2,089 references. See oracle/failures/gate-steer.txt
and oracle/gate-parts.txt.

The untouched Rust build repeated all three failures in scope, including
the same esbuild error, missing rolldown/parseAst and matching observed
snapshot. The linked and stock snapshots differ from the expectation.
The wider suite is in progress. The aggregate check remains red.
See BLOCKERS.md for each ownership gap and repro. Rust still owns
settlement, plan construction and the live callback, the TypeScript
graph and checker, binary plan transfer and diagnostic compatibility.
Live replies and the dataset formatter bypass the data entry points.
