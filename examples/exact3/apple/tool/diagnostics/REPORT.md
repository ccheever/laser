# Apple tool diagnostics handoff

The six assigned files total 1,229 Rust lines. The three production rows
remain partial. The K code owns failure decisions and ordered text,
qualification and command transitions, artifact hashing, CLI selection,
request validation, and receipt and envelope writers. The Rust production
files and tests at the pin are unchanged.

| Highest rung | Files | Rust lines | Status |
| --- | ---: | ---: | --- |
| 0 | 1 | 256 | lib_tests.rs awaits the selection style provider |
| 1 | 0 | 0 | |
| 2 | 5 | 973 | 750 partial source lines and 223 replayed test lines |
| 3–4 | 0 | 0 | Full library is red |

## Results

* Native release Lean approved 972 of 1,399 sites. The Wasm test build
  approved 1,555 of 1,987. Remaining checks execute at runtime.
* All 198 Rust vectors and 51 additional assertions passed on optimized
  native, ASan/UBSan, Pilot and Wasm. Optimized K agreed on one million
  inputs each for app targets, refusing commands and lossy text.
* All 19 targeted mutations and all 96 sampled kmutate changes were
  refused. All ten binding substitutions broke the probe.
* The nine assigned library tests and four binary tests passed. The
  plain-label case exercises only external Rust providers. Windows
  prebuild inputs were checked through dispatch only. Signal zero
  replaced TERM after argument checks to avoid signaling unrelated PIDs.
* The exact-macos dependent passed 128 tests in 14 suites with 77 ignored.
  The iOS pool and exchange subset passed 26. The first unfiltered iOS
  library attempt had 43 passed, two failed and 38 ignored. A shorter
  scratch path resolved the SUN_LEN failure. The simulator target still
  lacks the Rust standard library (E0463).
* The full Apple library passed 424 tests, failed one and ignored 43.
  This includes the nine selected library tests. The same test failed
  on the pinned Rust baseline. Both Cargo exits were 101. The default
  checker writes evidence.json and returns failure.
* Median time for 1,048,576 classification calls was 1.007 ms in K and
  0.561 ms in Rust. Peak process RSS was 4,734,976 bytes for both arms
  together. Raw paired observations are in oracle/pairs.csv.

The Laser repository check passed budgets, all 22 cap tests, issue
formatting and reference validation. All eight vendor copies matched
their upstream files, and the three Rust test files matched the pin
byte for byte in the overlay.

## Remaining work

The failing test is
`ratchets::tests::a_proxy_far_above_earlier_readings_passes_and_remains_in_the_result`.

    Swift has 23066 lines, ceiling 23000; reduce its source

The Swift and ratchet owners must resolve the pin discrepancy before a
rung 3 claim. The lead needs the scratch indentation rewrite in NOTES.md
for the four-group graph. That rewrite built with 3,485 approved and
1,735 residual sites. Selection and stamp must supply the direct
plain-label comparison for complete lib_tests.rs replay.

The failure adapter still stores Rust variants and receives contract's
compiler formatting. The library needs typed K diagnostic decoding for
raw simulator envelopes. The command needs integrated K product,
catalogue, launch and package owners. Rust still hosts effects and typed
projections, including status, streams and capture storage. No unassigned
integration targets, simulator run or Windows build are claimed. See
research.md and the lane BLOCKERS.md for the exact boundaries and friction.
