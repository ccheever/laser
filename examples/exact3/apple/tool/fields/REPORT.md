# Apple tool fields handoff

The nine assigned files contain 5,199 lines of Rust tests. No shipping
Rust changed. The integration branch was current at the last local fetch.

| Rung | Files | Rust lines | Evidence |
| --- | ---: | ---: | --- |
| 0 | 0 | 0 | No untouched files |
| 1 | 4 | 3,343 | Partial K implementations for fields, completed, simulator Notes and schema |
| 2 | 5 | 1,856 | Replayed XCTest, keyboard resize, simulator fields, simulator products and slider |
| 3 or 4 | 0 | 0 | No complete integration or independent audit |

## Audit preparation

1. The environment selected Laser `3214567e`, a descendant of `378c10b8`, and rustc 1.100.1. The new check passed 660 Rust vectors and 924 cases per arm on native O3, ASan/UBSan, Pilot and Wasm. There were no named silent findings or f32 arithmetic in this group.
2. Built, checked and benchmarked a git archive of `9510189219` on macOS arm64. All 61 field files retained their hashes and modification times. Linux x86-64 was unavailable. Reports go to `$CARGO_TARGET_DIR/apple-fields/reports`.
3. Both build and replay passed with RUST_TREE unset. The second replay started with empty target and compiler cache directories.
4. Each of the three selection entries called K at runtime. Both the Cargo probe and the standalone probe rejected three restored Rust bodies and three corrupted K answers. Full rung 3 remains blocked.
5. Counted newlines and checked all nine coverage rows for duplicates. The check records the compiler and rustc outputs. Native Lean approved 806 sites with 433 residual, Wasm 4,111 with 464 residual and the selector library 455 with 264 residual.
6. Compared 12 million generated inputs over 12 readers and 102 budget cases including four checked panics. Added checked lengths, refusal precedence and retry tests, path joins and all 43,056 schema visits through a K callback.
7. Retained seven unchanged mutation records and swept XCTest and schema again with a fast Wasm stage. Of 72 sampled faults, 71 were refused and one equivalent comparison is explained in mutation-survivors.tsv.

The SDK check compiled 20 binaries and checked the no-keyboard symbols.
The repository check passed, including 22 regression tests. Seven paired
timings and peak RSS are recorded in benchmark.json. No speed parity claim.

## Fresh Cargo comparison

| Suite | Stock | Linked |
| --- | --- | --- |
| Four assigned targets | 20 passed, 40 ignored | 20 passed, 40 ignored |
| Tool library | 423 passed, 1 failed, 43 ignored, 1 filtered | Same |
| exact-macos | 128 passed, 77 ignored | 128 passed, 77 ignored |

The archived default check validated the fresh integration.json and
reran the standalone probe. The linked selectors ran 11 times in the
assigned targets, 1,389 in the library and 4,737 in the dependent.
Both library runs exited 101 at ratchets_tests.rs:119 with “Swift has
23066 lines, ceiling 23000; reduce its source”. The lead excludes the
unrelated PID 1 signal test. An earlier stock macOS navigation run
failed with “only the resting offset is due”. Both isolated retries
passed. See previous-navigation.json for that failure and the retries.

## Open work

No simulator use is authorized. Products, prebuilt and publication are
absent. The four partial rows need stamped cache comparisons, full UIKit
completion and secure capture reports, Notes presses and presentation
receipts, and scene reader, paint and scroll comparisons. Rust still
applies the scene closures and runs the Notes engine. The adapter covers
only three selection providers. See coverage.csv, NOTES.md and research.md.
