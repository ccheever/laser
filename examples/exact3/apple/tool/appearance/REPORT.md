# Apple tool appearance

The eight assigned paths are Rust tests with 3,095 physical lines.
Two have replayed every case's input. The other six have partial evidence.
No production Rust file belongs to this group. The original tests remain
in Rust. Rung 3 is blocked.

| Highest rung | Files | Lines | Evidence |
| --- | ---: | ---: | --- |
| 1 | 7 | 2,958 | Six partial files plus four replayed box-shadow cases in one file |
| 2 | 1 | 137 | Video source contract and object-fit frames and gravity |
| 3 | 0 | 0 | No complete product replacement |
| 4 | 0 | 0 | Reserved for the coordinator |

## Checks

The appearance group in examples/exact3/apple/tool holds the code,
coverage.csv, research.md, benchmark.json and evidence.json. I ran
the stages of check.sh separately on the lane compiler and Rust pins.

- The standalone check ran 1,031 recorded rows and 11 K tests. All
  1,042 passed on optimized native, forced checks with ASan and UBSan,
  Pilot and Wasm. The build also passed without the Rust tree.
  Lean approved 121 sites with 70 residual in the native library and
  1,716 with 217 residual in the Wasm cases.
- One million generated source inputs agreed. All 153 platform hypot
  results matched libm. Eight bounded sweeps refused 310 of 320 seeded
  changes. The ten equivalent changes have individual explanations.
- The lead's 15-group native graph built with 509 files, 16,707 approved
  sites and 9,567 residual. Inventory found 274 files and 117,666 lines.
- Both unmodified fixture runs had 12 passes and 13 ignored in the
  default filters. The linked build passed all four box-shadow cases,
  each with a K transform call. The standalone Swift video test makes
  no tool calls. The linked Rust oracle matched 348 rows including
  all 20 plan refusal lists. All five adapter bypasses were detected.
- The exact-macos dependent had 128 passed and 77 ignored in both runs.
  The linked run recorded 14,142 successful selection calls.
- The tool library had 423 passed, 1 failed, 43 ignored and 1 filtered
  in each run. The excluded test would signal PID 1. The same failure
  occurred at ratchets_tests.rs line 119 in both runs. The diagnostic
  was “Swift has 23066 lines, ceiling 23000; reduce its source”.
- Six simulator programs compiled. The three unmodified CoreText cases
  can take a shared device and were excluded. Twelve ignored cases
  also need an isolated simulator. No live simulator results are claimed.
- Seven alternating pairs of one million centre samples produced medians
  of 1.55 ms for Rust and 7.76 ms for K through the ABI. Both had
  1,966,080 bytes median peak RSS. This is a microbenchmark.
- npm run check passed seven budget categories, 22 regression cases,
  issue formatting and 2,475 references across 337 LLP documents.

## Product build and remaining work

One ignored text product build initially failed in both runs with
“simulator catalogue for inputs 7e86f0699fc1ff2866f9f69caa2de25b6aeb4495c8a11165fa930532a4d16b9b
was not published or has a stale stamp”. After clearing the macOS SDK override for
the iOS publisher and test, the offline prebuild compiled all 50 archives.
The original product_text_build_presents_each_qualified_style test passed
in both configurations. The linked run made 224 K selection calls. This
brings the total to 13 unique passing fixtures per run. The remaining
15 cases require device access.

The Swift and products groups still need to publish at_swift_hooks_emit
and at_compile_app_from. Link those owners when they land, then rerun
the product cases and obtain an isolated simulator lease for mounted
layers, screenshots, hit testing, resident text changes and CoreText.
The stock Swift line limit and PID 1 exclusion remain outside this group.
The video fixture invokes a Swift helper directly. No corresponding
production apple/tool Rust body exists to bypass.
