# Apple tool fields handoff

The nine assigned files contain 5,199 lines of Rust tests. No shipping
Rust changed. The integration branch was current at the last local fetch.

| Rung | Files | Rust lines | Evidence |
| --- | ---: | ---: | --- |
| 0 | 0 | 0 | No untouched files |
| 1 | 4 | 3,343 | Partial K implementations for fields, completed, simulator Notes and schema |
| 2 | 5 | 1,856 | Replayed XCTest, keyboard resize, simulator fields, simulator products and slider |
| 3 or 4 | 0 | 0 | No complete integration or independent audit |

The final ./check.sh passed. It regenerated 628 Rust vectors, passed
887 cases in each of native O3, ASan/UBSan, Pilot and Wasm, and compared
4,000,000 generated inputs. Native Lean approved 766 sites with 428
residual. Wasm approved 3,470 with 450 residual. The SDK pass compiled
20 binaries, including the no-keyboard nm check. The nine mutation sweeps
refused 71 of 72 faults. One equivalent change is documented. All three
adapter bypasses were detected. npm run check passed, including 22
regression tests. Seven paired budget timings and peak RSS are in
benchmark.json. No speed parity claim.

| Suite | Stock | Linked |
| --- | --- | --- |
| Four assigned targets | 20 passed, 40 ignored | 20 passed, 40 ignored |
| Tool library | 423 passed, 1 failed, 43 ignored, 1 filtered | Same |
| exact-macos | 127 passed, 1 failed, 77 ignored | 128 passed, 77 ignored |
| Isolated navigation retry | 1 passed | 1 passed |

Both library runs failed the Swift ceiling at 23,066 lines against
23,000. The lead excludes the unrelated PID 1 signal test. Stock macOS
navigation failed “only the resting offset is due” once. Both retries
passed. The three linked selectors ran 11 times in the assigned targets,
1,389 in the library and 4,737 in the dependent. The full crate was not
replaced. See integration.json for failure output.

The lead rules out live simulator use. Products, prebuilt and publication
are unavailable. Stamped cache reuse, full UIKit completion and secure
capture reports, Notes presentation and receipts, and scene pairwise
reader, paint and scroll comparisons remain blocked. Rust still owns the
scene and engine work. The next integration needs those providers and
authorized host observations. See coverage.csv, NOTES.md and research.md.
