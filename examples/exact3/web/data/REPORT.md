# Web data

The nine assigned rows cover 4,861 lines. Five production files
(2,371 lines) are partial and two test files (848 lines) are replayed.
These seven rows (3,219 lines) reach rung 1. Two test files (1,642 lines) remain
uncredited at rung 0. No whole file reaches rung 2, 3 or 4. Narrower
differentials are recorded in evidence.json. The port is experimental.

Compiler 335a4d45 and Rust 1.100.1 are in use. The native64 and
wasm32 builds passed Lean with 2,546 approved and 1,364 residual sites
per target. The latest replay passed 209 cases on all four targets.
Twenty-five native comparisons matched a million generated cases each.
All 432 list-limit diagnostics matched, all 58 early returns before K
were detected and four dedicated Count faults were rejected. K now
owns the selected source registry and storage of wire answers.

The 14-file sample rejected 110 of 112 mutations, with two equivalent
comparisons explained in mutation-survivors.tsv and no open survivors.
The 12 original publication tests ran with recorded calls to K.
The wider integration run is still in progress.
The linked app-data filter passed 13 and failed one for missing esbuild.
See BLOCKERS.md for the remaining ownership gaps and repro files.

The clean build without RUST_TREE passed all 209 cases. All five K
dependency examples passed on three arms. Across seven pairs on
30,000 calls with a 512-byte ASCII string, median times were 10.14 ms
Rust and 41.50 ms K. Both processes peaked at 29,024 KiB RSS.
The repository gate timed out at 60 seconds. All seven cap categories,
22 cap tests, the issue check and reference check passed separately.
The latter covered 328 documents and 2,169 references.
