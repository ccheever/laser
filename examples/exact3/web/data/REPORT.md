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
regressions. Mutation rerun pending.

Integrated so far, app-data passed 13 and failed one, authored data
passed 12 and failed two and Caltrain home passed three. The seven dependent tests passed.
Wider tests, isolated stock comparison and mutation checks are in
progress. See BLOCKERS.md for each ownership gap and repro. There is
no claim of complete source coverage or full test parity.
